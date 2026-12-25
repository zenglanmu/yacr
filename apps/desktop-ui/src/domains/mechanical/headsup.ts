// The mechanical heads-up view toolbar's data.
//
// Pure data so the contract test can walk the same list without a DOM. The
// component only binds these rows to the shell (`canCommand`, `runCommand`,
// `runStandardView`, `runAction`); there is no second dispatch table.
import type { IconName } from '../../icons.tsx';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';

/** The visible clusters of the floating view toolbar, left to right. */
export type HeadsUpGroup =
  | 'zoom'
  | 'section'
  | 'orientation'
  | 'hideShow'
  | 'appearance'
  | 'scene'
  | 'viewSettings'
  | 'navigation';

export interface ViewButton {
  readonly id: string;
  readonly labelKey: string;
  readonly icon: IconName;
  readonly group: HeadsUpGroup;
  readonly command?: string;
  readonly standardView?: 'isometric';
  /** A chrome-local shell action (`runAction`), never a CAD command. */
  readonly action?: string;
  /** A button that opens one of the heads-up dropdown menus instead of running. */
  readonly menu?: 'hideShow' | 'viewSettings';
}

/** The orientation button's stable id; its click opens the standard-view menu. */
export const MECHANICAL_HEADSUP_ORIENTATION_ID = 'mechanical.headsup.isometric';

/** The hide/show button's stable id; its click opens the hide/show menu. */
export const MECHANICAL_HEADSUP_HIDE_SHOW_ID = 'mechanical.headsup.hide_show';

/** The view-settings button's stable id; its click opens the view-settings menu. */
export const MECHANICAL_HEADSUP_VIEW_SETTINGS_ID = 'mechanical.headsup.view_settings';

/** The cluster order on the floating toolbar. */
export const MECHANICAL_HEADSUP_GROUPS: readonly HeadsUpGroup[] = Object.freeze([
  'zoom', 'section', 'orientation', 'hideShow', 'appearance', 'scene', 'viewSettings', 'navigation',
]);

/**
 * The toolbar rows, in the reference's visible left-to-right order.
 *
 * `fit`/`previous` are the zoom cluster, `section` is the section-view cluster,
 * `isometric`/`style` are view orientation and display style, `hide_show` is
 * the single eye dropdown whose shared `ContextMenu` exposes the real session
 * visibility commands `HIDEOBJECTS`/`SHOWOBJECTS`/`ISOLATEOBJECTS`/
 * `UNISOLATEOBJECTS`, `appearance` is the real
 * `MATERIALS` entry, `scene` is the chrome-local shell action that opens the
 * left DisplayManager on its Scenes page (no CAD command), `view_settings` is
 * the gear dropdown whose shared `ContextMenu` exposes the existing grid, UCS
 * icon, Shadows and Fog commands, and the navigation rows are this build's
 * supplement and stay at the end.
 */
export const MECHANICAL_HEADSUP_ITEMS: readonly ViewButton[] = Object.freeze([
  { id: 'mechanical.headsup.fit', labelKey: 'toolbar.zoom_extents', icon: 'fit', group: 'zoom', command: 'FIT' },
  { id: 'mechanical.headsup.previous', labelKey: 'toolbar.zoom_previous', icon: 'zoomPrevious', group: 'zoom', command: 'VIEWBACK' },
  { id: 'mechanical.headsup.section', labelKey: 'concept.tool.section_plane', icon: 'viewTop', group: 'section', command: 'SECTIONPLANE' },
  { id: MECHANICAL_HEADSUP_ORIENTATION_ID, labelKey: 'view.standard_label', icon: 'viewIsometric', group: 'orientation', standardView: 'isometric' },
  { id: 'mechanical.headsup.style', labelKey: 'draw.kind.vscurrent', icon: 'view', group: 'orientation', command: 'VSCURRENT' },
  { id: MECHANICAL_HEADSUP_HIDE_SHOW_ID, labelKey: 'toolbar.hide_show', icon: 'eye', group: 'hideShow', menu: 'hideShow' },
  { id: 'mechanical.headsup.appearance', labelKey: 'mechanical.item.appearance', icon: 'palette', group: 'appearance', command: 'MATERIALS' },
  { id: 'mechanical.headsup.scene', labelKey: 'concept.panel.scenes', icon: 'image', group: 'scene', action: SHELL_ACTIONS.sceneManager },
  { id: MECHANICAL_HEADSUP_VIEW_SETTINGS_ID, labelKey: 'mechanical.headsup.view_settings', icon: 'settings', group: 'viewSettings', menu: 'viewSettings' },
  { id: 'mechanical.headsup.orbit', labelKey: 'view.orbit_label', icon: 'orbit', group: 'navigation', command: 'ORBIT' },
  { id: 'mechanical.headsup.pan', labelKey: 'toolbar.pan', icon: 'pan', group: 'navigation', command: 'PAN' },
  { id: 'mechanical.headsup.zoomin', labelKey: 'toolbar.zoom_in', icon: 'zoomIn', group: 'navigation', command: 'ZOOMIN' },
  { id: 'mechanical.headsup.zoomout', labelKey: 'toolbar.zoom_out', icon: 'zoomOut', group: 'navigation', command: 'ZOOMOUT' },
]);

/** One rendered row: a button (keyed by its id) or an explicit separator. */
export type HeadsUpEntry =
  | { readonly kind: 'separator'; readonly key: string }
  | { readonly kind: 'button'; readonly key: string; readonly item: ViewButton };

/**
 * Resolve a persisted order of real item ids to the actual toolbar rows.
 *
 * Unknown or duplicate ids are ignored and any real row missing from the
 * requested order is appended in its registered order, so the rendered toolbar
 * always contains every real row exactly once. The input order is not mutated.
 */
export function headsupOrderedItems(
  order: readonly string[],
  items: readonly ViewButton[] = MECHANICAL_HEADSUP_ITEMS,
): readonly ViewButton[] {
  const byId = new Map(items.map(item => [item.id, item] as const));
  const seen = new Set<string>();
  const ordered: ViewButton[] = [];
  for (const id of order) {
    const item = byId.get(id);
    if (item === undefined || seen.has(id)) continue;
    seen.add(id);
    ordered.push(item);
  }
  for (const item of items) {
    if (seen.has(item.id)) continue;
    seen.add(item.id);
    ordered.push(item);
  }
  return ordered;
}

/** The rendered row order, with one separator wherever the group changes. */
export function headsupEntries(items: readonly ViewButton[] = MECHANICAL_HEADSUP_ITEMS): readonly HeadsUpEntry[] {
  const entries: HeadsUpEntry[] = [];
  for (let index = 0; index < items.length; index += 1) {
    const item = items[index];
    if (index > 0 && items[index - 1].group !== item.group) {
      entries.push({ kind: 'separator', key: `separator:${index}` });
    }
    entries.push({ kind: 'button', key: item.id, item });
  }
  return entries;
}

/**
 * The heads-up groups the reference Simplified Interface omits for parts and
 * assemblies: appearances, scenes and view settings. The registered row model
 * keeps all 13 rows; only the rendered subset changes while the mode is on.
 */
export const MECHANICAL_HEADSUP_SIMPLIFIED_EXCLUDED_GROUPS: readonly HeadsUpGroup[] = Object.freeze([
  'appearance',
  'scene',
  'viewSettings',
]);

/** True when a real heads-up row belongs to a Simplified Interface omitted group. */
export function headsupSimplifiedExcluded(item: ViewButton): boolean {
  return MECHANICAL_HEADSUP_SIMPLIFIED_EXCLUDED_GROUPS.includes(item.group);
}

/**
 * The rows rendered in Simplified Interface mode, in the given order.
 *
 * This is a filter over real rows only: unknown ids, order, hidden state and
 * the overall toolbar switch stay owned by their existing stores. The input
 * array is not mutated.
 */
export function headsupSimplifiedItems(items: readonly ViewButton[]): readonly ViewButton[] {
  return items.filter(item => !headsupSimplifiedExcluded(item));
}
