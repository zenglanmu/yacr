// The Layer Properties Manager's collapsible Filters pane (AutoCAD 2024's
// left-hand filter list). It shows the seven official predefined filters in
// official order first (the evaluable ones are real, the unmodelled xref /
// viewport / unreconciled entries are disabled pending placeholders), then this
// build's own stored-state filters as a secondary group. Choosing a runnable
// row sets the state filter and the "Invert filter" checkbox complements the
// matched rows.
//
// The header carries the official Filters toolbar entries: New Property Filter
// really opens the Layer Filter Properties dialog (whose fields stay disabled
// pending while this build has no named user filter storage), while New Group
// Filter stays a disabled pending button (group filters need a drag/multi-select
// model this build does not have). Right-clicking the filter list opens the
// shared ContextMenu with the official Filter List Shortcut Menu order;
// Visibility (Off/On/Thaw/Freeze) and Lock (Lock/Unlock) write the host's
// stored off/frozen/locked flags through `store.setProperty` for the layers the
// selected filter shows, New Properties Filter and Properties open the same
// dialog, and every unmodelled entry stays disabled with a pending sentence.
// Every label comes from the catalog.
import React, { useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { useI18n } from '../context.ts';
import {
  LAYER_PREDEFINED_FILTERS,
  LAYER_STATE_FILTER_KEYS,
  filterLayersByState,
  layerFilterLabelKey,
} from '../layers/layer-filter.ts';
import type { LayerFilterKey } from '../layers/layer-filter.ts';
import { sharedLayersStore } from '../layers/shared-store.ts';
import { filterListContextMenu, runLayerFilterMenuAction } from '../layers/layer-filter-menu.ts';
import type { LayerFilterMenuFlagKey } from '../layers/layer-filter-menu.ts';
import { ContextMenu } from './ContextMenu.tsx';
import { LayerFilterPropertiesDialog } from './LayerFilterPropertiesDialog.tsx';
import type { ContextMenuItem } from '../commands/context-menu.ts';

export interface LayersFilterPaneProps {
  readonly filter: LayerFilterKey;
  readonly onFilter: (filter: LayerFilterKey) => void;
  readonly invert: boolean;
  readonly onInvert: (value: boolean) => void;
}

interface FilterMenuAnchor {
  readonly x: number;
  readonly y: number;
}

export function LayersFilterPane({ filter, onFilter, invert, onInvert }: LayersFilterPaneProps) {
  const { t } = useI18n();
  const store = sharedLayersStore();
  const layersState = useSyncExternalStore(store.subscribe, store.getState);
  const asideRef = useRef<HTMLElement | null>(null);
  const dialogTriggerRef = useRef<HTMLElement | null>(null);
  const [menuAnchor, setMenuAnchor] = useState<FilterMenuAnchor | null>(null);
  const [propertiesOpen, setPropertiesOpen] = useState(false);

  // How many layers the selected filter shows right now: zero leaves the real
  // flag writes disabled (there is nothing to write), and a busy store's
  // single-flight flag blocks a second write while one is in flight.
  const matchedCount = useMemo(
    () => filterLayersByState(layersState.layers, filter).length,
    [layersState.layers, filter],
  );
  const menuModel = useMemo(
    () => (menuAnchor
      ? filterListContextMenu({ busy: layersState.busy, layerCount: matchedCount })
      : null),
    [menuAnchor, layersState.busy, matchedCount],
  );

  const openFilterMenu = (event: React.MouseEvent<HTMLElement>) => {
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
  const openPropertiesDialog = (trigger: HTMLElement | null) => {
    dialogTriggerRef.current = trigger;
    setMenuAnchor(null);
    setPropertiesOpen(true);
  };

  const closePropertiesDialog = () => {
    setPropertiesOpen(false);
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

  const runFilterMenu = (item: ContextMenuItem) => {
    setMenuAnchor(null);
    // Re-read the store at the press: the menu is built from an earlier
    // snapshot, but the write applies to the layers the filter shows now.
    const names = filterLayersByState(store.getState().layers, filter).map(row => row.name);
    runLayerFilterMenuAction(item.id, {
      setFlag: (flag, value) => { void writeFilterFlag(names, flag, value); },
      openPropertiesDialog: () => openPropertiesDialog(null),
    });
  };

  const toolPending = t('layers.filters.pending.filter_model');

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
            const active = key === filter;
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
            const active = key === filter;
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
        <LayerFilterPropertiesDialog onClose={closePropertiesDialog} />
      ) : null}
    </>
  );
}
