// The layout tab's right-click context menu model (pure data).
//
// Uses the shared `ContextMenu` shape so the layout strip gets the same
// dismiss/keyboard behaviour as the layer-row and CAD shortcut menus. Every
// item is a stable id plus a catalog key; `LayoutTabs` maps them onto the
// existing `SPACE`/`MODEL`/`LAYOUT RENAME`/`LAYOUT DELETE` selectors and the
// inline new-layout form. `Delete…` is a two-step menu so a destructive press
// is never one click away.
import type { ContextMenuModel, ContextMenuItem } from '../commands/context-menu.ts';
import type { LayoutTabView } from './layout-tabs.ts';

export const LAYOUT_MENU_IDS = Object.freeze({
  activate: 'layout.activate',
  rename: 'layout.rename',
  copy: 'layout.copy',
  delete: 'layout.delete',
  pageSetupManager: 'layout.page_setup_manager',
  create: 'layout.create',
  plot: 'layout.plot',
  export: 'layout.export',
  deleteYes: 'layout.delete_yes',
  deleteNo: 'layout.delete_no',
});

function item(id: string, key: string, enabled: boolean, command: string | null = null): ContextMenuItem {
  return { id, key, command, enabled };
}

export interface LayoutOutputAdmission {
  readonly plot: boolean;
  readonly export: boolean;
}

/** Main layout-tab context menu (Activate / Rename / Delete / Page Setup Manager / New / Plot / Export). */
export function layoutTabMenu(
  tab: LayoutTabView,
  canCreate: boolean,
  output: LayoutOutputAdmission = { plot: true, export: true },
): ContextMenuModel {
  const paper = tab.id !== null && tab.supported;
  return {
    sections: [
      {
        id: 'layout.manage',
        items: [
          item(LAYOUT_MENU_IDS.activate, 'layout.menu.activate', tab.supported && tab.command !== null),
          item(LAYOUT_MENU_IDS.rename, 'layout.menu.rename', paper),
          item(LAYOUT_MENU_IDS.copy, 'layout.menu.copy', paper),
          item(LAYOUT_MENU_IDS.delete, 'layout.menu.delete', paper),
          // The official 2024 layout context menu places Page Setup Manager...
          // above Plot...; it is real in every tab state (the Manager itself
          // reports the no-document state).
          item(LAYOUT_MENU_IDS.pageSetupManager, 'layout.menu.page_setup_manager', true),
        ],
      },
      {
        id: 'layout.output',
        items: [
          item(LAYOUT_MENU_IDS.plot, 'file.plot', output.plot, 'PLOT'),
          item(LAYOUT_MENU_IDS.export, 'file.export', output.export, 'EXPORT'),
        ],
      },
      {
        id: 'layout.manage.new',
        items: [
          item(LAYOUT_MENU_IDS.create, 'layout.menu.new', canCreate),
        ],
      },
    ],
  };
}

/** Second-step delete confirmation menu (Delete layout / Cancel). */
export function layoutDeleteConfirmMenu(): ContextMenuModel {
  return {
    sections: [
      {
        id: 'layout.delete_confirm',
        items: [
          item(LAYOUT_MENU_IDS.deleteYes, 'layout.delete_yes', true),
          item(LAYOUT_MENU_IDS.deleteNo, 'dialog.options.cancel', true),
        ],
      },
    ],
  };
}
