// CommandManager reset row (right-click menu "Reset Tab Layout to Default").
//
// The mechanical CommandManager's tab context menu offers one recovery action:
// restore the session layout choices to their defaults. The state itself stays
// in `ribbon-display-store` (CommandManager enabled, hidden tabs, tab order,
// large-buttons-with-text); this module only owns the pure menu-row model so
// the band can decide whether the action is meaningful. It is not a document
// property, not a command and never stored or sent over IPC. No DOM, storage
// or React is referenced here.
import type { RibbonDisplaySnapshot } from './ribbon-display-store.ts';

/**
 * Stable menu row id for the "Reset Tab Layout to Default" action. It must not
 * use the `visibility:` prefix, or `ribbonTabIdFromVisibilityItemId` would read
 * it as a tab id.
 */
export const RIBBON_TAB_RESET_ITEM_ID = 'ribbon-tab-reset';

/** The catalog key naming the reset action. */
export const RIBBON_RESET_KEY = 'ribbon.reset_commandmanager';

/** One menu row of the reset section; structural match for `ContextMenuItem`. */
export interface RibbonTabResetItem {
  readonly id: string;
  readonly key: string;
  readonly command: null;
  readonly enabled: boolean;
  readonly checked: false;
}

/**
 * The single reset row. It is enabled only while at least one of the four
 * session layout choices differs from its default (a disabled CommandManager,
 * any hidden tab, a saved tab order or compact icon-only buttons) or, when the
 * caller passes `hasCustomTabs`, a custom tab exists. The row is an action,
 * never a checkable state, and carries no command. The caller resets the store
 * itself through `resetRibbonDisplayState()`.
 */
export function ribbonResetItem(
  snapshot: RibbonDisplaySnapshot,
  hasCustomTabs = false,
): RibbonTabResetItem {
  return {
    id: RIBBON_TAB_RESET_ITEM_ID,
    key: RIBBON_RESET_KEY,
    command: null,
    enabled: !snapshot.enabled
      || snapshot.hiddenIds.size > 0
      || snapshot.order.length > 0
      || !snapshot.largeButtonsWithText
      || hasCustomTabs,
    checked: false,
  };
}
