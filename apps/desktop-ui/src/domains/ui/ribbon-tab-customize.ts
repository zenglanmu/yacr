// CommandManager Customize dialog menu row.
//
// The mechanical CommandManager's tab shortcut menu offers one chrome-local
// row that opens the Customize CommandManager dialog. The row is an action,
// not a checkable state: it adds no CAD command, writes no document state and
// touches no storage or IPC. The dialog itself edits the shared session
// display store (`ribbon-display-store.ts`) through the same pure helpers the
// shortcut menu already uses.
//
// Kept framework-free like the other shortcut-menu row modules so the Node
// contract tests can import it directly.

/** Stable menu row id for the Customize CommandManager action. */
export const RIBBON_CUSTOMIZE_ITEM_ID = 'ribbon-customize-commandmanager';

/** Catalog key shared by the menu row and the dialog title. */
export const RIBBON_CUSTOMIZE_KEY = 'ribbon.customize_commandmanager';

/** One menu row of the customize section; structural match for ContextMenuItem. */
export interface RibbonTabCustomizeItem {
  readonly id: string;
  readonly key: string;
  readonly command: null;
  readonly enabled: true;
  readonly checked: false;
}

/**
 * The single Customize CommandManager row. It is always enabled, never a
 * command and never a checkable state; the caller opens the dialog.
 */
export function ribbonCustomizeItem(): RibbonTabCustomizeItem {
  return {
    id: RIBBON_CUSTOMIZE_ITEM_ID,
    key: RIBBON_CUSTOMIZE_KEY,
    command: null,
    enabled: true,
    checked: false,
  };
}
