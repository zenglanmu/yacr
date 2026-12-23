// The concept tray panel-list menu row helpers.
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
// Named custom trays use the same menu surface from their title bar and panel
// headers: `conceptCustomTrayMenuRows` lists every panel with the named-tray
// membership as the checked state, and `toggleConceptCustomTrayPanel` moves a
// panel in (unique owner) or returns it to the Default Tray visible.
//
// Pure module state (no React, no DOM) so the Node contract tests can drive
// the real stores without a renderer.
import type { RibbonItem } from '../../ribbon/ribbon-model.ts';
import type { Translator } from '../../i18n.ts';
import { CONCEPT_TRAY_PANEL_ACTION_PREFIX, SHELL_ACTIONS } from '../../ribbon/actions.ts';
import type { TrayPanel } from '../ui/slots.ts';
import { trayHidden } from '../store.ts';
import { CONCEPT_TRAY } from './tray.ts';
import {
  conceptTrayLayoutSnapshot,
  conceptTrayMenuRows,
  isConceptTrayPanelVisible,
  setConceptTrayPanel,
} from './tray-layout.ts';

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

/** One row of a named tray's panel-list menu. */
export interface ConceptCustomTrayMenuRow {
  readonly id: string;
  readonly titleKey: string;
  /** A plugin's literal title, when the panel carries one. */
  readonly title?: string;
  /** Checked when this panel is a visible member of the named tray. */
  readonly checked: boolean;
}

/**
 * The panel-list rows for a named tray's header (and its panel headers).
 *
 * Every known panel appears in the session order, checked when it belongs to
 * that named tray and is visible. A floating panel is never a named-tray
 * member, and a hidden panel is unchecked so the menu can restore it. Unknown
 * tray ids yield no rows.
 */
export function conceptCustomTrayMenuRows(
  trayId: string,
  panels: readonly Pick<TrayPanel, 'id' | 'titleKey' | 'title'>[] = CONCEPT_TRAY,
): ConceptCustomTrayMenuRow[] {
  const layout = conceptTrayLayoutSnapshot();
  const tray = typeof trayId === 'string'
    ? layout.trays.find(entry => entry.id === trayId)
    : undefined;
  if (tray === undefined) return [];
  const hidden = new Set(layout.hidden);
  return conceptTrayMenuRows(panels, layout.hidden).map(row => {
    const checked = !hidden.has(row.id) && tray.panelIds.includes(row.id);
    return row.title === undefined
      ? { id: row.id, titleKey: row.titleKey, checked }
      : { id: row.id, titleKey: row.titleKey, title: row.title, checked };
  });
}

/**
 * Toggle one panel's membership in a named tray from its menu row.
 *
 * An unchecked row moves the panel into the tray (from the Default Tray, a
 * hidden state, a floating window or another named tray, keeping one owner);
 * a checked row removes it and returns it to the Default Tray visible. Unknown
 * trays or panels are refused without publishing.
 */
export function toggleConceptCustomTrayPanel(trayId: string, panelId: string): boolean {
  const row = conceptCustomTrayMenuRows(trayId).find(entry => entry.id === panelId);
  if (row === undefined) return false;
  return setConceptTrayPanel(trayId, panelId, !row.checked);
}
