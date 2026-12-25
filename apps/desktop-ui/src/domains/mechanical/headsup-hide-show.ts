// The mechanical heads-up hide/show menu's pure data.
//
// The toolbar's single eye button opens one shared `ContextMenu` with the four
// real session-visibility commands. The rows are plain model data: no DOM, no
// IPC, no storage and no dispatch. The caller supplies per-command admission
// from the shell (`shell.canCommand`), so a command the host cannot service
// right now stays visible and disabled. A disabled row is never run by the
// shared menu; a chosen row is routed by the toolbar through the shell, never a
// second command path.
import type { ContextMenuItem, ContextMenuModel } from '../../commands/context-menu.ts';
import type { IconName } from '../../icons.tsx';

/** Section id of the hide/show menu (one section, stable). */
export const HEADSUP_HIDE_SHOW_SECTION_ID = 'headsup.hide_show';

/** The stable menu item ids of the four visibility rows. */
export const HEADSUP_HIDE_OBJECTS_ID = 'headsup.hideobjects';
export const HEADSUP_SHOW_OBJECTS_ID = 'headsup.showobjects';
export const HEADSUP_ISOLATE_OBJECTS_ID = 'headsup.isolateobjects';
export const HEADSUP_UNISOLATE_OBJECTS_ID = 'headsup.unisolateobjects';

/** The four real session-visibility commands, in menu order. */
export const HEADSUP_HIDE_SHOW_COMMANDS = Object.freeze([
  'HIDEOBJECTS',
  'SHOWOBJECTS',
  'ISOLATEOBJECTS',
  'UNISOLATEOBJECTS',
] as const);

export type HeadSupHideShowCommand = (typeof HEADSUP_HIDE_SHOW_COMMANDS)[number];

/**
 * Whether one visibility command may be requested right now.
 *
 * The caller computes it from the shell (`shell.canCommand(command)`); the
 * model never reads the host itself, so it can be exercised with plain Node.
 */
export type HeadSupCommandAvailability = (command: HeadSupHideShowCommand) => boolean;

const ROWS: readonly {
  readonly id: string;
  readonly key: string;
  readonly command: HeadSupHideShowCommand;
  readonly icon: IconName;
}[] = Object.freeze([
  { id: HEADSUP_HIDE_OBJECTS_ID, key: 'draw.kind.hideobjects', command: 'HIDEOBJECTS', icon: 'eyeOff' },
  { id: HEADSUP_SHOW_OBJECTS_ID, key: 'draw.kind.showobjects', command: 'SHOWOBJECTS', icon: 'eye' },
  { id: HEADSUP_ISOLATE_OBJECTS_ID, key: 'draw.kind.isolateobjects', command: 'ISOLATEOBJECTS', icon: 'layers' },
  { id: HEADSUP_UNISOLATE_OBJECTS_ID, key: 'draw.kind.unisolateobjects', command: 'UNISOLATEOBJECTS', icon: 'layers' },
]);

/** The visibility command named by a menu item id, or `null` for any other id. */
export function headsupHideShowCommandForMenuId(id: string): HeadSupHideShowCommand | null {
  const row = ROWS.find(entry => entry.id === id);
  return row ? row.command : null;
}

/**
 * The four-row hide/show menu model, in fixed order.
 *
 * Disabled rows are retained so the menu never reads as "this build has no
 * show"; the shared `ContextMenu` renders them disabled and skips them during
 * keyboard traversal. Admission is asked for all four commands, so the toolbar
 * can also decide whether the eye button itself is enabled from the same facts.
 */
export function headsupHideShowMenu(availability: HeadSupCommandAvailability): ContextMenuModel {
  const items: ContextMenuItem[] = ROWS.map(row => ({
    id: row.id,
    key: row.key,
    command: row.command,
    enabled: availability(row.command) === true,
    icon: row.icon,
  }));
  return { sections: [{ id: HEADSUP_HIDE_SHOW_SECTION_ID, items }] };
}

/** Whether the eye button may open at all: at least one row is admitted. */
export function headsupHideShowEnabled(availability: HeadSupCommandAvailability): boolean {
  return ROWS.some(row => availability(row.command) === true);
}
