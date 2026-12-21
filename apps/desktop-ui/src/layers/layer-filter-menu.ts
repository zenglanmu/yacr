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

/** The stable id of the Layer Filter Properties dialog opened by the menu/pane. */
export const LAYER_FILTER_PROPERTIES_DIALOG_ID = 'layer-filter-properties';

/** The stable item ids of the filter list shortcut menu. */
export const LAYER_FILTER_MENU_IDS = Object.freeze({
  visibility: 'layer_filter.visibility',
  visibilityOff: 'layer_filter.visibility.off',
  visibilityOn: 'layer_filter.visibility.on',
  visibilityThaw: 'layer_filter.visibility.thaw',
  visibilityFreeze: 'layer_filter.visibility.freeze',
  lock: 'layer_filter.lock',
  lockLock: 'layer_filter.lock.lock',
  lockUnlock: 'layer_filter.lock.unlock',
  viewport: 'layer_filter.viewport',
  viewportVpFreeze: 'layer_filter.viewport.vp_freeze',
  viewportVpThaw: 'layer_filter.viewport.vp_thaw',
  isolateGroup: 'layer_filter.isolate_group',
  isolateAllViewports: 'layer_filter.isolate_group.all_viewports',
  isolateActiveViewportOnly: 'layer_filter.isolate_group.active_viewport_only',
  resetXrefLayerProperties: 'layer_filter.reset_xref_layer_properties',
  newPropertiesFilter: 'layer_filter.new_properties_filter',
  newGroupFilter: 'layer_filter.new_group_filter',
  convertToGroupFilter: 'layer_filter.convert_to_group_filter',
  rename: 'layer_filter.rename',
  delete: 'layer_filter.delete',
  properties: 'layer_filter.properties',
  selectLayers: 'layer_filter.select_layers',
  selectLayersAdd: 'layer_filter.select_layers.add',
  selectLayersReplace: 'layer_filter.select_layers.replace',
});

/** One live tree node: label, optional pending sentence, optional children. */
export interface LayerFilterMenuNode {
  readonly id: string;
  /** The catalog key for the official label. */
  readonly labelKey: string;
  /** Present when this build cannot run the entry. */
  readonly pendingKey?: string;
  /** Present when activating the entry opens the Layer Filter Properties dialog. */
  readonly openDialog?: string;
  /** Official cascade entries; the shared menu renders them right after the parent. */
  readonly children?: readonly LayerFilterMenuNode[];
}

/** The official top-level order (the contract tests pin this). */
export const LAYER_FILTER_MENU_TOP_ORDER: readonly string[] = Object.freeze([
  LAYER_FILTER_MENU_IDS.visibility,
  LAYER_FILTER_MENU_IDS.lock,
  LAYER_FILTER_MENU_IDS.viewport,
  LAYER_FILTER_MENU_IDS.isolateGroup,
  LAYER_FILTER_MENU_IDS.resetXrefLayerProperties,
  LAYER_FILTER_MENU_IDS.newPropertiesFilter,
  LAYER_FILTER_MENU_IDS.newGroupFilter,
  LAYER_FILTER_MENU_IDS.convertToGroupFilter,
  LAYER_FILTER_MENU_IDS.rename,
  LAYER_FILTER_MENU_IDS.delete,
  LAYER_FILTER_MENU_IDS.properties,
  LAYER_FILTER_MENU_IDS.selectLayers,
]);

/** The official menu entries as a tree, in official order. */
export const LAYER_FILTER_MENU_TREE: readonly LayerFilterMenuNode[] = Object.freeze([
  Object.freeze({
    id: LAYER_FILTER_MENU_IDS.visibility,
    labelKey: 'layers.filter_menu.visibility',
    pendingKey: 'layers.filter_menu.pending.submenu',
    children: Object.freeze([
      Object.freeze({ id: LAYER_FILTER_MENU_IDS.visibilityOff, labelKey: 'layers.filter_menu.visibility_off' }),
      Object.freeze({ id: LAYER_FILTER_MENU_IDS.visibilityOn, labelKey: 'layers.filter_menu.visibility_on' }),
      Object.freeze({ id: LAYER_FILTER_MENU_IDS.visibilityThaw, labelKey: 'layers.filter_menu.visibility_thaw' }),
      Object.freeze({ id: LAYER_FILTER_MENU_IDS.visibilityFreeze, labelKey: 'layers.filter_menu.visibility_freeze' }),
    ]),
  }),
  Object.freeze({
    id: LAYER_FILTER_MENU_IDS.lock,
    labelKey: 'layers.filter_menu.lock',
    pendingKey: 'layers.filter_menu.pending.submenu',
    children: Object.freeze([
      Object.freeze({ id: LAYER_FILTER_MENU_IDS.lockLock, labelKey: 'layers.filter_menu.lock_lock' }),
      Object.freeze({ id: LAYER_FILTER_MENU_IDS.lockUnlock, labelKey: 'layers.filter_menu.lock_unlock' }),
    ]),
  }),
  Object.freeze({
    id: LAYER_FILTER_MENU_IDS.viewport,
    labelKey: 'layers.filter_menu.viewport',
    pendingKey: 'layers.filter_menu.pending.submenu',
    children: Object.freeze([
      Object.freeze({
        id: LAYER_FILTER_MENU_IDS.viewportVpFreeze,
        labelKey: 'layers.filter_menu.viewport_vp_freeze',
        pendingKey: 'layers.filter_menu.pending.viewport',
      }),
      Object.freeze({
        id: LAYER_FILTER_MENU_IDS.viewportVpThaw,
        labelKey: 'layers.filter_menu.viewport_vp_thaw',
        pendingKey: 'layers.filter_menu.pending.viewport',
      }),
    ]),
  }),
  Object.freeze({
    id: LAYER_FILTER_MENU_IDS.isolateGroup,
    labelKey: 'layers.filter_menu.isolate_group',
    pendingKey: 'layers.filter_menu.pending.submenu',
    children: Object.freeze([
      Object.freeze({
        id: LAYER_FILTER_MENU_IDS.isolateAllViewports,
        labelKey: 'layers.filter_menu.isolate_all_viewports',
      }),
      Object.freeze({
        id: LAYER_FILTER_MENU_IDS.isolateActiveViewportOnly,
        labelKey: 'layers.filter_menu.isolate_active_viewport_only',
      }),
    ]),
  }),
  Object.freeze({
    id: LAYER_FILTER_MENU_IDS.resetXrefLayerProperties,
    labelKey: 'layers.filter_menu.reset_xref_layer_properties',
    pendingKey: 'layers.filter_menu.pending.xref',
  }),
  Object.freeze({
    id: LAYER_FILTER_MENU_IDS.newPropertiesFilter,
    labelKey: 'layers.filter_menu.new_properties_filter',
    openDialog: LAYER_FILTER_PROPERTIES_DIALOG_ID,
  }),
  Object.freeze({
    id: LAYER_FILTER_MENU_IDS.newGroupFilter,
    labelKey: 'layers.filter_menu.new_group_filter',
    pendingKey: 'layers.filter_menu.pending.user_filters',
  }),
  Object.freeze({
    id: LAYER_FILTER_MENU_IDS.convertToGroupFilter,
    labelKey: 'layers.filter_menu.convert_to_group_filter',
    pendingKey: 'layers.filter_menu.pending.user_filters',
  }),
  Object.freeze({
    id: LAYER_FILTER_MENU_IDS.rename,
    labelKey: 'layers.filter_menu.rename',
  }),
  Object.freeze({
    id: LAYER_FILTER_MENU_IDS.delete,
    labelKey: 'layers.filter_menu.delete',
  }),
  Object.freeze({
    id: LAYER_FILTER_MENU_IDS.properties,
    labelKey: 'layers.filter_menu.properties',
    openDialog: LAYER_FILTER_PROPERTIES_DIALOG_ID,
  }),
  Object.freeze({
    id: LAYER_FILTER_MENU_IDS.selectLayers,
    labelKey: 'layers.filter_menu.select_layers',
    pendingKey: 'layers.filter_menu.pending.submenu',
    children: Object.freeze([
      Object.freeze({
        id: LAYER_FILTER_MENU_IDS.selectLayersAdd,
        labelKey: 'layers.filter_menu.select_layers_add',
        pendingKey: 'layers.filter_menu.pending.select_layers',
      }),
      Object.freeze({
        id: LAYER_FILTER_MENU_IDS.selectLayersReplace,
        labelKey: 'layers.filter_menu.select_layers_replace',
        pendingKey: 'layers.filter_menu.pending.select_layers',
      }),
    ]),
  }),
]);

/** Flatten a node list parents-first, preserving official order. */
function flattenNodes(nodes: readonly LayerFilterMenuNode[]): LayerFilterMenuNode[] {
  const flat: LayerFilterMenuNode[] = [];
  for (const node of nodes) {
    flat.push(node);
    if (node.children) flat.push(...flattenNodes(node.children));
  }
  return flat;
}

/** The rendered flat order (top-level entries with their cascade children). */
export const LAYER_FILTER_MENU_ORDER: readonly string[] = Object.freeze(
  flattenNodes(LAYER_FILTER_MENU_TREE).map(node => node.id),
);

/** The menu entries that open the Layer Filter Properties dialog. */
export const LAYER_FILTER_MENU_DIALOG_IDS: readonly string[] = Object.freeze(
  flattenNodes(LAYER_FILTER_MENU_TREE)
    .filter(node => node.openDialog !== undefined)
    .map(node => node.id),
);

/** Every entry this build cannot run (disabled + pending sentence). */
export const LAYER_FILTER_MENU_PENDING_IDS: readonly string[] = Object.freeze(
  flattenNodes(LAYER_FILTER_MENU_TREE)
    .filter(node => typeof node.pendingKey === 'string')
    .map(node => node.id),
);

/** The three menu sections, in rendering order (the separators the official menu shows). */
export const LAYER_FILTER_MENU_SECTIONS = Object.freeze([
  'layer_filter.modify',
  'layer_filter.new',
  'layer_filter.edit',
  'layer_filter.inspect',
] as const);

/** The stored layer flag a real filter-menu action writes. */
export type LayerFilterMenuFlagKey = 'off' | 'frozen' | 'locked';

/** One real action: the stored flag key and the boolean value to write. */
export interface LayerFilterMenuAction {
  readonly flag: LayerFilterMenuFlagKey;
  readonly value: boolean;
}

/** The six real entries: Visibility's four states and Lock's two. */
export const LAYER_FILTER_MENU_ACTIONS: Readonly<Record<string, LayerFilterMenuAction>> = Object.freeze({
  [LAYER_FILTER_MENU_IDS.visibilityOff]: Object.freeze({ flag: 'off', value: true }),
  [LAYER_FILTER_MENU_IDS.visibilityOn]: Object.freeze({ flag: 'off', value: false }),
  [LAYER_FILTER_MENU_IDS.visibilityThaw]: Object.freeze({ flag: 'frozen', value: false }),
  [LAYER_FILTER_MENU_IDS.visibilityFreeze]: Object.freeze({ flag: 'frozen', value: true }),
  [LAYER_FILTER_MENU_IDS.lockLock]: Object.freeze({ flag: 'locked', value: true }),
  [LAYER_FILTER_MENU_IDS.lockUnlock]: Object.freeze({ flag: 'locked', value: false }),
});

/**
 * The stored flag an Isolate Group entry writes on every layer the selected
 * filter does **not** show: "All Viewports" freezes them, "Active Viewport
 * Only" turns them off (the official model-space action of each entry). Both
 * leave the current layer alone; the caller skips layers already in that state.
 */
export type LayerFilterIsolateFlag = 'frozen' | 'off';

/** The two real Isolate Group children and the flag each one writes. */
export const LAYER_FILTER_MENU_ISOLATE_ACTIONS: Readonly<Record<string, LayerFilterIsolateFlag>> = Object.freeze({
  [LAYER_FILTER_MENU_IDS.isolateAllViewports]: 'frozen',
  [LAYER_FILTER_MENU_IDS.isolateActiveViewportOnly]: 'off',
});

/** What the menu model reads from the pane's current state. */
export interface LayerFilterMenuContext {
  /** The store's single-flight flag: a write in flight disables the real writes. */
  readonly busy?: boolean;
  /** How many layers the selected filter currently shows (zero disables flag writes). */
  readonly layerCount?: number;
  /** The selected session user filter id (null/absent for predefined/state filters). */
  readonly userFilterId?: string | null;
  /**
   * Which kind of filter row is selected. Only `user` makes Rename / Delete /
   * Properties real; the other two name themselves in the disabled sentence.
   * Absent keeps the historical catch-all sentence (and `userFilterId` alone
   * still means a user filter).
   */
  readonly filterKind?: LayerFilterKind;
  /**
   * How many layers each Isolate Group entry would change right now (the
   * layers outside the selected filter, minus the current layer, that are not
   * already in the target state). Zero disables the entry: there is nothing to
   * isolate, so the press must not be offered.
   */
  readonly isolate?: { readonly freeze: number; readonly off: number };
}

/** The disabled sentence of a contextual entry, per selected filter kind. */
function contextualPendingKey(kind: LayerFilterKind | undefined): string {
  if (kind === 'predefined') return 'layers.filter_menu.pending.predefined';
  if (kind === 'state') return 'layers.filter_menu.pending.state_filter';
  return 'layers.filter_menu.pending.no_user_filter';
}

/** Build the shared `ContextMenuModel` for the filter list. */
export function filterListContextMenu(context: LayerFilterMenuContext = {}): ContextMenuModel {
  const { busy = false, layerCount = 0, userFilterId = null, isolate } = context;
  const writable = !busy && layerCount > 0;
  const userFilterActive = typeof userFilterId === 'string' && userFilterId.length > 0;
  const kind: LayerFilterKind | undefined = context.filterKind ?? (userFilterActive ? 'user' : undefined);
  const isolateCount = (flag: LayerFilterIsolateFlag): number => {
    const counts = isolate;
    if (!counts) return 0;
    return flag === 'frozen' ? counts.freeze : counts.off;
  };
  const item = (node: LayerFilterMenuNode): ContextMenuItem => {
    const real = LAYER_FILTER_MENU_ACTIONS[node.id] !== undefined;
    const isolateFlag = LAYER_FILTER_MENU_ISOLATE_ACTIONS[node.id];
    const opensDialog = node.openDialog !== undefined;
    const needsUserFilter =
      node.id === LAYER_FILTER_MENU_IDS.properties ||
      node.id === LAYER_FILTER_MENU_IDS.delete ||
      node.id === LAYER_FILTER_MENU_IDS.rename;
    const enabled = needsUserFilter
      ? kind === 'user'
      : (opensDialog || (real && writable) || (isolateFlag !== undefined && !busy && isolateCount(isolateFlag) > 0));
    const pendingKey = !enabled && needsUserFilter
      ? contextualPendingKey(kind)
      : (enabled ? undefined : node.pendingKey);
    return {
      id: node.id,
      key: node.labelKey,
      command: null,
      enabled,
      ...(pendingKey === undefined ? {} : { pendingKey }),
    };
  };
  const section = (id: string, nodes: readonly LayerFilterMenuNode[]): ContextMenuSection => ({
    id,
    items: flattenNodes(nodes).map(item),
  });
  const byId = new Map(LAYER_FILTER_MENU_TREE.map(node => [node.id, node]));
  const pick = (...ids: readonly string[]): LayerFilterMenuNode[] =>
    ids.map(id => byId.get(id)).filter((node): node is LayerFilterMenuNode => node !== undefined);
  return {
    sections: [
      section(LAYER_FILTER_MENU_SECTIONS[0], pick(
        LAYER_FILTER_MENU_IDS.visibility,
        LAYER_FILTER_MENU_IDS.lock,
        LAYER_FILTER_MENU_IDS.viewport,
        LAYER_FILTER_MENU_IDS.isolateGroup,
        LAYER_FILTER_MENU_IDS.resetXrefLayerProperties,
      )),
      section(LAYER_FILTER_MENU_SECTIONS[1], pick(
        LAYER_FILTER_MENU_IDS.newPropertiesFilter,
        LAYER_FILTER_MENU_IDS.newGroupFilter,
        LAYER_FILTER_MENU_IDS.convertToGroupFilter,
      )),
      section(LAYER_FILTER_MENU_SECTIONS[2], pick(
        LAYER_FILTER_MENU_IDS.rename,
        LAYER_FILTER_MENU_IDS.delete,
      )),
      section(LAYER_FILTER_MENU_SECTIONS[3], pick(
        LAYER_FILTER_MENU_IDS.properties,
        LAYER_FILTER_MENU_IDS.selectLayers,
      )),
    ],
  };
}

/** The callbacks the filter pane hands the dispatcher for one run. */
export interface LayerFilterMenuActions {
  /** Write one stored flag on every layer the selected filter currently shows. */
  readonly setFlag: (flag: LayerFilterMenuFlagKey, value: boolean) => void;
  /**
   * Isolate Group: write `true` on every layer the selected filter does **not**
   * show, leaving the current layer alone (the caller owns the row set).
   */
  readonly isolate?: (flag: LayerFilterIsolateFlag) => void;
  /**
   * Open the Layer Filter Properties dialog: `null` for `New Properties Filter`,
   * or the selected user filter id for `Properties`.
   */
  readonly openPropertiesDialog: (filterId: string | null) => void;
  /** Delete the selected session user filter (`Delete`). */
  readonly deleteUserFilter?: (filterId: string) => void;
  /** Begin renaming the selected session user filter (`Rename`). */
  readonly renameUserFilter?: (filterId: string) => void;
}

/**
 * Dispatch one menu item id. Returns `true` for the six real flag writes, the
 * two real Isolate Group entries, the new-filter dialog entry, and the
 * user-filter `Properties` / `Delete` / `Rename` entries (which require a
 * selected user filter); pending or unknown ids dispatch nothing and return
 * `false`. An Isolate entry whose callback was not supplied is a `false` rather
 * than a claimed success.
 */
export function runLayerFilterMenuAction(
  id: string,
  actions: LayerFilterMenuActions,
  context: LayerFilterMenuContext = {},
): boolean {
  const userFilterId = context.userFilterId ?? null;
  if (id === LAYER_FILTER_MENU_IDS.newPropertiesFilter) {
    actions.openPropertiesDialog(null);
    return true;
  }
  if (id === LAYER_FILTER_MENU_IDS.properties) {
    if (!userFilterId) return false;
    actions.openPropertiesDialog(userFilterId);
    return true;
  }
  if (id === LAYER_FILTER_MENU_IDS.delete) {
    if (!userFilterId) return false;
    actions.deleteUserFilter?.(userFilterId);
    return true;
  }
  if (id === LAYER_FILTER_MENU_IDS.rename) {
    if (!userFilterId) return false;
    actions.renameUserFilter?.(userFilterId);
    return true;
  }
  const isolateFlag = LAYER_FILTER_MENU_ISOLATE_ACTIONS[id];
  if (isolateFlag !== undefined) {
    if (!actions.isolate) return false;
    actions.isolate(isolateFlag);
    return true;
  }
  const action = LAYER_FILTER_MENU_ACTIONS[id];
  if (!action) return false;
  actions.setFlag(action.flag, action.value);
  return true;
}

/** One dialog field shown at its official 2024 position. */
export interface LayerFilterPropertiesField {
  readonly id: string;
  readonly labelKey: string;
}

/** The Layer Filter Properties dialog fields, in official 2024 top-to-bottom order. */
export const LAYER_FILTER_PROPERTIES_FIELDS: readonly LayerFilterPropertiesField[] = Object.freeze([
  Object.freeze({
    id: 'filter_name',
    labelKey: 'layers.filter_props.filter_name',
  }),
  Object.freeze({
    id: 'filter_definition',
    labelKey: 'layers.filter_props.filter_definition',
  }),
  Object.freeze({
    id: 'filter_preview',
    labelKey: 'layers.filter_props.filter_preview',
  }),
  Object.freeze({
    id: 'named_filters',
    labelKey: 'layers.filter_props.named_filters',
  }),
]);

/** One column of the Filter definition / Filter preview grids. */
export interface LayerFilterPropertiesColumn {
  readonly id: string;
  readonly labelKey: string;
}

/** Filter definition columns: Property / Operator / Value (+ per-row actions). */
export const LAYER_FILTER_PROPERTIES_DEFINITION_COLUMNS: readonly LayerFilterPropertiesColumn[] = Object.freeze([
  Object.freeze({ id: 'property', labelKey: 'layers.filter_props.column.property' }),
  Object.freeze({ id: 'operator', labelKey: 'layers.filter_props.column.operator' }),
  Object.freeze({ id: 'value', labelKey: 'layers.filter_props.column.value' }),
]);

/** Filter preview columns, following AutoCAD 2024's visible grid order. */
export const LAYER_FILTER_PROPERTIES_PREVIEW_COLUMNS: readonly LayerFilterPropertiesColumn[] = Object.freeze([
  Object.freeze({ id: 'status', labelKey: 'layers.filter_props.column.status' }),
  Object.freeze({ id: 'name', labelKey: 'layers.filter_props.column.name' }),
  Object.freeze({ id: 'on', labelKey: 'layers.filter_props.column.on' }),
  Object.freeze({ id: 'freeze', labelKey: 'layers.filter_props.column.freeze' }),
  Object.freeze({ id: 'lock', labelKey: 'layers.filter_props.column.lock' }),
  Object.freeze({ id: 'plot', labelKey: 'layers.filter_props.column.plot' }),
  Object.freeze({ id: 'color', labelKey: 'layers.filter_props.column.color' }),
]);

/** One option of the dialog's definition property/operator selects. */
export interface LayerFilterPropertiesOption {
  readonly id: string;
  readonly labelKey: string;
}

/** Property choices shown in the definition rows (official layer properties). */
export const LAYER_FILTER_PROPERTIES_PROPERTY_OPTIONS: readonly LayerFilterPropertiesOption[] = Object.freeze(
  LAYER_USER_FILTER_PROPERTIES.map(property => Object.freeze({
    id: property.id,
    labelKey: property.labelKey,
  })),
);

/** Operator choices shown in the definition rows. */
export const LAYER_FILTER_PROPERTIES_OPERATOR_OPTIONS: readonly LayerFilterPropertiesOption[] = Object.freeze(
  LAYER_FILTER_OPERATORS.map(operator => Object.freeze({
    id: operator.id,
    labelKey: operator.labelKey,
  })),
);

/** One reference Filter definition row (same row AND, rows OR). */
export interface LayerFilterPropertiesDefinitionRow {
  readonly id: string;
  readonly property: string;
  readonly operator: string;
  readonly value: string;
}

/** Reference definition rows from the official 2024 Annotation example (not rendered). */
export const LAYER_FILTER_PROPERTIES_DEFINITION_ROWS: readonly LayerFilterPropertiesDefinitionRow[] = Object.freeze([
  Object.freeze({ id: 'row-1', property: 'name', operator: 'equals', value: 'TB Text*' }),
  Object.freeze({ id: 'row-2', property: 'name', operator: 'equals', value: 'PS Anno*' }),
]);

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
