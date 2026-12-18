// AutoCAD Layer Walk dialog (bare LAYWALK).
//
// Reads the shared host-backed layer store (`cad_layers`) and writes through
// the existing commands: Apply sends `LAYWALK <name>[,<name>...]` (the named
// layers plus the current layer stay visible; the rest get session-only
// overrides) and Restore sends `LAYUNISO` (clears every temporary override).
// The host remains the authority for the layer table, the override set and
// every refusal; the dialog only owns its keep-set and local grammar check.
//
// Official 2024 structure: the title shows the real layer count, the Layer List
// right-click menu reuses the shared `ContextMenu` (Hold / Release Selection /
// Release All / Select All / Clear All / Invert Selection are real local
// keep-set operations derived from the local selection sets; unreferenced
// selection, layer states, Inspect and named filters are disabled + pending),
// double-click toggles Always Show (the `*` marker and the checked box both mean
// "kept visible"), and `Restore on Exit` runs the existing Restore path before
// closing. `Filter`, `Select Objects` and `Purge` have no host model here and
// stay disabled placeholders.
import React, { useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { ContextMenu } from './ContextMenu.tsx';
import { useI18n, useShell } from '../context.ts';
import { filterLayers, nextTick } from '../layers/layers.ts';
import { sharedLayersStore } from '../layers/shared-store.ts';
import { layerSwatch } from '../layers/layer-attributes.ts';
import {
  LAYER_WALK_MENU_IDS,
  LAYER_WALK_RESTORE_COMMAND,
  layerWalkCommand,
  layerWalkContextMenu,
  layerWalkErrorKey,
  layerWalkHoldSelection,
  layerWalkInvertSelection,
  layerWalkInitialSelection,
  layerWalkReleaseAll,
  layerWalkReleaseSelection,
  layerWalkRowKept,
  layerWalkSelectedNames,
} from '../layers/layer-walk.ts';
import { clickLayerSelection, emptyLayerSelection } from '../layers/layer-row-selection.ts';
import type { LayerSelection } from '../layers/layer-row-selection.ts';
import type { ContextMenuItem } from '../commands/context-menu.ts';
import type { LayerRow } from '../layers/layers-wire.ts';
import './layer-walk.css';

export interface LayerWalkDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function LayerWalkDialog({ onClose }: LayerWalkDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const store = sharedLayersStore();
  const state = useSyncExternalStore(store.subscribe, store.getState);
  const [query, setQuery] = useState('');
  const [selected, setSelected] = useState<Set<string> | null>(null);
  const [rowSelection, setRowSelection] = useState<LayerSelection>(() => emptyLayerSelection());
  const [restoreOnExit, setRestoreOnExit] = useState(false);
  const [menu, setMenu] = useState<{ readonly x: number; readonly y: number } | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const closingRef = useRef(false);
  const requestCloseRef = useRef<() => void>(() => {});

  useEffect(() => {
    void store.load();
  }, [store]);

  const documentLabel = shell.documentLabel ?? null;
  useEffect(() => {
    void store.load();
  }, [documentLabel, store]);

  useEffect(() => {
    if (selected === null) {
      if (state.phase === 'ready' || state.phase === 'empty') {
        setSelected(layerWalkInitialSelection(state.layers));
      }
      return;
    }
    if (state.active && state.layers.some(layer => layer.name === state.active) && !selected.has(state.active)) {
      setSelected(new Set([...selected, state.active]));
    }
  }, [state.phase, state.layers, state.active, selected]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      requestCloseRef.current();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, []);

  const rows = useMemo(() => filterLayers(state.layers, query), [state.layers, query]);
  const keepNames = useMemo(
    () => layerWalkSelectedNames(state.layers, selected),
    [state.layers, selected],
  );
  const ready = state.phase === 'ready' || state.phase === 'empty';
  const canApply = !busy && ready && keepNames.length > 0;
  const canRestore = !busy && ready && state.overridden > 0;
  const highlighted = rowSelection.selected;
  const menuModel = useMemo(
    () => layerWalkContextMenu({
      layers: state.layers,
      selected,
      highlighted,
      busy,
      ready,
    }),
    [state.layers, selected, highlighted, busy, ready],
  );

  function toggle(name: string) {
    setSelected(current => {
      const next = new Set(current ?? []);
      if (next.has(name)) next.delete(name);
      else next.add(name);
      return next;
    });
    setError(null);
  }

  function selectAll() {
    setSelected(new Set(state.layers.map(layer => layer.name)));
    setError(null);
  }

  function clearAll() {
    setSelected(layerWalkReleaseAll(state.layers));
    setError(null);
  }

  function invertSelection() {
    setSelected(current => layerWalkInvertSelection(state.layers, current));
    setError(null);
  }

  function selectRow(name: string, event: React.MouseEvent<HTMLButtonElement>) {
    setRowSelection(previous => clickLayerSelection(rows, previous, name, {
      toggle: event.ctrlKey || event.metaKey,
      range: event.shiftKey,
    }));
  }

  function openMenu(event: React.MouseEvent, layer: LayerRow | null) {
    if (!ready) return;
    event.preventDefault();
    event.stopPropagation();
    if (layer !== null && !highlighted.has(layer.name)) {
      setRowSelection({ selected: new Set([layer.name]), anchor: layer.name });
    }
    setMenu({ x: event.clientX, y: event.clientY });
  }

  function runMenu(item: ContextMenuItem) {
    setMenu(null);
    switch (item.id) {
      case LAYER_WALK_MENU_IDS.holdSelection:
        setSelected(current => layerWalkHoldSelection(state.layers, current, highlighted));
        break;
      case LAYER_WALK_MENU_IDS.releaseSelection:
        setSelected(current => layerWalkReleaseSelection(state.layers, current, highlighted));
        break;
      case LAYER_WALK_MENU_IDS.releaseAll:
        setSelected(layerWalkReleaseAll(state.layers));
        break;
      case LAYER_WALK_MENU_IDS.selectAll:
        selectAll();
        break;
      case LAYER_WALK_MENU_IDS.clearAll:
        clearAll();
        break;
      case LAYER_WALK_MENU_IDS.invertSelection:
        invertSelection();
        break;
      default:
        break;
    }
    setError(null);
  }

  async function run(line: string, applied: () => boolean): Promise<boolean> {
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(line);
      // The command is queued, not applied: wait for the host to run it, read
      // its own answer, and retry once if the first read still predates it (the
      // same two-frame window the layer store's mutations use).
      await nextTick();
      await store.load();
      if (!applied()) {
        await nextTick();
        await store.load();
      }
      return applied();
    } catch (reason) {
      setError(t('layer_walk.error.failed', { reason: reasonText(reason) }));
      return false;
    } finally {
      setBusy(false);
    }
  }

  async function apply() {
    if (busy) return;
    const command = layerWalkCommand(keepNames);
    if (command === null) {
      setError(t(layerWalkErrorKey(keepNames) ?? 'layer_walk.error.none'));
      return;
    }
    const keep = new Set(keepNames);
    await run(command, () => {
      const latest = store.getState();
      return latest.layers.every(layer => keep.has(layer.name) || !layer.visible);
    });
  }

  async function restoreNow(): Promise<boolean> {
    if (busy) return false;
    return run(LAYER_WALK_RESTORE_COMMAND, () => store.getState().overridden === 0);
  }

  async function requestClose() {
    if (closingRef.current) return;
    if (restoreOnExit && ready && state.overridden > 0) {
      // A write is in flight: do not close without the Restore this checkbox
      // promises. The user can close again once the write settles.
      if (busy) return;
      closingRef.current = true;
      try {
        const restored = await restoreNow();
        if (!restored) return;
        onClose();
      } finally {
        closingRef.current = false;
      }
      return;
    }
    onClose();
  }
  requestCloseRef.current = () => { void requestClose(); };

  return createPortal(
    <>
      <div
        className="layer-walk__backdrop"
        onPointerDown={event => { if (event.target === event.currentTarget) void requestClose(); }}
      >
        <section className="layer-walk" role="dialog" aria-modal="true" aria-labelledby="layer-walk-heading" data-testid="layer-walk">
          <header className="layer-walk__head">
            <h2 id="layer-walk-heading">
              <Icon name="layers" size={15} />
              {t('layer_walk.title_count', { count: state.layers.length })}
            </h2>
            <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={() => { void requestClose(); }} />
          </header>
          <div className="layer-walk__body">
            <p className="layer-walk__hint">{t('layer_walk.hint')}</p>
            <div className="layer-walk__meta">
              <span>{t('layer_walk.current_layer', { name: state.active ?? '—' })}</span>
              <span>{t('layer_walk.override_count', { count: state.overridden })}</span>
            </div>
            <div className="layer-walk__tools">
              <label className="layer-walk__search">
                <Icon name="search" size={13} />
                <input
                  type="text"
                  value={query}
                  placeholder={t('layers.search_placeholder')}
                  aria-label={t('layers.search_placeholder')}
                  autoComplete="off"
                  spellCheck={false}
                  disabled={busy || !ready}
                  onChange={event => setQuery(event.target.value)}
                />
              </label>
              <Button size="xs" disabled={busy || !ready || state.layers.length === 0} onClick={selectAll}>
                {t('layer_walk.select_all')}
              </Button>
              <Button size="xs" disabled={busy || !ready || state.layers.length === 0} onClick={clearAll}>
                {t('layer_walk.clear_all')}
              </Button>
              <Button size="xs" disabled={busy || !ready || state.layers.length === 0} onClick={invertSelection}>
                {t('layer_walk.invert_selection')}
              </Button>
            </div>
            <div className="layer-walk__pending-row">
              <label
                className="layer-walk__pending-check"
                data-pending="true"
                title={t('layer_walk.filter_pending')}
              >
                <input
                  type="checkbox"
                  checked={false}
                  readOnly
                  disabled
                  data-pending="true"
                  aria-describedby="layer-walk-pending-note"
                />
                <span>{t('layer_walk.filter')}</span>
              </label>
              <input
                className="layer-walk__pending-input"
                type="text"
                value=""
                placeholder={t('layer_walk.filter')}
                aria-label={t('layer_walk.filter')}
                readOnly
                disabled
                data-pending="true"
                title={t('layer_walk.filter_pending')}
                aria-describedby="layer-walk-pending-note"
              />
              <Button
                size="xs"
                disabled
                data-pending="true"
                title={t('layer_walk.pending_placeholders')}
                aria-describedby="layer-walk-pending-note"
              >
                {t('layer_walk.select_objects')}
              </Button>
              <Button
                size="xs"
                disabled
                data-pending="true"
                title={t('layer_walk.pending_placeholders')}
                aria-describedby="layer-walk-pending-note"
              >
                {t('layer_walk.purge')}
              </Button>
            </div>
            <p id="layer-walk-pending-note" className="layer-walk__pending-note" data-pending="true">
              {t('layer_walk.pending_placeholders')}
            </p>
            {!ready ? (
              <p className="layer-walk__notice" role="status">
                {state.phase === 'waiting'
                  ? t('host.poll_not_ready')
                  : state.phase === 'error'
                    ? t('layers.read_failed', { reason: state.error ?? '' })
                    : t('dialog.options.loading')}
              </p>
            ) : state.layers.length === 0 ? (
              <p className="layer-walk__notice" role="status">{t('layers.empty')}</p>
            ) : rows.length === 0 ? (
              <p className="layer-walk__notice" role="status">{t('layers.no_matches')}</p>
            ) : (
              <ul
                className="layer-walk__list"
                role="list"
                aria-label={t('layer_walk.layer_list')}
                onContextMenu={event => openMenu(event, null)}
              >
                {rows.map(layer => {
                  const kept = layerWalkRowKept(layer, selected);
                  const isHighlighted = highlighted.has(layer.name);
                  const swatch = layerSwatch(layer);
                  return (
                    <li
                      key={layer.name}
                      className={[
                        'layer-walk__row',
                        layer.current ? 'is-current' : '',
                        isHighlighted ? 'is-selected' : '',
                      ].filter(Boolean).join(' ')}
                      data-always-show={kept ? 'true' : undefined}
                      onContextMenu={event => openMenu(event, layer)}
                    >
                      <span
                        className={['layer-walk__star', kept ? '' : 'is-off'].filter(Boolean).join(' ')}
                        aria-hidden="true"
                        title={kept ? t('layer_walk.always_show') : undefined}
                      >
                        {kept ? '*' : ''}
                      </span>
                      <label className="layer-walk__check">
                        <input
                          type="checkbox"
                          checked={kept}
                          disabled={busy || layer.current}
                          aria-label={layer.name}
                          onChange={() => toggle(layer.name)}
                        />
                        <span
                          className={['layer-walk__swatch', swatch.fromColor ? '' : 'is-tone'].filter(Boolean).join(' ')}
                          style={{ background: swatch.color }}
                          aria-hidden="true"
                        />
                      </label>
                      <button
                        type="button"
                        className="layer-walk__name-button"
                        aria-pressed={isHighlighted}
                        onClick={event => selectRow(layer.name, event)}
                        onDoubleClick={() => { if (!busy && !layer.current) toggle(layer.name); }}
                      >
                        <span className="layer-walk__name" title={layer.name}>{layer.name}</span>
                      </button>
                      <span className="layer-walk__badges">
                        {layer.current ? <span className="layer-walk__badge is-current">{t('layers.current')}</span> : null}
                        {!layer.visible ? <span className="layer-walk__badge is-muted">{t('layer_walk.hidden')}</span> : null}
                        {layer.overridden ? <span className="layer-walk__badge is-muted">{t('layers.overridden_marker')}</span> : null}
                      </span>
                    </li>
                  );
                })}
              </ul>
            )}
            <label className="layer-walk__restore-exit" title={t('layer_walk.restore_on_exit_hint')}>
              <input
                type="checkbox"
                checked={restoreOnExit}
                disabled={busy || !ready}
                onChange={event => setRestoreOnExit(event.target.checked)}
              />
              <span>{t('layer_walk.restore_on_exit')}</span>
            </label>
            {error !== null ? <p className="layer-walk__error" role="alert">{error}</p> : null}
          </div>
          <footer className="layer-walk__footer">
            <Button size="xs" icon="undo" iconSize={13} disabled={!canRestore} onClick={() => { void restoreNow(); }}>
              {t('layer_walk.restore')}
            </Button>
            <span className="layer-walk__spacer" />
            <Button onClick={() => { void requestClose(); }}>{t('dialog.options.close')}</Button>
            <Button
              variant="solid"
              icon="check"
              iconSize={14}
              disabled={!canApply}
              aria-busy={busy || undefined}
              onClick={() => { void apply(); }}
            >
              {t('layer_walk.apply')}
            </Button>
          </footer>
        </section>
      </div>
      {menu !== null ? (
        <div className="layer-walk__menu-layer">
          <ContextMenu
            menu={menuModel}
            anchor={menu}
            onRun={runMenu}
            onDismiss={() => setMenu(null)}
          />
        </div>
      ) : null}
    </>,
    document.body,
  );
}
