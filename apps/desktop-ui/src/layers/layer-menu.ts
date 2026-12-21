// The layer row's right-click context menu model, pure data only.
//
// The menu follows AutoCAD 2024's official "Layer List Shortcut Menu" item for
// item: the same 24 entries, in the same order, with the official English
// labels. `ContextMenu` is the shared overlay the CAD partition already uses;
// this file builds the same `ContextMenuModel` shape, so the palette portals
// one menu without inventing a second menu component.
//
// Two rules, the same ones the CAD shortcut menu keeps:
//
//  * **Nothing is hidden.** All 24 official entries are always present in the
//    fixed order with a stable id and a catalog key. An entry that cannot run
//    right now (busy, already current, default layer, nothing selected) is
//    `enabled: false` instead of disappearing.
//  * **An unmodelled or unavailable action says so.** This build has no layer
//    description, xref properties or layer merge, so those entries stay
//    disabled with a `pendingKey` refusal sentence rendered as the item's title
//    by `ContextMenu`. The per-viewport actions are real when the active space
//    is a paper layout with a live viewport: **VP Freeze Layer** (freeze this
//    layer in the current viewport), **VP Thaw Layer in All Viewports** (thaw
//    this layer in every viewport of the active layout) and **Remove Viewport
//    Overrides For** (the palette's scope confirmation) run the host's existing
//    `VPLAYER` lines. Without a document, in model space, without a viewport or
//    for a name the typed grammar cannot carry, those three entries disable
//    with the catalog's exact reason. Only the per-viewport freeze override is
//    modelled: the colour, linetype, lineweight, transparency and plot-style
//    viewport columns stay unmodelled disabled placeholders.
//
// Nothing here runs a write, imports the host or holds a callback: the model is
// plain data, and `LayersPalette` owns the callbacks the dispatcher receives.
import type { ContextMenuModel, ContextMenuItem } from '../commands/context-menu.ts';
import type { LayerRow } from './layers.ts';
import { deletableLayer } from './layer-labels.ts';
import {
  sameLayerNameSet,
  selectAllButCurrentLayers,
} from './layer-row-selection.ts';
import { EMPTY_LAYER_VP_CONTEXT, layerVpUnavailableReason } from './layer-vp-actions.ts';
import type { LayerVpContext } from './layer-vp-actions.ts';

/** The stable item ids of the layer row context menu, in official order. */
export const LAYER_MENU_IDS = Object.freeze({
  showFilterTree: 'layer.show_filter_tree',
  showFiltersInLayerList: 'layer.show_filters_in_layer_list',
  setCurrent: 'layer.set_current',
  newLayer: 'layer.new_layer',
  rename: 'layer.rename_layer',
  delete: 'layer.delete_layer',
  changeDescription: 'layer.change_description',
  removeFromGroupFilter: 'layer.remove_from_group_filter',
  resetXrefLayerProperties: 'layer.reset_xref_layer_properties',
  reconcileLayer: 'layer.reconcile_layer',
  removeViewportOverrides: 'layer.remove_viewport_overrides',
  newLayerFrozenInAllViewports: 'layer.new_layer_frozen_in_all_viewports',
  vpFreezeLayer: 'layer.vp_freeze_layer',
  vpThawLayerInAllViewports: 'layer.vp_thaw_layer_in_all_viewports',
  isolateSelectedLayers: 'layer.isolate_selected_layers',
  mergeSelectedLayersTo: 'layer.merge_selected_layers_to',
  selectAll: 'layer.select_all',
  clearAll: 'layer.clear_all',
  selectAllButCurrent: 'layer.select_all_but_current',
  invertSelection: 'layer.invert_selection',
  invertLayerFilter: 'layer.invert_layer_filter',
  layerFilters: 'layer.layer_filters',
  saveLayerStates: 'layer.save_layer_states',
  restoreLayerState: 'layer.restore_layer_state',
});

/** The official 24 item ids, in menu order (the contract tests pin this). */
export const LAYER_MENU_ORDER: readonly string[] = Object.freeze([
  LAYER_MENU_IDS.showFilterTree,
  LAYER_MENU_IDS.showFiltersInLayerList,
  LAYER_MENU_IDS.setCurrent,
  LAYER_MENU_IDS.newLayer,
  LAYER_MENU_IDS.rename,
  LAYER_MENU_IDS.delete,
  LAYER_MENU_IDS.changeDescription,
  LAYER_MENU_IDS.removeFromGroupFilter,
  LAYER_MENU_IDS.resetXrefLayerProperties,
  LAYER_MENU_IDS.reconcileLayer,
  LAYER_MENU_IDS.removeViewportOverrides,
  LAYER_MENU_IDS.newLayerFrozenInAllViewports,
  LAYER_MENU_IDS.vpFreezeLayer,
  LAYER_MENU_IDS.vpThawLayerInAllViewports,
  LAYER_MENU_IDS.isolateSelectedLayers,
  LAYER_MENU_IDS.mergeSelectedLayersTo,
  LAYER_MENU_IDS.selectAll,
  LAYER_MENU_IDS.clearAll,
  LAYER_MENU_IDS.selectAllButCurrent,
  LAYER_MENU_IDS.invertSelection,
  LAYER_MENU_IDS.invertLayerFilter,
  LAYER_MENU_IDS.layerFilters,
  LAYER_MENU_IDS.saveLayerStates,
  LAYER_MENU_IDS.restoreLayerState,
]);

/** The stable section ids, in rendering order. */
export const LAYER_MENU_SECTIONS = Object.freeze([
  'layer.filters',
  'layer.edit',
  'layer.properties',
  'layer.select',
  'layer.view',
  'layer.states',
] as const);

/** The entries this build cannot honestly execute (disabled + refusal sentence). */
export const LAYER_MENU_PENDING_IDS: readonly string[] = Object.freeze([
  LAYER_MENU_IDS.showFiltersInLayerList,
  LAYER_MENU_IDS.changeDescription,
  LAYER_MENU_IDS.removeFromGroupFilter,
  LAYER_MENU_IDS.resetXrefLayerProperties,
  LAYER_MENU_IDS.reconcileLayer,
  LAYER_MENU_IDS.newLayerFrozenInAllViewports,
  LAYER_MENU_IDS.isolateSelectedLayers,
  LAYER_MENU_IDS.mergeSelectedLayersTo,
]);

/** Everything the menu model reads from the palette's current state. */
export interface LayerMenuContext {
  /** The store's single-flight flag: a write in flight disables write entries. */
  readonly busy?: boolean;
  /** Whether the left-hand Filters pane is open (Show Filter Tree's check mark). */
  readonly filtersOpen?: boolean;
  /** Whether the Invert filter checkbox is on (Invert Layer Filter's check mark). */
  readonly invertFilter?: boolean;
  /** The layer names selected in the list (the Select All family reads this). */
  readonly selected?: ReadonlySet<string>;
  /** The rows currently displayed, in list order; defaults to the menu's row. */
  readonly rows?: readonly LayerRow[];
  /** Whether the host answered a layer table a create could be written into. */
  readonly canCreate?: boolean;
  /** The live paper/viewport facts the three per-viewport actions gate on. */
  readonly vp?: LayerVpContext;
}

/**
 * The structured `QSELECT LAYER = <name>` line selecting every entity on one
 * layer, or `null` when the name cannot be expressed in the host tokenizer
 * (empty, control characters, or an embedded double quote). It is not part of
 * the official 24-item Layer List Shortcut Menu; the helper remains for callers
 * that want the read-only selection query.
 */
export function layerSelectCommand(rawName: unknown): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0 || /[\u0000-\u001f\u007f"]/.test(name)) return null;
  const token = /\s/.test(name) ? `"${name}"` : name;
  return `QSELECT LAYER = ${token}`;
}

const NO_SELECTION: ReadonlySet<string> = new Set<string>();

function item(
  id: string,
  key: string,
  enabled: boolean,
  options: { readonly checked?: boolean } = {},
): ContextMenuItem {
  return {
    id,
    key,
    command: null,
    enabled,
    ...(options.checked === undefined ? {} : { checked: options.checked }),
  };
}

function pendingItem(id: string, key: string, pendingKey: string): ContextMenuItem {
  return { id, key, command: null, enabled: false, pendingKey };
}

/**
 * The context menu for one layer row.
 *
 * `busy` only disables entries that write or open a write form; the local view
 * entries (filter toggles, selection, Layer States dialog) stay available.
 * The delete entry is disabled for the default layer `0`, "Set Current" is
 * disabled when this row already is current, and the Select All family states
 * whether it would change the current row selection.
 */
export function layerContextMenu(
  layer: LayerRow,
  context: LayerMenuContext = {},
): ContextMenuModel {
  const {
    busy = false,
    filtersOpen = false,
    invertFilter = false,
    selected = NO_SELECTION,
    rows = [layer],
    canCreate = true,
    vp = EMPTY_LAYER_VP_CONTEXT,
  } = context;
  const displayed = new Set(rows.map(row => row.name));
  const allButCurrent = selectAllButCurrentLayers(rows);
  const editable = !busy;
  const vpReason = layerVpUnavailableReason(layer, vp);
  const vpItem = (id: string, key: string): ContextMenuItem => (
    vpReason !== null
      ? { id, key, command: null, enabled: false, pendingKey: vpReason }
      : item(id, key, editable)
  );

  return {
    sections: [
      {
        id: LAYER_MENU_SECTIONS[0],
        items: [
          item(LAYER_MENU_IDS.showFilterTree, 'layers.menu.show_filter_tree', true, { checked: filtersOpen }),
          pendingItem(
            LAYER_MENU_IDS.showFiltersInLayerList,
            'layers.menu.show_filters_in_layer_list',
            'layers.menu.pending.show_filters_in_layer_list',
          ),
        ],
      },
      {
        id: LAYER_MENU_SECTIONS[1],
        items: [
          item(LAYER_MENU_IDS.setCurrent, 'layers.menu.set_current', editable && !layer.current),
          item(LAYER_MENU_IDS.newLayer, 'layers.menu.new_layer', editable && canCreate),
          item(LAYER_MENU_IDS.rename, 'layers.menu.rename_layer', editable),
          item(LAYER_MENU_IDS.delete, 'layers.menu.delete_layer', editable && deletableLayer(layer.name)),
        ],
      },
      {
        id: LAYER_MENU_SECTIONS[2],
        items: [
          pendingItem(
            LAYER_MENU_IDS.changeDescription,
            'layers.menu.change_description',
            'layers.menu.pending.change_description',
          ),
          pendingItem(
            LAYER_MENU_IDS.removeFromGroupFilter,
            'layers.menu.remove_from_group_filter',
            'layers.menu.pending.remove_from_group_filter',
          ),
          pendingItem(
            LAYER_MENU_IDS.resetXrefLayerProperties,
            'layers.menu.reset_xref_layer_properties',
            'layers.menu.pending.reset_xref_layer_properties',
          ),
          pendingItem(
            LAYER_MENU_IDS.reconcileLayer,
            'layers.menu.reconcile_layer',
            'layers.menu.pending.reconcile_layer',
          ),
          vpItem(LAYER_MENU_IDS.removeViewportOverrides, 'layers.menu.remove_viewport_overrides'),
          pendingItem(
            LAYER_MENU_IDS.newLayerFrozenInAllViewports,
            'layers.menu.new_layer_frozen_in_all_viewports',
            'layers.menu.pending.new_layer_frozen_in_all_viewports',
          ),
          vpItem(LAYER_MENU_IDS.vpFreezeLayer, 'layers.menu.vp_freeze_layer'),
          vpItem(LAYER_MENU_IDS.vpThawLayerInAllViewports, 'layers.menu.vp_thaw_layer_in_all_viewports'),
        ],
      },
      {
        id: LAYER_MENU_SECTIONS[3],
        items: [
          pendingItem(
            LAYER_MENU_IDS.isolateSelectedLayers,
            'layers.menu.isolate_selected_layers',
            'layers.menu.pending.isolate_selected_layers',
          ),
          pendingItem(
            LAYER_MENU_IDS.mergeSelectedLayersTo,
            'layers.menu.merge_selected_layers_to',
            'layers.menu.pending.merge_selected_layers_to',
          ),
          item(
            LAYER_MENU_IDS.selectAll,
            'layers.menu.select_all',
            rows.length > 0 && !sameLayerNameSet(selected, displayed),
          ),
          item(LAYER_MENU_IDS.clearAll, 'layers.menu.clear_all', selected.size > 0),
          item(
            LAYER_MENU_IDS.selectAllButCurrent,
            'layers.menu.select_all_but_current',
            allButCurrent.size > 0 && !sameLayerNameSet(selected, allButCurrent),
          ),
          item(LAYER_MENU_IDS.invertSelection, 'layers.menu.invert_selection', rows.length > 0),
        ],
      },
      {
        id: LAYER_MENU_SECTIONS[4],
        items: [
          item(LAYER_MENU_IDS.invertLayerFilter, 'layers.menu.invert_layer_filter', true, { checked: invertFilter }),
          item(LAYER_MENU_IDS.layerFilters, 'layers.menu.layer_filters', true),
        ],
      },
      {
        id: LAYER_MENU_SECTIONS[5],
        items: [
          item(LAYER_MENU_IDS.saveLayerStates, 'layers.menu.save_layer_states', true),
          item(LAYER_MENU_IDS.restoreLayerState, 'layers.menu.restore_layer_state', true),
        ],
      },
    ],
  };
}

/** The callbacks the palette hands `runLayerMenuAction` for one run. */
export interface LayerMenuActions {
  readonly setCurrent: (layer: LayerRow) => void;
  readonly newLayer: () => void;
  readonly rename: (layer: LayerRow) => void;
  readonly delete: (layer: LayerRow) => void;
  readonly toggleFilters: () => void;
  readonly openFilters: () => void;
  readonly toggleInvertFilter: () => void;
  readonly selectAll: () => void;
  readonly clearAll: () => void;
  readonly selectAllButCurrent: () => void;
  readonly invertSelection: () => void;
  readonly openLayerStates: () => void;
  /** Real per-viewport row actions (absent callbacks are `false`, never claimed). */
  readonly vpFreeze?: (layer: LayerRow) => void;
  readonly vpThawAll?: (layer: LayerRow) => void;
  readonly removeViewportOverrides?: (layer: LayerRow) => void;
}

/**
 * Dispatch one menu item id to the palette's existing handlers.
 *
 * Returns `true` when the id names a real action this build executes and
 * `false` for a pending or unknown id (which must never claim success). The
 * dispatcher only routes; every write still goes through the palette's existing
 * store single-flight path or the Layer States dialog.
 */
export function runLayerMenuAction(
  id: string,
  layer: LayerRow,
  actions: LayerMenuActions,
): boolean {
  switch (id) {
    case LAYER_MENU_IDS.showFilterTree:
      actions.toggleFilters();
      return true;
    case LAYER_MENU_IDS.setCurrent:
      actions.setCurrent(layer);
      return true;
    case LAYER_MENU_IDS.newLayer:
      actions.newLayer();
      return true;
    case LAYER_MENU_IDS.rename:
      actions.rename(layer);
      return true;
    case LAYER_MENU_IDS.delete:
      actions.delete(layer);
      return true;
    case LAYER_MENU_IDS.selectAll:
      actions.selectAll();
      return true;
    case LAYER_MENU_IDS.clearAll:
      actions.clearAll();
      return true;
    case LAYER_MENU_IDS.selectAllButCurrent:
      actions.selectAllButCurrent();
      return true;
    case LAYER_MENU_IDS.invertSelection:
      actions.invertSelection();
      return true;
    case LAYER_MENU_IDS.invertLayerFilter:
      actions.toggleInvertFilter();
      return true;
    case LAYER_MENU_IDS.layerFilters:
      actions.openFilters();
      return true;
    case LAYER_MENU_IDS.saveLayerStates:
    case LAYER_MENU_IDS.restoreLayerState:
      actions.openLayerStates();
      return true;
    case LAYER_MENU_IDS.vpFreezeLayer:
      if (!actions.vpFreeze) return false;
      actions.vpFreeze(layer);
      return true;
    case LAYER_MENU_IDS.vpThawLayerInAllViewports:
      if (!actions.vpThawAll) return false;
      actions.vpThawAll(layer);
      return true;
    case LAYER_MENU_IDS.removeViewportOverrides:
      if (!actions.removeViewportOverrides) return false;
      actions.removeViewportOverrides(layer);
      return true;
    default:
      return false;
  }
}
