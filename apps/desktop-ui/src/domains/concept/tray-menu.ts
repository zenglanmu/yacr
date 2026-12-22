// The concept Default Tray submenu's row helpers.
//
// The official Window > Default Tray submenu lists Show/Hide Tray and every
// tray panel as a checkable row. The rows are built from `CONCEPT_TRAY` and run
// the same chrome-local stores the tray header and Manage Trays write:
//
//   * `conceptTrayMenuItemId` — the stable menu row id for a panel;
//   * `conceptTrayPanelAction` — the shell action token `PANEL_ACTIONS` maps
//     back to `toggleConceptTrayPanel(panelId)`;
//   * `conceptTrayMenuChecked` — the live checked state the shared menu
//     renderer asks for on every render. A floating panel still counts as
//     visible, exactly like the tray's own panel menu and Manage Trays, and
//     Show/Hide Tray is checked while the tray itself is shown.
//   * `conceptTrayMenuLabel` — the live action label for that same row: it
//     reads "Hide Default Tray" while the tray is shown and "Show Default Tray"
//     while it is hidden, from the same store the checkmark reads.
//
// Pure module state (no React, no DOM) so the Node contract tests can drive
// the real stores without a renderer.
import type { RibbonItem } from '../../ribbon/ribbon-model.ts';
import type { Translator } from '../../i18n.ts';
import { CONCEPT_TRAY_PANEL_ACTION_PREFIX, SHELL_ACTIONS } from '../../ribbon/actions.ts';
import { trayHidden } from '../store.ts';
import { CONCEPT_TRAY } from './tray.ts';
import { isConceptTrayPanelVisible } from './tray-layout.ts';

/** The stable menu item id for one Default Tray panel row. */
export function conceptTrayMenuItemId(panelId: string): string {
  return `TRAY_${panelId.replace(/^concept\./, '').toUpperCase()}`;
}

/** The shell action token that toggles one panel's visibility. */
export function conceptTrayPanelAction(panelId: string): string {
  return `${CONCEPT_TRAY_PANEL_ACTION_PREFIX}${panelId}`;
}

/**
 * The checked state of one menu row, or `undefined` when the row is not a
 * checkable Default Tray row. Other domains never pass this resolver to the
 * shared renderer, so their rows keep the plain `menuitem` role.
 */
export function conceptTrayMenuChecked(item: RibbonItem): boolean | undefined {
  const action = item.action;
  if (typeof action !== 'string') return undefined;
  if (action === SHELL_ACTIONS.domainTray) return !trayHidden();
  if (!action.startsWith(CONCEPT_TRAY_PANEL_ACTION_PREFIX)) return undefined;
  const panelId = action.slice(CONCEPT_TRAY_PANEL_ACTION_PREFIX.length);
  if (!CONCEPT_TRAY.some(panel => panel.id === panelId)) return undefined;
  return isConceptTrayPanelVisible(panelId);
}

/**
 * The action label of the Default Tray toggle row, localized through `t`.
 *
 * Returns `undefined` for every other row so the shared renderer keeps the
 * catalog label. The tray's visibility is read live on each call, so an open
 * submenu and the next reopened one always describe what the click will do.
 */
export function conceptTrayMenuLabel(t: Translator): (item: RibbonItem) => string | undefined {
  return item => {
    if (item.action !== SHELL_ACTIONS.domainTray) return undefined;
    return t(trayHidden() ? 'concept.tray.show_default' : 'concept.tray.hide_default');
  };
}
