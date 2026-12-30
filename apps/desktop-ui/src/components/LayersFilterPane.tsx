// The Layer Properties Manager's collapsible Filters pane (AutoCAD 2024's
// left-hand filter list). It shows the seven official predefined filters in
// official order first (the evaluable ones are real — including the xref flag
// and per-viewport override filters — while the unmodelled xref-override /
// unreconciled entries are disabled pending placeholders), then this build's
// own stored-state filters, then the session-only user filters created by the
// Layer Filter Properties dialog. Choosing a runnable row sets the state filter
// (clearing the user filter) or applies a user filter (clearing the state
// filter); the "Invert filter" checkbox complements the matched rows.
//
// The header carries the official Filters toolbar entries: New Property Filter
// really opens the Layer Filter Properties dialog (creating a session user
// filter), while New Group Filter stays a disabled pending button (group filters
// need a drag/multi-select model this build does not have). Right-clicking the
// filter list opens the shared ContextMenu with the official Filter List
// Shortcut Menu order; Visibility (Off/On/Thaw/Freeze), Lock (Lock/Unlock) and
// Isolate Group (All Viewports / Active Viewport Only) write the host's stored
// off/frozen/locked flags through `store.setProperty`. The Visibility/Lock
// writes address the layers the selected filter shows; the Isolate writes
// address the layers it does not show, leaving the current layer alone (the
// official model-space action). New Properties Filter opens the dialog for a new
// filter, Properties edits the selected user filter, Delete removes it from the
// session list, Rename starts an inline session rename, and every unmodelled
// entry (VP Freeze, xref resets, group filters) stays disabled with a pending
// sentence. The menu is told which kind of filter is selected so a disabled
// Rename/Delete/Properties names the real reason (predefined entry, state filter,
// or no user filter). Every label comes from the catalog.
import React, { useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { useI18n } from '../context.ts';
import {
  LAYER_PREDEFINED_FILTERS,
  LAYER_STATE_FILTER_KEYS,
  filterLayersByState,
  isPredefinedFilterKey,
  layerFilterLabelKey,
} from '../layers/layer-filter.ts';
import type { LayerFilterKind, LayerFilterKey } from '../layers/layer-filter.ts';
import {
  filterLayersByUserFilter,
  sharedUserFilterStore,
  userFilterErrorKey,
} from '../layers/layer-user-filter.ts';
import type { LayerUserFilterErrorCode } from '../layers/layer-user-filter.ts';
import { sharedLayersStore } from '../layers/shared-store.ts';
import { filterListContextMenu, runLayerFilterMenuAction } from '../layers/layer-filter-menu.ts';
import type { LayerFilterIsolateFlag, LayerFilterMenuFlagKey } from '../layers/layer-filter-menu.ts';
import { ContextMenu } from './ContextMenu.tsx';
import { LayerFilterPropertiesDialog } from './LayerFilterPropertiesDialog.tsx';
import type { ContextMenuItem } from '../commands/context-menu.ts';

export interface LayersFilterPaneProps {
  readonly filter: LayerFilterKey;
  readonly onFilter: (filter: LayerFilterKey) => void;
  readonly invert: boolean;
  readonly onInvert: (value: boolean) => void;
  /** The selected session user filter id, or `null` when a state filter is active. */
  readonly userFilterId?: string | null;
  /** Select one session user filter (`null` clears it). */
  readonly onUserFilter?: (id: string | null) => void;
}

interface FilterMenuAnchor {
  readonly x: number;
  readonly y: number;
}

interface FilterRenameState {
  readonly id: string;
  readonly draft: string;
  readonly error: LayerUserFilterErrorCode | null;
}

export function LayersFilterPane({
  filter,
  onFilter,
  invert,
  onInvert,
  userFilterId = null,
  onUserFilter,
}: LayersFilterPaneProps) {
  const { t } = useI18n();
  const store = sharedLayersStore();
  const layersState = useSyncExternalStore(store.subscribe, store.getState);
  const userStore = sharedUserFilterStore();
  const userState = useSyncExternalStore(userStore.subscribe, userStore.getState);
  const asideRef = useRef<HTMLElement | null>(null);
  const renameRef = useRef<HTMLInputElement | null>(null);
  const dialogTriggerRef = useRef<HTMLElement | null>(null);
  const [menuAnchor, setMenuAnchor] = useState<FilterMenuAnchor | null>(null);
  const [propertiesOpen, setPropertiesOpen] = useState(false);
  const [propertiesFilterId, setPropertiesFilterId] = useState<string | null>(null);
  const [rename, setRename] = useState<FilterRenameState | null>(null);

  const activeUserFilter = userFilterId === null
    ? null
    : userState.filters.find(entry => entry.id === userFilterId) ?? null;

  // How many layers the selected filter shows right now: zero leaves the real
  // flag writes disabled (there is nothing to write), and a busy store's
  // single-flight flag blocks a second write while one is in flight.
  const matchedCount = useMemo(
    () => (activeUserFilter
      ? filterLayersByUserFilter(layersState.layers, activeUserFilter).length
      : filterLayersByState(layersState.layers, filter).length),
    [layersState.layers, filter, activeUserFilter],
  );
  // Which kind of row is selected: only a session user filter is stored data the
  // menu may rename/delete/edit; a predefined entry is built in and a state entry
  // is this build's local view.
  const filterKind: LayerFilterKind = activeUserFilter !== null
    ? 'user'
    : (isPredefinedFilterKey(filter) ? 'predefined' : 'state');
  // What each Isolate Group entry would change right now: the layers outside the
  // selected filter, minus the current layer, that are not already in the target
  // state. Zero disables the entry instead of offering a press that writes nothing.
  const isolateCounts = useMemo(() => {
    const matched = new Set(
      (activeUserFilter
        ? filterLayersByUserFilter(layersState.layers, activeUserFilter)
        : filterLayersByState(layersState.layers, filter)).map(row => row.name),
    );
    const outside = layersState.layers.filter(row => !matched.has(row.name) && !row.current);
    return {
      freeze: outside.filter(row => row.frozen !== true).length,
      off: outside.filter(row => row.off !== true).length,
    };
  }, [layersState.layers, filter, activeUserFilter]);
  const menuModel = useMemo(
    () => (menuAnchor
      ? filterListContextMenu({
        busy: layersState.busy,
        layerCount: matchedCount,
        userFilterId: activeUserFilter ? activeUserFilter.id : null,
        filterKind,
        isolate: isolateCounts,
      })
      : null),
    [menuAnchor, layersState.busy, matchedCount, activeUserFilter, filterKind, isolateCounts],
  );

  const renameId = rename === null ? null : rename.id;
  useEffect(() => {
    if (renameId === null) return;
    renameRef.current?.focus?.({ preventScroll: true });
    renameRef.current?.select?.();
  }, [renameId]);

  const openFilterMenu = (event: React.MouseEvent<HTMLElement>) => {
    // The inline filter-name field keeps its native text menu, the same rule
    // the layer row's rename field follows.
    if (event.target instanceof HTMLInputElement) return;
    event.preventDefault();
    event.stopPropagation();
    setMenuAnchor({ x: event.clientX, y: event.clientY });
  };

  const onFilterListKeyDown = (event: React.KeyboardEvent<HTMLElement>) => {
    if (event.key !== 'ContextMenu' && !(event.shiftKey && event.key === 'F10')) return;
    event.preventDefault();
    const target = event.target;
    const rect = target instanceof Element ? target.getBoundingClientRect() : null;
    if (rect) setMenuAnchor({ x: rect.left + 12, y: rect.bottom });
  };

  const restoreFilterFocus = () => {
    const activeRow = asideRef.current?.querySelector<HTMLButtonElement>('.layers__filter-item.is-active');
    const firstRow = asideRef.current?.querySelector<HTMLButtonElement>('.layers__filter-item:not([disabled])');
    (activeRow ?? firstRow)?.focus?.({ preventScroll: true });
  };

  const dismissFilterMenu = (restoreFocus: boolean) => {
    setMenuAnchor(null);
    if (restoreFocus) restoreFilterFocus();
  };

  // Opening the dialog keeps the trigger (toolbar button) so closing can hand
  // focus back; a menu open has no element trigger, so close returns to the
  // filter list's active row (or the list itself).
  const openPropertiesDialog = (trigger: HTMLElement | null, filterId: string | null = null) => {
    dialogTriggerRef.current = trigger;
    setMenuAnchor(null);
    setPropertiesFilterId(filterId);
    setPropertiesOpen(true);
  };

  const closePropertiesDialog = () => {
    setPropertiesOpen(false);
    setPropertiesFilterId(null);
    const trigger = dialogTriggerRef.current;
    dialogTriggerRef.current = null;
    if (trigger && trigger.isConnected) {
      trigger.focus?.({ preventScroll: true });
      return;
    }
    restoreFilterFocus();
  };

  // Sequential single-flight writes: the store refuses a second mutation while
  // one is in flight, so each layer is written and read back before the next.
  const writeFilterFlag = async (
    names: readonly string[],
    flag: LayerFilterMenuFlagKey,
    value: boolean,
  ) => {
    const payload = value ? 'true' : 'false';
    for (const name of names) {
      const ack = await store.setProperty(name, flag, payload);
      if (ack.kind !== 'ok') break;
    }
  };

  /**
   * Isolate Group: write `true` on the stored flag of every layer the selected
   * filter does **not** show, leaving the current layer alone (the official
   * model-space action of both entries — All Viewports freezes, Active Viewport
   * Only turns off). Layers already in the target state are skipped, so the
   * press writes only what it changes. Re-read at the press, like the
   * Visibility/Lock writes.
   */
  const isolateOutsideFilter = (flag: LayerFilterIsolateFlag) => {
    const current = store.getState();
    const matched = new Set(
      (activeUserFilter
        ? filterLayersByUserFilter(current.layers, activeUserFilter)
        : filterLayersByState(current.layers, filter)).map(row => row.name),
    );
    const names = current.layers
      .filter(row => !matched.has(row.name) && !row.current
        && (flag === 'frozen' ? row.frozen !== true : row.off !== true))
      .map(row => row.name);
    if (names.length > 0) void writeFilterFlag(names, flag, true);
  };

  const removeUserFilter = (id: string) => {
    userStore.remove(id);
    if (rename !== null && rename.id === id) setRename(null);
    if (activeUserFilter !== null && activeUserFilter.id === id) onUserFilter?.(null);
  };

  const beginRenameUserFilter = (id: string) => {
    const target = userState.filters.find(entry => entry.id === id);
    if (!target) return;
    setMenuAnchor(null);
    setRename({ id: target.id, draft: target.name, error: null });
  };

  const commitRename = () => {
    if (rename === null) return;
    const result = userStore.rename(rename.id, rename.draft);
    if (result.kind === 'error') {
      setRename(current => (current === null ? current : { ...current, error: result.code }));
      return;
    }
    setRename(null);
    restoreFilterFocus();
  };

  const cancelRename = () => {
    setRename(null);
    restoreFilterFocus();
  };

  const onRenameKeyDown = (event: React.KeyboardEvent<HTMLInputElement>) => {
    if (event.nativeEvent.isComposing) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      cancelRename();
      return;
    }
    if (event.key === 'Enter') {
      event.preventDefault();
      commitRename();
    }
  };

  const runFilterMenu = (item: ContextMenuItem) => {
    setMenuAnchor(null);
    // Re-read the store at the press: the menu is built from an earlier
    // snapshot, but the write applies to the layers the filter shows now.
    const names = activeUserFilter
      ? filterLayersByUserFilter(store.getState().layers, activeUserFilter).map(row => row.name)
      : filterLayersByState(store.getState().layers, filter).map(row => row.name);
    const selectedUserFilterId = activeUserFilter ? activeUserFilter.id : null;
    runLayerFilterMenuAction(item.id, {
      setFlag: (flag, value) => { void writeFilterFlag(names, flag, value); },
      isolate: isolateOutsideFilter,
      openPropertiesDialog: filterId => openPropertiesDialog(null, filterId),
      deleteUserFilter: removeUserFilter,
      renameUserFilter: beginRenameUserFilter,
    }, { userFilterId: selectedUserFilterId });
  };

  const toolPending = t('layers.filters.pending.filter_model');
  const userFilterActive = activeUserFilter !== null;

  return (
    <>
      <aside
        ref={asideRef}
        className="layers__filters"
        aria-label={t('layers.filters.title')}
        onContextMenu={openFilterMenu}
        onKeyDown={onFilterListKeyDown}
      >
        <div className="layers__filters-head">
          <span className="layers__filters-title">{t('layers.filters.title')}</span>
        </div>
        <div
          className="layers__filters-tools"
          role="toolbar"
          aria-label={t('layers.filters.toolbar')}
        >
          <button
            type="button"
            className="layers__filter-tool"
            title={t('layers.filter_props.open_tooltip')}
            aria-haspopup="dialog"
            aria-expanded={propertiesOpen}
            aria-label={t('layers.filters.new_property_filter')}
            onClick={event => openPropertiesDialog(event.currentTarget)}
          >
            {t('layers.filters.new_property_filter')}
          </button>
          <button
            type="button"
            className="layers__filter-tool"
            disabled
            title={toolPending}
            aria-label={t('layers.filters.new_group_filter')}
            data-pending-key="layers.filters.pending.filter_model"
          >
            {t('layers.filters.new_group_filter')}
          </button>
        </div>
        <ul
          className="layers__filter-tree"
          aria-label={t('layers.filter.label')}
        >
          {LAYER_PREDEFINED_FILTERS.map((entry, index) => {
            if (entry.key === null) {
              const pending = entry.pendingKey === undefined ? undefined : t(entry.pendingKey);
              return (
                <li key={entry.id} className="layers__filter-node">
                  <button
                    type="button"
                    className="layers__filter-item is-pending"
                    data-filter-pending={entry.id}
                    data-pending-key={entry.pendingKey}
                    disabled
                    aria-disabled="true"
                    title={pending}
                  >
                    {t(entry.labelKey)}
                  </button>
                </li>
              );
            }
            const key = entry.key;
            const active = !userFilterActive && key === filter;
            const hint = entry.hintKey === undefined ? undefined : t(entry.hintKey);
            return (
              <li key={entry.id} className="layers__filter-node">
                <button
                  type="button"
                  className={[
                    'layers__filter-item',
                    index === 0 ? 'layers__filter-item--root' : '',
                    active ? 'is-active' : '',
                  ].filter(Boolean).join(' ')}
                  data-filter={key}
                  aria-pressed={active}
                  title={hint}
                  onClick={() => onFilter(key)}
                >
                  {t(entry.labelKey)}
                </button>
              </li>
            );
          })}
          <li className="layers__filter-group" role="presentation">
            {t('layers.filters.state_group')}
          </li>
          {LAYER_STATE_FILTER_KEYS.map(key => {
            const active = !userFilterActive && key === filter;
            return (
              <li key={key} className="layers__filter-node">
                <button
                  type="button"
                  className={['layers__filter-item', active ? 'is-active' : ''].filter(Boolean).join(' ')}
                  data-filter={key}
                  aria-pressed={active}
                  onClick={() => onFilter(key)}
                >
                  {t(layerFilterLabelKey(key))}
                </button>
              </li>
            );
          })}
          <li className="layers__filter-group" role="presentation" data-user-filter-group="true">
            {t('layers.filters.user_group')}
          </li>
          {userState.filters.length === 0 ? (
            <li className="layers__filter-node">
              <span
                className="layers__filter-item is-pending"
                data-user-filter-empty="true"
                title={t('layers.filters.user_group_empty')}
              >
                {t('layers.filters.user_group_empty')}
              </span>
            </li>
          ) : userState.filters.map(entry => {
            const active = activeUserFilter?.id === entry.id;
            return (
              <li key={entry.id} className="layers__filter-node">
                <button
                  type="button"
                  className={['layers__filter-item', active ? 'is-active' : ''].filter(Boolean).join(' ')}
                  data-user-filter={entry.id}
                  aria-pressed={active}
                  title={t('layers.filters.user_filter_hint')}
                  onClick={() => onUserFilter?.(entry.id)}
                >
                  {entry.name}
                </button>
              </li>
            );
          })}
          {rename !== null ? (
            <li className="layers__filter-node" data-filter-rename={rename.id} style={{ flexWrap: 'wrap' }}>
              <input
                ref={renameRef}
                className="layer-filter-props__name"
                type="text"
                value={rename.draft}
                aria-label={t('layers.filter_props.filter_name')}
                aria-invalid={rename.error !== null ? true : undefined}
                style={{ flex: '1 1 auto', width: 'auto', minWidth: 0 }}
                onChange={event => {
                  const value = event.target.value;
                  setRename(current => (current === null ? current : { ...current, draft: value, error: null }));
                }}
                onKeyDown={onRenameKeyDown}
              />
              <button
                type="button"
                className="layers__filter-tool"
                onClick={commitRename}
              >
                {t('layers.filter_props.ok')}
              </button>
              <button
                type="button"
                className="layers__filter-tool"
                onClick={cancelRename}
              >
                {t('layers.filter_props.cancel')}
              </button>
              {rename.error !== null ? (
                <span role="alert" style={{ color: 'var(--danger)', fontSize: '10px' }}>
                  {t(userFilterErrorKey(rename.error))}
                </span>
              ) : null}
            </li>
          ) : null}
        </ul>
        <label className="layers__invert" title={t('layers.filter.invert_hint')}>
          <input
            type="checkbox"
            className="layers__invert-box"
            checked={invert}
            onChange={event => onInvert(event.target.checked)}
          />
          <span className="layers__invert-label">{t('layers.filter.invert')}</span>
        </label>
      </aside>
      {menuAnchor && menuModel ? createPortal(
        <ContextMenu
          menu={menuModel}
          anchor={menuAnchor}
          onRun={runFilterMenu}
          onDismiss={options => dismissFilterMenu(options.restoreFocus === true)}
        />,
        document.body,
      ) : null}
      {propertiesOpen ? (
        <LayerFilterPropertiesDialog
          initialFilterId={propertiesFilterId}
          onClose={closePropertiesDialog}
          onSaved={filter => onUserFilter?.(filter.id)}
        />
      ) : null}
    </>
  );
}
