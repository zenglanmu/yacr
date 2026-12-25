// The mechanical heads-up view-settings menu's pure data.
//
// The toolbar's view-settings button opens one shared `ContextMenu` with the
// existing command-line capabilities this build really has: the grid toggle
// (`GRID`), the UCS icon toggle (`UCSICON TOGGLE`), Shadows (`SHADOWS ON|OFF`)
// and Fog (`FOG ON|OFF`). The rows are plain model data: no DOM, no IPC, no
// storage and no dispatch. The caller supplies per-command admission from the
// shell (`shell.canCommand`), so a command the host cannot service right now
// stays visible and disabled. A disabled row is never run by the shared menu; a
// chosen row is routed by the toolbar through the shell, never a second command
// path.
//
// Each row also carries the real checked state when the host status can report
// it: `GRID` reads `cad_status.gridEnabled`, `UCSICON TOGGLE` reads the existing
// `ucsIconVisible(status)` helper (`cad_status.ucs.iconVisible`), and Shadows /
// Fog read the drawing's display answer (`shadows.enabled` / `fog.enabled`).
// The Shadows/Fog command is the real toggle direction for that
// known state (`SHADOWS OFF` when shown, `SHADOWS ON` when hidden). An unknown
// fact stays `undefined`, so the shared menu renders that row as a plain
// menuitem instead of guessing a check or cross; a known `false` is a real
// unchecked box. Without a display answer the Shadows/Fog rows stay disabled
// with no guessed command. Admission still decides `enabled` independently, so a
// disabled row keeps its command, icon and (when known) its check.
import type { ContextMenuItem, ContextMenuModel } from '../../commands/context-menu.ts';
import type { IconName } from '../../icons.tsx';
import type { CadStatus } from '../../cad/cad-status.ts';
import { ucsIconVisible } from '../../cad/ucs-manager.ts';
import type { DisplayAnswer } from '../concept/display.ts';
import { fogToggleCommand, shadowsToggleCommand } from '../concept/display-panels.ts';

/** Section id of the view-settings menu (one section, stable). */
export const HEADSUP_VIEW_SETTINGS_SECTION_ID = 'headsup.view_settings';

/** The stable menu item ids of the four view-settings rows. */
export const HEADSUP_GRID_ID = 'headsup.grid';
export const HEADSUP_UCSICON_ID = 'headsup.ucsicon';
export const HEADSUP_SHADOWS_ID = 'headsup.shadows';
export const HEADSUP_FOG_ID = 'headsup.fog';

/**
 * The existing command-line forms the menu can name, in menu order.
 *
 * `SHADOWS`/`FOG` each have the two real toggle directions; the current
 * display state selects one for the row.
 */
export const HEADSUP_VIEW_SETTINGS_COMMANDS = Object.freeze([
  'GRID',
  'UCSICON TOGGLE',
  'SHADOWS ON',
  'SHADOWS OFF',
  'FOG ON',
  'FOG OFF',
] as const);

export type HeadSupViewSettingsCommand = (typeof HEADSUP_VIEW_SETTINGS_COMMANDS)[number];

/**
 * Whether one view-settings command may be requested right now.
 *
 * The caller computes it from the shell (`shell.canCommand(command)`); the
 * model never reads the host itself, so it can be exercised with plain Node.
 */
export type HeadSupViewSettingsAvailability = (command: HeadSupViewSettingsCommand) => boolean;

type HeadSupViewSettingsRowKind = 'grid' | 'ucsicon' | 'shadows' | 'fog';

const ROWS: readonly {
  readonly id: string;
  readonly key: string;
  readonly kind: HeadSupViewSettingsRowKind;
  readonly icon: IconName;
}[] = Object.freeze([
  { id: HEADSUP_GRID_ID, key: 'overlay.grid', kind: 'grid', icon: 'grid' },
  { id: HEADSUP_UCSICON_ID, key: 'draw.kind.ucsicon', kind: 'ucsicon', icon: 'axes' },
  { id: HEADSUP_SHADOWS_ID, key: 'concept.panel.shadows', kind: 'shadows', icon: 'sun' },
  { id: HEADSUP_FOG_ID, key: 'concept.panel.fog', kind: 'fog', icon: 'view' },
]);

/** The view-settings command named by a menu item id, or `null` for any other id. */
export function headsupViewSettingsCommandForMenuId(
  id: string,
  display?: DisplayAnswer | null,
): HeadSupViewSettingsCommand | null {
  const row = ROWS.find(entry => entry.id === id);
  return row ? rowCommand(row.kind, display) : null;
}

/** `cad_status.gridEnabled`, or `undefined` when the status cannot report it. */
function gridChecked(status: Partial<CadStatus> | null | undefined): boolean | undefined {
  const on = status?.gridEnabled;
  return typeof on === 'boolean' ? on : undefined;
}

/** `cad_status.ucs.iconVisible`, or `undefined` when the status cannot report it. */
function ucsIconChecked(status: Partial<CadStatus> | null | undefined): boolean | undefined {
  const visible = ucsIconVisible(status);
  return visible === null ? undefined : visible;
}

/** The Shadows/Fog switch from the display answer, or `undefined`. */
function displayChecked(
  display: DisplayAnswer | null | undefined,
  part: 'shadows' | 'fog',
): boolean | undefined {
  const block = part === 'shadows' ? display?.shadows : display?.fog;
  const enabled = block?.enabled;
  return typeof enabled === 'boolean' ? enabled : undefined;
}

/**
 * The command a row would run right now, or `null` when it cannot be named.
 *
 * GRID/UCSICON have one fixed command. Shadows/Fog need the real current state
 * to pick the opposite direction; without a display answer there is no honest
 * toggle direction, so the row has no command and stays disabled.
 */
function rowCommand(
  kind: HeadSupViewSettingsRowKind,
  display?: DisplayAnswer | null,
): HeadSupViewSettingsCommand | null {
  if (kind === 'grid') return 'GRID';
  if (kind === 'ucsicon') return 'UCSICON TOGGLE';
  const enabled = displayChecked(display, kind);
  if (enabled === undefined) return null;
  if (kind === 'shadows') {
    return shadowsToggleCommand(!enabled) as HeadSupViewSettingsCommand;
  }
  return fogToggleCommand(!enabled) as HeadSupViewSettingsCommand;
}

/**
 * The four-row view-settings menu model, in fixed order.
 *
 * Disabled rows are retained so the menu never reads as "this build has no
 * grid"/"no UCS icon"/"no Shadows"/"no Fog"; the shared `ContextMenu` renders
 * them disabled and skips them during keyboard traversal. Admission is asked
 * for every command the row can name, so the toolbar can also decide whether
 * the gear button itself is enabled from the same facts. The optional host
 * `status` supplies the Grid/UCS-icon checked state; the optional `display`
 * answer supplies the Shadows/Fog state and toggle direction. Without
 * either (or without the relevant host field) the row stays a plain menuitem
 * (and Shadows/Fog stay disabled).
 */
export function headsupViewSettingsMenu(
  availability: HeadSupViewSettingsAvailability,
  status?: Partial<CadStatus> | null,
  display?: DisplayAnswer | null,
): ContextMenuModel {
  const items: ContextMenuItem[] = ROWS.map(row => {
    const command = rowCommand(row.kind, display);
    const checked = row.kind === 'grid'
      ? gridChecked(status)
      : row.kind === 'ucsicon'
        ? ucsIconChecked(status)
        : displayChecked(display, row.kind);
    return {
      id: row.id,
      key: row.key,
      command,
      enabled: command !== null && availability(command) === true,
      ...(checked === undefined ? {} : { checked }),
      icon: row.icon,
    };
  });
  return { sections: [{ id: HEADSUP_VIEW_SETTINGS_SECTION_ID, items }] };
}

/** Whether the gear button may open at all: at least one row is admitted. */
export function headsupViewSettingsEnabled(
  availability: HeadSupViewSettingsAvailability,
  display?: DisplayAnswer | null,
): boolean {
  return ROWS.some(row => {
    const command = rowCommand(row.kind, display);
    return command !== null && availability(command) === true;
  });
}
