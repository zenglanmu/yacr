// The filter list's right-click menu model (AutoCAD 2024's Filter List Shortcut
// Menu), pure data plus a dispatcher.
//
// The menu follows the official entries in official order:
// Visibility, Lock, Viewport, Isolate Group, Reset Xref Layer Properties,
// New Properties Filter, New Group Filter, Convert to Group Filter, Rename,
// Delete, Properties, Select Layers.
//
// The shared `ContextMenu` renders a flat list (it has no cascading submenu),
// so the official cascades are modelled here as a tree and flattened in menu
// order: a parent row is a disabled header whose pending sentence says the
// entries follow below, and its children are indented by `layers-palette.css`.
// The children of Visibility (Off / On / Thaw / Freeze) and Lock (Lock /
// Unlock) are real: they write the host's stored `off` / `frozen` / `locked`
// flags through `store.setProperty` for every layer the selected filter shows.
//
// Isolate Group's two children are real too, and they are exactly the official
// **model-space** branch of that cascade: "All Viewports" freezes every layer
// the selected filter does not show and "Active Viewport Only" turns those
// layers off, both leaving the current layer alone (official: "In model space,
// freezes all layers that are not included in the selected filter, except for
// the current layer" / "… turns off all layers that are not included the
// selected filters, except for the current layer"). They write the same stored
// `frozen` / `off` flags the Visibility cascade writes, and they skip layers
// already in the target state. The *layout viewport* half of the official entry
// is not wired through this filter list menu. The host does store per-viewport
// **freeze** overrides (`PaperViewport::layer_overrides`), the Viewport
// Overrides filter reads the drawing-wide `viewportOverridden` fact, and the
// Layer Properties Manager row menu writes one layer's freeze override with
// `VPLAYER FREEZE|THAW` — but this menu's Viewport cascade cannot write that
// override for every layer a filter shows, and the other per-viewport
// attributes (colour, linetype, lineweight, transparency, plot style) are not
// modelled at all. The Viewport children stay pending with a sentence naming
// exactly that gap; nothing here claims otherwise.
//
// `New Properties Filter` opens the Layer Filter Properties dialog for a new
// session user filter; `Properties`, `Rename` and `Delete` act on the selected
// session user filter (this build keeps user filters in session memory only,
// never in `.ymodel`). Their disabled sentence names *which* kind of filter is
// selected — a predefined entry is built in, a state entry is this build's own
// local view — instead of one catch-all sentence. Everything else — xref
// resets (no separate per-layer xref override record), filter-level viewport
// writes and group filters — is unwired in this menu and stays disabled with a
// pending sentence; nothing pretends to succeed.
import type { ContextMenuModel, ContextMenuItem, ContextMenuSection } from '../commands/context-menu.ts';
import type { LayerFilterKind } from './layer-filter.ts';
import {
  LAYER_FILTER_OPERATORS,
  LAYER_USER_FILTER_PROPERTIES,
} from './layer-user-filter.ts';
import { LAYER_FILTER_MENU_ACTIONS, LAYER_FILTER_MENU_DIALOG_IDS, LAYER_FILTER_MENU_IDS, LAYER_FILTER_MENU_ISOLATE_ACTIONS, LAYER_FILTER_MENU_ORDER, LAYER_FILTER_MENU_PENDING_IDS, LAYER_FILTER_MENU_SECTIONS, LAYER_FILTER_MENU_TOP_ORDER, LAYER_FILTER_MENU_TREE, LAYER_FILTER_PROPERTIES_DEFINITION_COLUMNS, LAYER_FILTER_PROPERTIES_DEFINITION_ROWS, LAYER_FILTER_PROPERTIES_DIALOG_ID, LAYER_FILTER_PROPERTIES_FIELDS, LAYER_FILTER_PROPERTIES_OPERATOR_OPTIONS, LAYER_FILTER_PROPERTIES_PREVIEW_COLUMNS, LAYER_FILTER_PROPERTIES_PROPERTY_OPTIONS, contextualPendingKey, filterListContextMenu, flattenNodes, runLayerFilterMenuAction } from "./properties-dialog.ts";
import type { LayerFilterIsolateFlag, LayerFilterMenuAction, LayerFilterMenuActions, LayerFilterMenuContext, LayerFilterMenuFlagKey, LayerFilterMenuNode, LayerFilterPropertiesColumn, LayerFilterPropertiesDefinitionRow, LayerFilterPropertiesField, LayerFilterPropertiesOption } from "./properties-dialog.ts";

/** One reference Filter preview row (official 2024 Annotation preview). */
export interface LayerFilterPropertiesPreviewRow {
  readonly id: string;
  readonly name: string;
  readonly onKey: string;
  readonly freezeKey: string;
  readonly lockKey: string;
  readonly plotKey: string;
  readonly color: string;
}

/** Reference preview rows from the official screenshot (not rendered; the dialog computes real rows). */
export const LAYER_FILTER_PROPERTIES_PREVIEW_ROWS: readonly LayerFilterPropertiesPreviewRow[] = Object.freeze([
  Object.freeze({
    id: 'PS_Annot',
    name: 'PS_Annot',
    onKey: 'layers.filter_props.state.on',
    freezeKey: 'layers.filter_props.state.thawed',
    lockKey: 'layers.filter_props.state.unlocked',
    plotKey: 'layers.filter_props.state.plotted',
    color: 'cyan',
  }),
  Object.freeze({
    id: 'TB_TEXT1',
    name: 'TB_TEXT1',
    onKey: 'layers.filter_props.state.on',
    freezeKey: 'layers.filter_props.state.thawed',
    lockKey: 'layers.filter_props.state.unlocked',
    plotKey: 'layers.filter_props.state.plotted',
    color: 'red',
  }),
  Object.freeze({
    id: 'TB_TEXT3',
    name: 'TB_TEXT3',
    onKey: 'layers.filter_props.state.on',
    freezeKey: 'layers.filter_props.state.thawed',
    lockKey: 'layers.filter_props.state.unlocked',
    plotKey: 'layers.filter_props.state.plotted',
    color: '160',
  }),
  Object.freeze({
    id: 'TB_TEXT4',
    name: 'TB_TEXT4',
    onKey: 'layers.filter_props.state.on',
    freezeKey: 'layers.filter_props.state.thawed',
    lockKey: 'layers.filter_props.state.unlocked',
    plotKey: 'layers.filter_props.state.plotted',
    color: 'blue',
  }),
]);

/** The three footer buttons, in official left-to-right order. */
export const LAYER_FILTER_PROPERTIES_FOOTER_IDS: readonly string[] = Object.freeze([
  'ok',
  'cancel',
  'help',
]);

/** One real entry that opens the Layer Filter Properties dialog. */
export interface LayerFilterPropertiesEntry {
  readonly id: string;
  readonly trigger: 'toolbar' | 'menu';
  readonly labelKey: string;
}

/** The three real entries wired to open the dialog (panel + Filter List menu). */
export const LAYER_FILTER_PROPERTIES_ENTRIES: readonly LayerFilterPropertiesEntry[] = Object.freeze([
  Object.freeze({
    id: 'panel.new_property_filter',
    trigger: 'toolbar',
    labelKey: 'layers.filters.new_property_filter',
  }),
  Object.freeze({
    id: LAYER_FILTER_MENU_IDS.newPropertiesFilter,
    trigger: 'menu',
    labelKey: 'layers.filter_menu.new_properties_filter',
  }),
  Object.freeze({
    id: LAYER_FILTER_MENU_IDS.properties,
    trigger: 'menu',
    labelKey: 'layers.filter_menu.properties',
  }),
]);
export { LAYER_FILTER_MENU_ACTIONS, LAYER_FILTER_MENU_DIALOG_IDS, LAYER_FILTER_MENU_IDS, LAYER_FILTER_MENU_ISOLATE_ACTIONS, LAYER_FILTER_MENU_ORDER, LAYER_FILTER_MENU_PENDING_IDS, LAYER_FILTER_MENU_SECTIONS, LAYER_FILTER_MENU_TOP_ORDER, LAYER_FILTER_MENU_TREE, LAYER_FILTER_PROPERTIES_DEFINITION_COLUMNS, LAYER_FILTER_PROPERTIES_DEFINITION_ROWS, LAYER_FILTER_PROPERTIES_DIALOG_ID, LAYER_FILTER_PROPERTIES_FIELDS, LAYER_FILTER_PROPERTIES_OPERATOR_OPTIONS, LAYER_FILTER_PROPERTIES_PREVIEW_COLUMNS, LAYER_FILTER_PROPERTIES_PROPERTY_OPTIONS, filterListContextMenu, runLayerFilterMenuAction } from "./properties-dialog.ts";
export type { LayerFilterIsolateFlag, LayerFilterMenuAction, LayerFilterMenuActions, LayerFilterMenuContext, LayerFilterMenuFlagKey, LayerFilterMenuNode, LayerFilterPropertiesColumn, LayerFilterPropertiesDefinitionRow, LayerFilterPropertiesField, LayerFilterPropertiesOption } from "./properties-dialog.ts";
