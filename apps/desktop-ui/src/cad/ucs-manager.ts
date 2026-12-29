// UCS dialog model (pure data, no React/DOM).
//
// The bare UCSMAN selector opens the UCS dialog with three tabs: `Named UCSs`,
// `Orthographic UCSs` and `Settings`. This build projects the active UCS
// (`cad_status.ucs`) and the named UCS table (`cad_status.ucsNamed[]`, persisted
// with the drawing).
//
// Real host paths, all through the existing typed command family:
// - Named rows: `UCS SAVE <name>`, `UCS WORLD`, `UCSMAN RESTORE <name>`,
//   `UCSMAN DELETE <name>`.
// - Orthographic rows: `Set Current` applies the six standard preset planes with
//   `UCS WORLD` (Top) or `UCS 3POINT ...` (the other five). The current row is
//   decided from `cad_status.ucs` (origin/X/Y/Z within `UCS_ORTHO_TOLERANCE`),
//   never from a local mirror. The preset origin is world (0, 0, 0) — the
//   dialog's Depth 0 — because this host has no per-preset depth model.
// - Settings: the icon `On` switch is the host's `UCSICON ON|OFF` session flag
//   (`cad_status.ucs.iconVisible`), so it is real and read back from the host.
//
// Still pending (explicit disabled placeholders, never fabricated): per-preset
// Depth values, the `Relative to` base, the Orthographic `Reset`/`Depth`
// shortcut items, the remaining icon options and the two UCS settings.
//
// The named UCS list is saved with the drawing (`.ymodel`); the active work
// plane (the viewport's `work_plane`) and the `UCS Previous` history remain
// session/view state. The dialog says so honestly.
import type { CadNamedUcs, CadStatus, WorldPoint } from './cad-status.ts';
import type { ContextMenuModel, ContextMenuItem } from '../commands/context-menu.ts';
import { CONTROL, ORIGIN_0, UCS_NAMED_MENU_IDS, UCS_NAMED_MENU_ORDER, UCS_ORTHO_DEPTH_PLACEHOLDER, UCS_ORTHO_MENU_IDS, UCS_ORTHO_MENU_ORDER, UCS_ORTHO_ROWS, UCS_ORTHO_TOLERANCE, UCS_TABS, UCS_WORLD_PLANE, UCS_WORLD_ROW, formatUcsVector, isUcsManagerDialogCommand, ucsCurrentNameKey, ucsDeleteCommand, ucsDetailsOf, ucsDialogRows, ucsIsUnnamed, ucsIsWorldName, ucsManagerRows, ucsNameErrorKey, ucsNamedContextMenu, ucsOrthoCurrentKey, ucsOrthoPlane, ucsOrthoRow, ucsOrthoSetCurrentCommand, ucsOrthographicContextMenu, ucsPlaneMatchesPreset, ucsRestoreCommand, ucsRowIsCurrent, ucsSaveCommand, ucsSetCurrentCommand, ucsWorldCommand, vectorMatches } from "./dialog-command-rows.ts";
import type { UcsDetails, UcsListRow, UcsNamedMenuContext, UcsOrthoRow, UcsRowKind, UcsTab, UcsTabId } from "./dialog-command-rows.ts";

/**
 * One Settings row.
 *
 * `wired` marks the single row this host really models: the icon `On` switch,
 * which is the session `UCSICON ON|OFF` flag projected as
 * `cad_status.ucs.iconVisible`. Every other row is an explicit disabled
 * placeholder whose `referenceChecked` is only a reference default (it is shown
 * unchecked/checked from that constant, never written back).
 */
export interface UcsSettingRow {
  readonly key: string;
  readonly labelKey: string;
  readonly referenceChecked: boolean;
  readonly wired: boolean;
}

/** The four `UCS Icon settings` rows; only `icon_on` is wired to the host. */
export const UCS_ICON_SETTINGS_ROWS: readonly UcsSettingRow[] = Object.freeze([
  Object.freeze({ key: 'icon_on', labelKey: 'ucs_manager.settings.on', referenceChecked: true, wired: true }),
  Object.freeze({ key: 'icon_origin', labelKey: 'ucs_manager.settings.icon_origin', referenceChecked: true, wired: false }),
  Object.freeze({ key: 'icon_all_viewports', labelKey: 'ucs_manager.settings.icon_all_viewports', referenceChecked: false, wired: false }),
  Object.freeze({ key: 'icon_select', labelKey: 'ucs_manager.settings.icon_select', referenceChecked: false, wired: false }),
]);

/** The two `UCS settings` rows, both disabled placeholders. */
export const UCS_SETTINGS_ROWS: readonly UcsSettingRow[] = Object.freeze([
  Object.freeze({ key: 'save_viewport', labelKey: 'ucs_manager.settings.save_viewport', referenceChecked: true, wired: false }),
  Object.freeze({ key: 'update_plan', labelKey: 'ucs_manager.settings.update_plan', referenceChecked: false, wired: false }),
]);

/**
 * The host's live UCS-icon visibility (`cad_status.ucs.iconVisible`), or `null`
 * when the status carries no UCS block (no drawing open, or an older host).
 * `null` must render as "not readable" — never as a local `false`.
 */
export function ucsIconVisible(status: Partial<CadStatus> | null | undefined): boolean | null {
  const ucs = status?.ucs;
  if (ucs === undefined || ucs === null) return null;
  return typeof ucs.iconVisible === 'boolean' ? ucs.iconVisible : null;
}

/** The exact `UCSICON ON|OFF` line that sets the host's icon flag. */
export function ucsIconCommand(visible: boolean): string {
  return visible ? 'UCSICON ON' : 'UCSICON OFF';
}
export { UCS_NAMED_MENU_IDS, UCS_NAMED_MENU_ORDER, UCS_ORTHO_DEPTH_PLACEHOLDER, UCS_ORTHO_MENU_IDS, UCS_ORTHO_MENU_ORDER, UCS_ORTHO_ROWS, UCS_ORTHO_TOLERANCE, UCS_TABS, UCS_WORLD_PLANE, formatUcsVector, isUcsManagerDialogCommand, ucsCurrentNameKey, ucsDeleteCommand, ucsDetailsOf, ucsDialogRows, ucsIsUnnamed, ucsIsWorldName, ucsManagerRows, ucsNameErrorKey, ucsNamedContextMenu, ucsOrthoCurrentKey, ucsOrthoPlane, ucsOrthoRow, ucsOrthoSetCurrentCommand, ucsOrthographicContextMenu, ucsPlaneMatchesPreset, ucsRestoreCommand, ucsRowIsCurrent, ucsSaveCommand, ucsSetCurrentCommand, ucsWorldCommand } from "./dialog-command-rows.ts";
export type { UcsDetails, UcsListRow, UcsNamedMenuContext, UcsOrthoRow, UcsRowKind, UcsTab, UcsTabId } from "./dialog-command-rows.ts";
