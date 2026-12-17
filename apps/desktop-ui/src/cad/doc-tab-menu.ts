// The drawing tab's right-click context menu model (pure data).
//
// Uses the shared `ContextMenu` shape so the drawing tab gets the same dismiss
// and keyboard behaviour as the layer-row, layout-tab and CAD shortcut menus.
// Every item is a stable id plus a catalog key and a real host command; an item
// whose command is not currently admitted stays visible but disabled. The
// labels reuse existing catalog keys (`qat.new`, `file.open`, `qat.save`,
// `doctabs.close`), so there is no second copy source.
import type { ContextMenuModel, ContextMenuItem } from '../commands/context-menu.ts';

export const DOC_TAB_MENU_IDS = Object.freeze({
  new: 'doc.new',
  open: 'doc.open',
  save: 'doc.save',
  plot: 'doc.plot',
  export: 'doc.export',
  close: 'doc.close',
});

function item(id: string, key: string, command: string, enabled: boolean): ContextMenuItem {
  return { id, key, command, enabled };
}

/** Main drawing-tab context menu (New / Open / Save / Plot / Export / Close). */
export function docTabMenu(can: (command: string) => boolean): ContextMenuModel {
  return {
    sections: [
      {
        id: 'doc.file',
        items: [
          item(DOC_TAB_MENU_IDS.new, 'qat.new', 'NEW', can('NEW')),
          item(DOC_TAB_MENU_IDS.open, 'file.open', 'OPEN', can('OPEN')),
          item(DOC_TAB_MENU_IDS.save, 'qat.save', 'SAVE', can('SAVE')),
        ],
      },
      {
        id: 'doc.output',
        items: [
          item(DOC_TAB_MENU_IDS.plot, 'file.plot', 'PLOT', can('PLOT')),
          item(DOC_TAB_MENU_IDS.export, 'file.export', 'EXPORT', can('EXPORT')),
        ],
      },
      {
        id: 'doc.close',
        items: [
          item(DOC_TAB_MENU_IDS.close, 'doctabs.close', 'CLOSE', can('CLOSE')),
        ],
      },
    ],
  };
}
