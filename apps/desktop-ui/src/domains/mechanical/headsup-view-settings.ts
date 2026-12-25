// The mechanical heads-up view-settings menu's pure data.
//
// The toolbar's view-settings button opens one shared `ContextMenu` with the
// two existing command-line capabilities this build really has: the grid toggle
// (`GRID`) and the UCS icon toggle (`UCSICON TOGGLE`). The rows are plain model
// data: no DOM, no IPC, no storage and no dispatch. The caller supplies
// per-command admission from the shell (`shell.canCommand`), so a command the
// host cannot service right now stays visible and disabled. A disabled row is
// never run by the shared menu; a chosen row is routed by the toolbar through
// the shell, never a second command path.
import type { ContextMenuItem, ContextMenuModel } from '../../commands/context-menu.ts';
import type { IconName } from '../../icons.tsx';

/** Section id of the view-settings menu (one section, stable). */
export const HEADSUP_VIEW_SETTINGS_SECTION_ID = 'headsup.view_settings';

/** The stable menu item ids of the two view-settings rows. */
export const HEADSUP_GRID_ID = 'headsup.grid';
export const HEADSUP_UCSICON_ID = 'headsup.ucsicon';

/** The two existing command-line commands, in menu order. */
export const HEADSUP_VIEW_SETTINGS_COMMANDS = Object.freeze(['GRID', 'UCSICON TOGGLE'] as const);

export type HeadSupViewSettingsCommand = (typeof HEADSUP_VIEW_SETTINGS_COMMANDS)[number];

/**
 * Whether one view-settings command may be requested right now.
 *
 * The caller computes it from the shell (`shell.canCommand(command)`); the
 * model never reads the host itself, so it can be exercised with plain Node.
 */
export type HeadSupViewSettingsAvailability = (command: HeadSupViewSettingsCommand) => boolean;

const ROWS: readonly {
  readonly id: string;
  readonly key: string;
  readonly command: HeadSupViewSettingsCommand;
  readonly icon: IconName;
}[] = Object.freeze([
  { id: HEADSUP_GRID_ID, key: 'overlay.grid', command: 'GRID', icon: 'grid' },
  { id: HEADSUP_UCSICON_ID, key: 'draw.kind.ucsicon', command: 'UCSICON TOGGLE', icon: 'axes' },
]);

/** The view-settings command named by a menu item id, or `null` for any other id. */
export function headsupViewSettingsCommandForMenuId(id: string): HeadSupViewSettingsCommand | null {
  const row = ROWS.find(entry => entry.id === id);
  return row ? row.command : null;
}

/**
 * The two-row view-settings menu model, in fixed order.
 *
 * Disabled rows are retained so the menu never reads as "this build has no
 * grid" or "this build has no UCS icon"; the shared `ContextMenu` renders them
 * disabled and skips them during keyboard traversal. Admission is asked for
 * both commands, so the toolbar can also decide whether the gear button itself
 * is enabled from the same facts.
 */
export function headsupViewSettingsMenu(
  availability: HeadSupViewSettingsAvailability,
): ContextMenuModel {
  const items: ContextMenuItem[] = ROWS.map(row => ({
    id: row.id,
    key: row.key,
    command: row.command,
    enabled: availability(row.command) === true,
    icon: row.icon,
  }));
  return { sections: [{ id: HEADSUP_VIEW_SETTINGS_SECTION_ID, items }] };
}

/** Whether the gear button may open at all: at least one row is admitted. */
export function headsupViewSettingsEnabled(
  availability: HeadSupViewSettingsAvailability,
): boolean {
  return ROWS.some(row => availability(row.command) === true);
}
