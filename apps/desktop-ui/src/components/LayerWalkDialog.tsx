// AutoCAD Layer Walk dialog (bare LAYWALK).
//
// Reads the shared host-backed layer store (`cad_layers`) and writes through
// the existing commands: Apply sends `LAYWALK <name>[,<name>...]` (the named
// layers plus the current layer stay visible; the rest get session-only
// overrides) and Restore sends `LAYUNISO` (clears every temporary override).
// The host remains the authority for the layer table, the override set and
// every refusal; the dialog only owns its keep-set and local grammar check.
import React, { useEffect, useMemo, useState, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { filterLayers, nextTick } from '../layers/layers.ts';
import { sharedLayersStore } from '../layers/shared-store.ts';
import { layerSwatch } from '../layers/layer-attributes.ts';
import {
  LAYER_WALK_RESTORE_COMMAND,
  layerWalkCommand,
  layerWalkErrorKey,
  layerWalkInitialSelection,
  layerWalkSelectedNames,
} from '../layers/layer-walk.ts';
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
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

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
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

  const rows = useMemo(() => filterLayers(state.layers, query), [state.layers, query]);
  const keepNames = useMemo(
    () => layerWalkSelectedNames(state.layers, selected),
    [state.layers, selected],
  );
  const ready = state.phase === 'ready' || state.phase === 'empty';
  const canApply = !busy && ready && keepNames.length > 0;
  const canRestore = !busy && ready && state.overridden > 0;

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
    setSelected(new Set(state.layers.filter(layer => layer.current).map(layer => layer.name)));
    setError(null);
  }

  async function run(line: string, applied: () => boolean): Promise<void> {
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
    } catch (reason) {
      setError(t('layer_walk.error.failed', { reason: reasonText(reason) }));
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

  async function restore() {
    if (busy) return;
    await run(LAYER_WALK_RESTORE_COMMAND, () => store.getState().overridden === 0);
  }

  return createPortal(
    <div
      className="layer-walk__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section className="layer-walk" role="dialog" aria-modal="true" aria-labelledby="layer-walk-heading">
        <header className="layer-walk__head">
          <h2 id="layer-walk-heading"><Icon name="layers" size={15} />{t('layer_walk.title')}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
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
          </div>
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
            <ul className="layer-walk__list" role="list">
              {rows.map(layer => {
                const checked = selected?.has(layer.name) ?? false;
                const swatch = layerSwatch(layer);
                return (
                  <li key={layer.name} className={['layer-walk__row', layer.current ? 'is-current' : ''].filter(Boolean).join(' ')}>
                    <label className="layer-walk__check">
                      <input
                        type="checkbox"
                        checked={checked || layer.current}
                        disabled={busy || layer.current}
                        aria-label={layer.name}
                        onChange={() => toggle(layer.name)}
                      />
                      <span
                        className={['layer-walk__swatch', swatch.fromColor ? '' : 'is-tone'].filter(Boolean).join(' ')}
                        style={{ background: swatch.color }}
                        aria-hidden="true"
                      />
                      <span className="layer-walk__name" title={layer.name}>{layer.name}</span>
                    </label>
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
          {error !== null ? <p className="layer-walk__error" role="alert">{error}</p> : null}
        </div>
        <footer className="layer-walk__footer">
          <Button size="xs" icon="undo" iconSize={13} disabled={!canRestore} onClick={() => { void restore(); }}>
            {t('layer_walk.restore')}
          </Button>
          <span className="layer-walk__spacer" />
          <Button onClick={onClose}>{t('dialog.options.close')}</Button>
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
    </div>,
    document.body,
  );
}
