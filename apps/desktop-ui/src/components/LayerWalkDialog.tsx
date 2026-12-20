// AutoCAD Layer Walk dialog (bare LAYWALK).
//
// Reads the shared host-backed layer store (`cad_layers`) and writes through
// the existing commands: Apply sends `LAYWALK <name>[,<name>...]` (the named
// layers plus the current layer stay visible; the rest get session-only
// overrides) and Restore sends `LAYUNISO` (clears every temporary override).
// The host remains the authority for the layer table, the override set and
// every refusal; the dialog only owns its keep-set and local grammar check.
//
// Official 2024 structure: the title shows the real layer count, the Filter
// checkbox applies a wildcard pattern on top of the search view (saved named
// filters live in the session store, never in the drawing), the Layer List
// right-click menu exposes the twelve official entries — all real in this
// build — double-click toggles Always Show (the `*` marker and the checked box
// both mean "kept visible"), and `Restore on Exit` (checked by default) runs
// the existing Restore path before closing. Clicking a layer name only
// highlights the row: `Apply` stays the explicit commit because the host
// `LAYWALK` command cannot safely replace the walk state from a click. Inspect
// shows host layer-table attributes only (no object reference count), `Purge`
// submits the real `PURGE LAYER` command, and `Select Objects` plus paper-space
// current-viewport freezing have no host model and stay pending.
import React, { useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { ContextMenu } from './ContextMenu.tsx';
import { useI18n, useShell } from '../context.ts';
import { invoke } from '../host/invoke.ts';
import { writeClipboardText } from '../clipboard.ts';
import { nextTick } from '../layers/layers.ts';
import { sharedLayersStore } from '../layers/shared-store.ts';
import { layerAttributes, layerSwatch } from '../layers/layer-attributes.ts';
import {
  LAYER_WALK_MENU_IDS,
  LAYER_WALK_PURGE_COMMAND,
  LAYER_WALK_RESTORE_COMMAND,
  LAYER_WALK_RESTORE_ON_EXIT_DEFAULT,
  layerWalkApplyNeedsRestore,
  layerWalkCloseAction,
  layerWalkCommand,
  layerWalkContextMenu,
  layerWalkCopyFilterText,
  layerWalkErrorKey,
  layerWalkHoldSelection,
  layerWalkInitialSelection,
  layerWalkInspectTarget,
  layerWalkInvertSelection,
  layerWalkReleaseAll,
  layerWalkReleaseSelection,
  layerWalkRowKept,
  layerWalkSaveStateCommand,
  layerWalkSelectUnreferenced,
  layerWalkSelectedNames,
  layerWalkUnreferencedNames,
} from '../layers/layer-walk.ts';
import {
  layerWalkFilterPatternValid,
  layerWalkVisibleRows,
  sessionLayerWalkFilters,
} from '../layers/layer-walk-filter.ts';
import {
  isLayerStateError,
  readLayerStates,
} from '../layers/layer-states.ts';
import type { LayerWalkSavedFilter } from '../layers/layer-walk-filter.ts';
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

function sleep(ms: number): Promise<void> {
  return new Promise(resolve => { setTimeout(resolve, ms); });
}

export function LayerWalkDialog({ onClose }: LayerWalkDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const store = sharedLayersStore();
  const state = useSyncExternalStore(store.subscribe, store.getState);
  const filterStore = sessionLayerWalkFilters;
  const savedFilters = useSyncExternalStore(filterStore.subscribe, filterStore.getSnapshot);
  const [query, setQuery] = useState('');
  const [filterEnabled, setFilterEnabled] = useState(false);
  const [filterPattern, setFilterPattern] = useState('');
  const [selectedFilter, setSelectedFilter] = useState<string | null>(null);
  const [saveFilterOpen, setSaveFilterOpen] = useState(false);
  const [filterName, setFilterName] = useState('');
  const [selected, setSelected] = useState<Set<string> | null>(null);
  const [rowSelection, setRowSelection] = useState<LayerSelection>(() => emptyLayerSelection());
  const [inspectName, setInspectName] = useState<string | null>(null);
  const [saveStateOpen, setSaveStateOpen] = useState(false);
  const [stateName, setStateName] = useState('');
  const [purgeConfirm, setPurgeConfirm] = useState(false);
  const [restoreOnExit, setRestoreOnExit] = useState(LAYER_WALK_RESTORE_ON_EXIT_DEFAULT);
  const [menu, setMenu] = useState<{ readonly x: number; readonly y: number } | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const closingRef = useRef(false);
  const requestCloseRef = useRef<() => void>(() => {});
  const filterNameRef = useRef<HTMLInputElement | null>(null);
  const stateNameRef = useRef<HTMLInputElement | null>(null);
  const statusErrorRef = useRef<string | null>(null);
  statusErrorRef.current = typeof shell.status?.error === 'string' && shell.status.error.length > 0
    ? shell.status.error
    : statusErrorRef.current;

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
    if (saveFilterOpen) filterNameRef.current?.focus?.({ preventScroll: true });
  }, [saveFilterOpen]);

  useEffect(() => {
    if (saveStateOpen) stateNameRef.current?.focus?.({ preventScroll: true });
  }, [saveStateOpen]);

  useEffect(() => {
    if (selectedFilter !== null && !savedFilters.some(filter => filter.name === selectedFilter)) {
      setSelectedFilter(null);
    }
  }, [savedFilters, selectedFilter]);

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

  const filterTrimmed = filterPattern.trim();
  const filterInvalid = filterTrimmed !== '' && !layerWalkFilterPatternValid(filterTrimmed);
  const rows = useMemo(
    () => layerWalkVisibleRows(state.layers, query, filterEnabled, filterPattern),
    [state.layers, query, filterEnabled, filterPattern],
  );
  const keepNames = useMemo(
    () => layerWalkSelectedNames(state.layers, selected),
    [state.layers, selected],
  );
  const unreferencedNames = useMemo(
    () => layerWalkUnreferencedNames(state.layers),
    [state.layers],
  );
  const inspectLayer = useMemo(
    () => (inspectName === null
      ? null
      : state.layers.find(layer => layer.name === inspectName) ?? null),
    [state.layers, inspectName],
  );
  const ready = state.phase === 'ready' || state.phase === 'empty';
  const canApply = !busy && ready && keepNames.length > 0;
  const canRestore = !busy && ready && state.overridden > 0;
  const canPurge = !busy && ready && state.layers.length > 0 && shell.canCommand(LAYER_WALK_PURGE_COMMAND);
  const canSaveState = !busy && ready && state.layers.length > 0;
  const highlighted = rowSelection.selected;
  const menuModel = useMemo(
    () => layerWalkContextMenu({
      layers: state.layers,
      selected,
      highlighted,
      busy,
      ready,
      filterPattern,
      selectedFilter,
      savedFilters,
    }),
    [state.layers, selected, highlighted, busy, ready, filterPattern, selectedFilter, savedFilters],
  );

  function clearStatus() {
    setError(null);
    setNotice(null);
  }

  function toggle(name: string) {
    setSelected(current => {
      const next = new Set(current ?? []);
      if (next.has(name)) next.delete(name);
      else next.add(name);
      return next;
    });
    clearStatus();
  }

  function selectAll() {
    setSelected(new Set(state.layers.map(layer => layer.name)));
    clearStatus();
  }

  function clearAll() {
    setSelected(layerWalkReleaseAll(state.layers));
    clearStatus();
  }

  function invertSelection() {
    setSelected(current => layerWalkInvertSelection(state.layers, current));
    clearStatus();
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

  function applySavedFilter(filter: LayerWalkSavedFilter) {
    setFilterPattern(filter.pattern);
    setFilterEnabled(true);
    setSelectedFilter(filter.name);
    clearStatus();
  }

  function submitSaveFilter(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const result = filterStore.save(filterName, filterPattern);
    if (result.kind === 'error') {
      setNotice(null);
      setError(t(result.errorKey));
      return;
    }
    setSaveFilterOpen(false);
    setFilterName('');
    setFilterPattern(result.filter.pattern);
    setSelectedFilter(result.filter.name);
    setError(null);
    setNotice(t(result.replaced ? 'layer_walk.filter_updated' : 'layer_walk.filter_saved', {
      name: result.filter.name,
    }));
  }

  async function copyFilter(text: string | null): Promise<void> {
    if (text === null || text.length === 0) {
      setNotice(null);
      setError(t('layer_walk.copy_filter_empty'));
      return;
    }
    setError(null);
    try {
      const copied = await writeClipboardText(text);
      if (copied) setNotice(t('layer_walk.copy_filter_done', { text }));
      else {
        setNotice(null);
        setError(t('layer_walk.copy_filter_failed'));
      }
    } catch {
      setNotice(null);
      setError(t('layer_walk.copy_filter_failed'));
    }
  }

  function runMenu(item: ContextMenuItem) {
    setMenu(null);
    clearStatus();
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
      case LAYER_WALK_MENU_IDS.selectUnreferenced: {
        const names = layerWalkUnreferencedNames(state.layers);
        if (names.length === 0) {
          setNotice(t('layer_walk.unreferenced_none'));
          break;
        }
        setSelected(current => layerWalkSelectUnreferenced(state.layers, current));
        setRowSelection({ selected: new Set(names), anchor: names[0] ?? null });
        setNotice(t('layer_walk.unreferenced_selected', { count: names.length }));
        break;
      }
      case LAYER_WALK_MENU_IDS.saveLayerState:
        setSaveStateOpen(true);
        setStateName('');
        break;
      case LAYER_WALK_MENU_IDS.inspect: {
        const target = layerWalkInspectTarget(state.layers, highlighted);
        if (target !== null) setInspectName(target.name);
        break;
      }
      case LAYER_WALK_MENU_IDS.copyAsFilter:
        void copyFilter(layerWalkCopyFilterText(state.layers, selected));
        break;
      case LAYER_WALK_MENU_IDS.saveCurrentFilter:
        setSaveFilterOpen(true);
        setFilterName('');
        break;
      case LAYER_WALK_MENU_IDS.deleteCurrentFilter: {
        if (selectedFilter === null) break;
        const removed = filterStore.remove(selectedFilter);
        if (removed) setNotice(t('layer_walk.filter_deleted', { name: selectedFilter }));
        else {
          setNotice(null);
          setError(t('layer_walk.filter_delete_failed', { name: selectedFilter }));
        }
        setSelectedFilter(null);
        break;
      }
      default:
        break;
    }
  }

  async function run(line: string, applied: () => boolean): Promise<boolean> {
    setBusy(true);
    setError(null);
    setNotice(null);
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
    // `LAYWALK` only adds hide overrides; a kept layer that an earlier walk hid
    // would stay hidden. Run the real Restore first when that would happen.
    if (layerWalkApplyNeedsRestore(state.layers, keepNames)) {
      const cleared = await run(LAYER_WALK_RESTORE_COMMAND, () => store.getState().overridden === 0);
      if (!cleared) {
        setError(current => current ?? t('layer_walk.restore_failed'));
        return;
      }
    }
    await run(command, () => {
      const latest = store.getState();
      return latest.layers.every(layer => keep.has(layer.name) || !layer.visible);
    });
  }

  async function restoreNow(): Promise<boolean> {
    if (busy) return false;
    return run(LAYER_WALK_RESTORE_COMMAND, () => store.getState().overridden === 0);
  }

  // `PURGE LAYER` goes through the shell's one command funnel. The host is the
  // authority for what is unused (it skips layer 0 and refuses a layer that
  // still has objects); the local `used` flag only states what we expect. A
  // deletion is not undoable, so the button asks for an inline confirmation
  // first, and the outcome is read back from the layer store instead of being
  // assumed from queue admission. The host's own `DELETELAYER` path removes
  // overrides for a deleted row and falls back to layer 0 if the active layer
  // is purged, so the walk's temporary overrides do not conflict with it.
  async function runPurge(): Promise<void> {
    if (busy || !ready) return;
    setPurgeConfirm(false);
    clearStatus();
    if (!shell.canCommand(LAYER_WALK_PURGE_COMMAND)) {
      setError(t('layer_walk.purge_unavailable'));
      return;
    }
    setBusy(true);
    const beforeNames = store.getState().layers.map(layer => layer.name);
    const errorBefore = statusErrorRef.current;
    try {
      await shell.submitCommand(LAYER_WALK_PURGE_COMMAND);
      await nextTick();
      await store.load();
      await nextTick();
      await store.load();
      const hostReason = statusErrorRef.current;
      if (hostReason !== null && hostReason !== errorBefore) {
        setError(t('layer_walk.purge_failed', { reason: hostReason }));
        return;
      }
      const afterState = store.getState();
      const afterNames = new Set(afterState.layers.map(layer => layer.name));
      const removed = beforeNames.filter(name => !afterNames.has(name));
      if (removed.length > 0) {
        setSelected(current => {
          if (current === null) return current;
          const next = new Set([...current].filter(name => afterNames.has(name)));
          return next.size === current.size ? current : next;
        });
        setNotice(t('layer_walk.purge_removed', { count: removed.length }));
      } else {
        setNotice(t('layer_walk.purge_none'));
      }
    } catch (reason) {
      setError(t('layer_walk.purge_failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  // Save Layer State rides the Layer States Manager's own typed grammar and
  // command (`LAYERSTATE SAVE <name>`). Success is only reported after the
  // host's `cad_layer_states` read really lists the name; a refusal is shown in
  // the host's own words (a fresh `cad_status.error` or the write-failed copy).
  async function submitSaveState(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (busy) return;
    const name = stateName.trim();
    const line = layerWalkSaveStateCommand(name);
    if (line === null) {
      clearStatus();
      setError(name === '' ? t('layers.states.name_empty') : t('layer_walk.layer_state_name_invalid'));
      return;
    }
    if (!shell.canCommand(line)) {
      clearStatus();
      setError(t('layer_walk.layer_state_unavailable'));
      return;
    }
    clearStatus();
    setBusy(true);
    const errorBefore = statusErrorRef.current;
    let lastReadError: unknown = null;
    try {
      await shell.submitCommand(line);
      let stored = false;
      for (let attempt = 0; attempt < 5; attempt += 1) {
        await sleep(70);
        try {
          const answer = await readLayerStates(invoke);
          if (answer.states.some(row => row.name === name)) {
            stored = true;
            break;
          }
        } catch (readError) {
          lastReadError = readError;
        }
      }
      const hostReason = statusErrorRef.current;
      const changedError = hostReason !== null && hostReason !== errorBefore ? hostReason : null;
      if (changedError !== null && isLayerStateError(changedError)) {
        setError(changedError);
        return;
      }
      if (stored) {
        setSaveStateOpen(false);
        setStateName('');
        setNotice(t('layers.states.saved', { name }));
        return;
      }
      if (lastReadError !== null) {
        setError(t('layers.states.read_failed', { reason: reasonText(lastReadError) }));
      } else {
        setError(t('layers.states.write_failed'));
      }
    } catch (reason) {
      const text = reasonText(reason);
      setError(isLayerStateError(text) ? text : t('layers.states.write_failed'));
    } finally {
      setBusy(false);
    }
  }

  async function requestClose() {
    if (closingRef.current) return;
    const action = layerWalkCloseAction({
      restoreOnExit,
      ready,
      overridden: state.overridden,
      busy,
    });
    if (action === 'close') {
      onClose();
      return;
    }
    // A write is in flight: do not close without the Restore this checkbox
    // promises. The user can close again once the write settles.
    if (action === 'blocked') return;
    closingRef.current = true;
    try {
      const restored = await restoreNow();
      if (!restored) {
        // A read-back that never reached zero overrides keeps the dialog open
        // and reports the failure instead of closing with the Restore missing.
        setError(current => current ?? t('layer_walk.restore_failed'));
        return;
      }
      onClose();
    } finally {
      closingRef.current = false;
    }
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
              <span>{t('layer_walk.unreferenced_count', { count: unreferencedNames.length })}</span>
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
            <div className="layer-walk__filter">
              <div className="layer-walk__filter-row">
                <label className="layer-walk__filter-check">
                  <input
                    type="checkbox"
                    checked={filterEnabled}
                    disabled={busy || !ready}
                    onChange={event => { setFilterEnabled(event.target.checked); clearStatus(); }}
                  />
                  <span>{t('layer_walk.filter')}</span>
                </label>
                <input
                  className={['layer-walk__filter-input', filterInvalid ? 'is-invalid' : ''].filter(Boolean).join(' ')}
                  type="text"
                  value={filterPattern}
                  placeholder={t('layer_walk.filter_placeholder')}
                  aria-label={t('layer_walk.filter_input')}
                  aria-invalid={filterInvalid || undefined}
                  aria-describedby="layer-walk-filter-hint"
                  autoComplete="off"
                  spellCheck={false}
                  disabled={busy || !ready}
                  onChange={event => { setFilterPattern(event.target.value); clearStatus(); }}
                />
              </div>
              {filterInvalid ? (
                <p className="layer-walk__filter-invalid" role="alert">{t('layer_walk.filter_invalid')}</p>
              ) : null}
              <p id="layer-walk-filter-hint" className="layer-walk__filter-hint">
                {t('layer_walk.filter_hint')}
              </p>
              {savedFilters.length > 0 ? (
                <div
                  className="layer-walk__filter-list"
                  role="group"
                  aria-label={t('layer_walk.filter_list')}
                  onContextMenu={event => {
                    if (!ready) return;
                    event.preventDefault();
                    event.stopPropagation();
                    setMenu({ x: event.clientX, y: event.clientY });
                  }}
                >
                  <span className="layer-walk__filter-list-label">{t('layer_walk.filter_list')}</span>
                  {savedFilters.map(filter => {
                    const active = selectedFilter === filter.name;
                    return (
                      <button
                        key={filter.name}
                        type="button"
                        className={['layer-walk__filter-pill', active ? 'is-selected' : ''].filter(Boolean).join(' ')}
                        aria-pressed={active}
                        aria-label={t('layer_walk.filter_apply_aria', {
                          name: filter.name,
                          pattern: filter.pattern,
                        })}
                        title={filter.pattern}
                        disabled={busy || !ready}
                        onClick={() => applySavedFilter(filter)}
                        onContextMenu={event => {
                          if (!ready) return;
                          event.preventDefault();
                          event.stopPropagation();
                          setSelectedFilter(filter.name);
                          setMenu({ x: event.clientX, y: event.clientY });
                        }}
                      >
                        <span className="layer-walk__filter-pill-name">{filter.name}</span>
                        <span className="layer-walk__filter-pill-pattern">{filter.pattern}</span>
                      </button>
                    );
                  })}
                </div>
              ) : (
                <p className="layer-walk__filter-empty">{t('layer_walk.filter_list_empty')}</p>
              )}
            </div>
            {saveFilterOpen ? (
              <form className="layer-walk__inline-form" onSubmit={submitSaveFilter}>
                <label className="layer-walk__inline-label" htmlFor="layer-walk-filter-name">
                  {t('layer_walk.filter_name_label')}
                </label>
                <input
                  id="layer-walk-filter-name"
                  ref={filterNameRef}
                  className="layer-walk__inline-input"
                  type="text"
                  value={filterName}
                  placeholder={t('layer_walk.filter_name_placeholder')}
                  autoComplete="off"
                  spellCheck={false}
                  disabled={busy || !ready}
                  onChange={event => { setFilterName(event.target.value); clearStatus(); }}
                />
                <Button type="submit" variant="solid" size="xs" disabled={busy || !ready || filterName.trim() === ''}>
                  {t('layer_walk.menu.save_current_filter')}
                </Button>
                <Button size="xs" onClick={() => { setSaveFilterOpen(false); setFilterName(''); }}>
                  {t('tool.cancel')}
                </Button>
              </form>
            ) : null}
            {saveStateOpen ? (
              <form className="layer-walk__inline-form" onSubmit={submitSaveState}>
                <label className="layer-walk__inline-label" htmlFor="layer-walk-state-name">
                  {t('layer_walk.layer_state_name_label')}
                </label>
                <input
                  id="layer-walk-state-name"
                  ref={stateNameRef}
                  className="layer-walk__inline-input"
                  type="text"
                  value={stateName}
                  placeholder={t('layer_walk.layer_state_name_placeholder')}
                  autoComplete="off"
                  spellCheck={false}
                  disabled={busy || !ready}
                  onChange={event => { setStateName(event.target.value); clearStatus(); }}
                />
                <Button type="submit" variant="solid" size="xs" disabled={busy || !canSaveState || stateName.trim() === ''}>
                  {t('layer_walk.menu.save_layer_state')}
                </Button>
                <Button size="xs" onClick={() => { setSaveStateOpen(false); setStateName(''); }}>
                  {t('tool.cancel')}
                </Button>
              </form>
            ) : null}
            <div className="layer-walk__actions-row">
              <Button
                size="xs"
                disabled={!canPurge}
                title={canPurge ? t('layer_walk.purge_confirm') : t('layer_walk.purge_unavailable')}
                onClick={() => { setPurgeConfirm(true); clearStatus(); }}
              >
                {t('layer_walk.purge')}
              </Button>
              <Button
                size="xs"
                disabled
                data-pending="true"
                title={t('layer_walk.select_objects_pending')}
                aria-describedby="layer-walk-pending-note"
              >
                {t('layer_walk.select_objects')}
              </Button>
            </div>
            {purgeConfirm ? (
              <div className="layer-walk__confirm" role="group" aria-label={t('layer_walk.purge')}>
                <p className="layer-walk__confirm-text">{t('layer_walk.purge_confirm')}</p>
                <div className="layer-walk__confirm-actions">
                  <Button size="xs" onClick={() => setPurgeConfirm(false)}>{t('tool.cancel')}</Button>
                  <Button
                    size="xs"
                    className="layer-walk__danger"
                    disabled={busy || !canPurge}
                    onClick={() => { void runPurge(); }}
                  >
                    {t('layer_walk.purge')}
                  </Button>
                </div>
              </div>
            ) : null}
            <p id="layer-walk-pending-note" className="layer-walk__pending-note" data-pending="true">
              {t('layer_walk.pending_placeholders')}
            </p>
            {inspectLayer !== null ? (
              <section
                className="layer-walk__inspect"
                role="region"
                aria-label={t('layer_walk.inspect_title', { name: inspectLayer.name })}
              >
                <header className="layer-walk__inspect-head">
                  <span className="layer-walk__inspect-title">
                    {t('layer_walk.inspect_title', { name: inspectLayer.name })}
                  </span>
                  <IconButton
                    icon="close"
                    size="xs"
                    label={t('layer_walk.inspect_close')}
                    onClick={() => setInspectName(null)}
                  />
                </header>
                <p className="layer-walk__inspect-badges">
                  {inspectLayer.current ? (
                    <span className="layer-walk__badge is-current">{t('layers.current')}</span>
                  ) : null}
                  {!inspectLayer.visible ? (
                    <span className="layer-walk__badge is-muted">{t('layer_walk.hidden')}</span>
                  ) : null}
                  {inspectLayer.overridden ? (
                    <span className="layer-walk__badge is-muted">{t('layers.overridden_marker')}</span>
                  ) : null}
                  {inspectLayer.locked ? (
                    <span className="layer-walk__badge is-muted">{t('layers.locked')}</span>
                  ) : null}
                  {inspectLayer.frozen ? (
                    <span className="layer-walk__badge is-muted">{t('layers.frozen')}</span>
                  ) : null}
                  {inspectLayer.off ? (
                    <span className="layer-walk__badge is-muted">{t('layers.off')}</span>
                  ) : null}
                  {!inspectLayer.plottable ? (
                    <span className="layer-walk__badge is-muted">{t('layers.no_plot')}</span>
                  ) : null}
                </p>
                <dl className="layer-walk__inspect-grid">
                  <div>
                    <dt>{t('layers.color')}</dt>
                    <dd>
                      {inspectLayer.color.rgb || '—'}
                      {inspectLayer.color.aci !== null
                        ? ` · ${t('layers.color.aci', { index: inspectLayer.color.aci })}`
                        : ''}
                    </dd>
                  </div>
                  {layerAttributes(inspectLayer).map(attribute => (
                    <div key={attribute.key}>
                      <dt>{t(attribute.labelKey)}</dt>
                      <dd>{attribute.value || '—'}</dd>
                    </div>
                  ))}
                </dl>
                <p className="layer-walk__inspect-hint">{t('layer_walk.inspect_hint')}</p>
              </section>
            ) : null}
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
            {notice !== null ? <p className="layer-walk__status" role="status">{notice}</p> : null}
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
