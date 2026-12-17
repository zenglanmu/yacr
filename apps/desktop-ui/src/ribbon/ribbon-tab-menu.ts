// The ribbon tab's right-click menu model (pure data).
//
// AutoCAD exposes ribbon display actions when the reader right-clicks a ribbon
// tab. Every row here dispatches a real owner: the collapse/expand row toggles
// the existing `shell.ribbonCollapsed` state (the same state the tab strip's
// chevron owns), and Close ribbon runs the existing `RIBBONCLOSE` selector
// through the shared command funnel. No row is a placeholder; Close stays
// visible but disabled when the host does not admit the command.
import type { ContextMenuModel, ContextMenuItem } from '../commands/context-menu.ts';

export const RIBBON_TAB_MENU_IDS = Object.freeze({
  toggleCollapsed: 'ribbon.toggle_collapsed',
  close: 'ribbon.close',
});

function item(id: string, key: string, command: string | null, enabled: boolean): ContextMenuItem {
  return { id, key, command, enabled };
}

/** The ribbon-tab context menu in either ribbon display state. */
export function ribbonTabMenu(collapsed: boolean, canClose: boolean): ContextMenuModel {
  return {
    sections: [
      {
        id: 'ribbon.display',
        items: [
          item(
            RIBBON_TAB_MENU_IDS.toggleCollapsed,
            collapsed ? 'ribbon.expand' : 'ribbon.collapse',
            null,
            true,
          ),
        ],
      },
      {
        id: 'ribbon.close',
        items: [
          item(RIBBON_TAB_MENU_IDS.close, 'ribbon.close', 'RIBBONCLOSE', canClose),
        ],
      },
    ],
  };
}
