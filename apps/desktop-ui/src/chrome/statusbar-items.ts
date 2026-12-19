// Status-bar item visibility: a chrome-only session store.
//
// AutoCAD's status bar customization menu (right-click the status bar) lets the
// reader choose which drafting aids and readouts stay visible. This store holds
// only *visibility*, never the underlying CAD setting: hiding a chip does not
// toggle ORTHO/GRID/etc., and every hidden control remains reachable through
// its command or function key. The store lives for the session, like workspace
// presets, and is exposed as a tiny external store so StatusBar reads one source.
import type { ContextMenuModel, ContextMenuItem } from '../commands/context-menu.ts';
import type { CadStatus } from '../cad/cad-status.ts';
import { activeSpaceOf, layoutTabsOf } from '../cad/cad-status.ts';
import type { Translator } from '../i18n.ts';

export type StatusBarItemId =
  | 'coordinates'
  | 'viewMode'
  | 'grid'
  | 'ortho'
  | 'polar'
  | 'snap'
  | 'osnap'
  | 'hoverPreview'
  | 'commandLine'
  | 'dynamicPrompt'
  | 'cleanScreen'
  | 'properties'
  | 'fileInfo'
  | 'diagnostics';

/** Fixed display order of the toggleable status-bar items. */
export const STATUS_BAR_ITEM_IDS: readonly StatusBarItemId[] = Object.freeze([
  'coordinates', 'viewMode',
  'grid', 'ortho', 'polar', 'snap', 'osnap', 'hoverPreview',
  'commandLine', 'dynamicPrompt', 'cleanScreen', 'properties', 'fileInfo', 'diagnostics',
]);

export type StatusBarItemVisibility = Readonly<Record<StatusBarItemId, boolean>>;

export const DEFAULT_STATUS_BAR_ITEMS: StatusBarItemVisibility = Object.freeze({
  coordinates: true,
  viewMode: true,
  grid: true,
  ortho: true,
  polar: true,
  snap: true,
  osnap: true,
  hoverPreview: true,
  commandLine: true,
  dynamicPrompt: true,
  cleanScreen: true,
  properties: true,
  fileInfo: true,
  diagnostics: true,
});

/** Stable menu item ids, one per toggleable item plus the show-all action. */
export const STATUS_BAR_ACTION_IDS = Object.freeze({
  draftingSettings: 'statusbar.drafting_settings',
  options: 'statusbar.options',
});

export type StatusBarActionId = 'draftingSettings' | 'options';

export const STATUS_BAR_MENU_IDS: Readonly<Record<StatusBarItemId, string>> & { readonly reset: string } = Object.freeze({
  coordinates: 'statusbar.coordinates',
  viewMode: 'statusbar.view_mode',
  grid: 'statusbar.grid',
  ortho: 'statusbar.ortho',
  polar: 'statusbar.polar',
  snap: 'statusbar.snap',
  osnap: 'statusbar.osnap',
  hoverPreview: 'statusbar.hover_preview',
  commandLine: 'statusbar.command_line',
  dynamicPrompt: 'statusbar.dynamic_prompt',
  cleanScreen: 'statusbar.clean_screen',
  properties: 'statusbar.properties',
  fileInfo: 'statusbar.file_info',
  diagnostics: 'statusbar.diagnostics',
  reset: 'statusbar.show_all',
});

/** Catalog keys for each checkable row (existing status-bar labels reused). */
export const STATUS_BAR_ITEM_KEYS: Readonly<Record<StatusBarItemId, string>> = Object.freeze({
  coordinates: 'status.coordinates',
  viewMode: 'status.view.aria',
  grid: 'status.toggle.grid',
  ortho: 'status.toggle.ortho',
  polar: 'status.toggle.polar',
  snap: 'status.toggle.snap',
  osnap: 'status.toggle.osnap',
  hoverPreview: 'status.toggle.hover_preview',
  commandLine: 'status.command_line',
  dynamicPrompt: 'status.toggle.dynamic_prompt',
  cleanScreen: 'status.clean_screen',
  properties: 'properties.panel',
  fileInfo: 'fileinfo.title',
  diagnostics: 'diagnostics.title',
});

let snapshot: StatusBarItemVisibility = DEFAULT_STATUS_BAR_ITEMS;
const LISTENERS = new Set<() => void>();

function publish(next: StatusBarItemVisibility): void {
  snapshot = Object.freeze({ ...next });
  for (const listener of [...LISTENERS]) listener();
}

export function statusBarItemsSnapshot(): StatusBarItemVisibility {
  return snapshot;
}

export function subscribeStatusBarItems(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/** The item id a menu item id names, or `null` for the reset row/unknown ids. */
export function statusBarItemFromMenuId(menuId: string): StatusBarItemId | null {
  return STATUS_BAR_ITEM_IDS.find(id => STATUS_BAR_MENU_IDS[id] === menuId) ?? null;
}

/** Set one item's visibility; an unknown id is ignored. */
export function setStatusBarItemVisible(id: StatusBarItemId, visible: boolean): void {
  if (!STATUS_BAR_ITEM_IDS.includes(id)) return;
  if (snapshot[id] === visible) return;
  publish({ ...snapshot, [id]: visible });
}

/** Flip one item's visibility. */
export function toggleStatusBarItem(id: StatusBarItemId): void {
  setStatusBarItemVisible(id, !snapshot[id]);
}

/** Restore every status-bar item to visible. */
export function resetStatusBarItems(): void {
  if (STATUS_BAR_ITEM_IDS.every(id => snapshot[id])) return;
  publish(DEFAULT_STATUS_BAR_ITEMS);
}

/**
 * Apply a complete visibility snapshot (a workspace apply). The whole record is
 * set in one publish, so the bar never repaints a half-applied preset.
 */
export function applyStatusBarItems(next: StatusBarItemVisibility): void {
  if (STATUS_BAR_ITEM_IDS.every(id => snapshot[id] === next[id])) return;
  publish({ ...next });
}

/** Contract tests call this between cases. */
export function resetStatusBarItemsForTests(): void {
  snapshot = DEFAULT_STATUS_BAR_ITEMS;
}

/**
 * The pure status-bar customization menu model.
 *
 * Checkable rows keep their fixed order and stay visible when disabled; the
 * trailing `Show all` row is disabled when nothing is hidden. `available`
 * mirrors which chips the current host actually projects, so an unsupported
 * control is disabled rather than pretending to show something.
 */
export function statusBarCustomizeMenu(
  visible: StatusBarItemVisibility,
  available: Partial<Record<StatusBarItemId, boolean>> = {},
  actions: Partial<Record<StatusBarActionId, boolean>> = {},
): ContextMenuModel {
  const toggleItem = (id: StatusBarItemId): ContextMenuItem => ({
    id: STATUS_BAR_MENU_IDS[id],
    key: STATUS_BAR_ITEM_KEYS[id],
    command: null,
    enabled: available[id] !== false,
    checked: visible[id],
  });
  const anyHidden = STATUS_BAR_ITEM_IDS.some(id => !visible[id]);
  return {
    sections: [
      {
        id: 'statusbar.display',
        items: [toggleItem('coordinates'), toggleItem('viewMode')],
      },
      {
        id: 'statusbar.drafting',
        items: ['grid', 'ortho', 'polar', 'snap', 'osnap', 'hoverPreview'].map(id => toggleItem(id as StatusBarItemId)),
      },
      {
        id: 'statusbar.utilities',
        items: ['commandLine', 'dynamicPrompt', 'cleanScreen', 'properties', 'fileInfo', 'diagnostics']
          .map(id => toggleItem(id as StatusBarItemId)),
      },
      {
        id: 'statusbar.actions',
        items: [
          {
            id: STATUS_BAR_ACTION_IDS.draftingSettings,
            key: 'status.customize.drafting_settings',
            command: 'DSETTINGS',
            enabled: actions.draftingSettings !== false,
          },
          {
            id: STATUS_BAR_ACTION_IDS.options,
            key: 'status.customize.options',
            command: 'OPTIONS',
            enabled: actions.options !== false,
          },
        ],
      },
      {
        id: 'statusbar.reset',
        items: [{
          id: STATUS_BAR_MENU_IDS.reset,
          key: 'status.customize.show_all',
          command: null,
          enabled: anyHidden,
        }],
      },
    ],
  };
}

/**
 * The read-only drawing-space chip's label: `Model` in model space, or the
 * active paper layout's own name from `cad_status.layouts`.
 *
 * The chip is a projection, never a switch. A paper space whose layout row the
 * host has not described yields `null` (the bar omits the chip) instead of
 * inventing a layout name; a layout with a blank name keeps the catalog's
 * explicit "unnamed layout" copy.
 */
export function statusBarSpaceLabel(
  status: Partial<CadStatus> | null | undefined,
  t: Translator,
): string | null {
  const space = activeSpaceOf(status);
  if (space.kind === 'model') return t('layout.tab.model');
  const layout = layoutTabsOf(status).find(entry => entry.id === space.id);
  if (!layout) return null;
  const name = layout.name.trim();
  return name.length > 0 ? name : t('layout.tab.unnamed');
}
