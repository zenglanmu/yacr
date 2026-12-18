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
// Everything else — xref resets, viewport VP Freeze, isolating, user property
// filters and group filters — has no persisted filter model in this build and
// stays disabled with a pending sentence; nothing pretends to succeed.
import type { ContextMenuModel, ContextMenuItem, ContextMenuSection } from '../commands/context-menu.ts';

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
        pendingKey: 'layers.filter_menu.pending.isolate',
      }),
      Object.freeze({
        id: LAYER_FILTER_MENU_IDS.isolateActiveViewportOnly,
        labelKey: 'layers.filter_menu.isolate_active_viewport_only',
        pendingKey: 'layers.filter_menu.pending.isolate',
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
    pendingKey: 'layers.filter_menu.pending.user_filters',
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
    pendingKey: 'layers.filter_menu.pending.user_filters',
  }),
  Object.freeze({
    id: LAYER_FILTER_MENU_IDS.delete,
    labelKey: 'layers.filter_menu.delete',
    pendingKey: 'layers.filter_menu.pending.user_filters',
  }),
  Object.freeze({
    id: LAYER_FILTER_MENU_IDS.properties,
    labelKey: 'layers.filter_menu.properties',
    pendingKey: 'layers.filter_menu.pending.user_filters',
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

/** What the menu model reads from the pane's current state. */
export interface LayerFilterMenuContext {
  /** The store's single-flight flag: a write in flight disables the real flag writes. */
  readonly busy?: boolean;
  /** How many layers the selected filter currently shows (zero disables flag writes). */
  readonly layerCount?: number;
}

/** Build the shared `ContextMenuModel` for the filter list. */
export function filterListContextMenu(context: LayerFilterMenuContext = {}): ContextMenuModel {
  const { busy = false, layerCount = 0 } = context;
  const writable = !busy && layerCount > 0;
  const item = (node: LayerFilterMenuNode): ContextMenuItem => {
    const real = LAYER_FILTER_MENU_ACTIONS[node.id] !== undefined;
    const enabled = real && writable;
    return {
      id: node.id,
      key: node.labelKey,
      command: null,
      enabled,
      ...(node.pendingKey === undefined ? {} : { pendingKey: node.pendingKey }),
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
}

/**
 * Dispatch one menu item id. Returns `true` only for the six real flag writes;
 * pending or unknown ids dispatch nothing and return `false`.
 */
export function runLayerFilterMenuAction(
  id: string,
  actions: LayerFilterMenuActions,
): boolean {
  const action = LAYER_FILTER_MENU_ACTIONS[id];
  if (!action) return false;
  actions.setFlag(action.flag, action.value);
  return true;
}
