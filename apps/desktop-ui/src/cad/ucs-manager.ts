// UCS dialog model (pure data, no React/DOM).
//
// AutoCAD's bare UCSMAN opens the UCS dialog with three official tabs:
// `Named UCSs`, `Orthographic UCSs` and `Settings`. This build projects the
// active UCS (`cad_status.ucs`) and the named UCS table
// (`cad_status.ucsNamed[]`, persisted with the drawing) and edits only the
// modelled Named UCS actions through the real `UCS SAVE <name>`, `UCS WORLD`,
// `UCSMAN RESTORE <name>` and `UCSMAN DELETE <name>` commands. The Orthographic
// UCSs and Settings tabs are explicit disabled placeholders: this host has no
// orthographic-UCS tree, depth or base model, and no UCS icon/settings
// projection.
//
// The named UCS list is saved with the drawing (`.ymodel`); the active work
// plane (the viewport's `work_plane`) and the `UCS Previous` history remain
// session/view state. The dialog says so honestly.
import type { CadNamedUcs, CadStatus } from './cad-status.ts';
import type { ContextMenuModel, ContextMenuItem } from '../commands/context-menu.ts';

const CONTROL = /[\u0000-\u001f\u007f]/;

/** Whether typed text is the bare `UCSMAN` dialog selector. */
export function isUcsManagerDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'UCSMAN';
}

/** The saved named UCS rows, tolerating an older host's omission. */
export function ucsManagerRows(
  status: Partial<CadStatus> | null | undefined,
): readonly CadNamedUcs[] {
  return Array.isArray(status?.ucsNamed) ? status.ucsNamed : [];
}

/** Local validation key for a saved UCS name, or `null` when usable. */
export function ucsNameErrorKey(rawName: unknown): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0) return 'ucs_manager.error.required';
  if (CONTROL.test(name) || name.includes('"')) return 'ucs_manager.error.invalid_name';
  return null;
}

/** `UCS SAVE <name>` (the rest of the line is the saved name). */
export function ucsSaveCommand(rawName: unknown): string | null {
  if (ucsNameErrorKey(rawName) !== null) return null;
  return `UCS SAVE ${String(rawName ?? '').trim()}`;
}

/** `UCSMAN RESTORE <name>`. */
export function ucsRestoreCommand(rawName: unknown): string | null {
  if (ucsNameErrorKey(rawName) !== null) return null;
  return `UCSMAN RESTORE ${String(rawName ?? '').trim()}`;
}

/** `UCSMAN DELETE <name>`. */
export function ucsDeleteCommand(rawName: unknown): string | null {
  if (ucsNameErrorKey(rawName) !== null) return null;
  return `UCSMAN DELETE ${String(rawName ?? '').trim()}`;
}

/** `UCS WORLD`: the always-available world coordinate system. */
export function ucsWorldCommand(): string {
  return 'UCS WORLD';
}

/** Whether a UCS name token is the built-in World coordinate system. */
export function ucsIsWorldName(rawName: unknown): boolean {
  return String(rawName ?? '').trim().toLowerCase() === 'world';
}

/**
 * Whether a UCS name token is the host's unnamed-current token (`*UNNAMED*`),
 * an empty token, or the English placeholder `Unnamed`.
 */
export function ucsIsUnnamed(rawName: unknown): boolean {
  const name = String(rawName ?? '').trim().toLowerCase();
  return name.length === 0 || name === 'unnamed' || name === '*unnamed*';
}

/** Catalog key for the World / Unnamed display tokens, or `null` for a saved name. */
export function ucsCurrentNameKey(rawName: unknown): string | null {
  if (ucsIsWorldName(rawName)) return 'ucs_manager.world';
  if (ucsIsUnnamed(rawName)) return 'ucs_manager.unnamed';
  return null;
}

/** World plane basis for the always-present World row (no fabricated saved row). */
export const UCS_WORLD_PLANE: CadNamedUcs = {
  name: 'World',
  origin: [0, 0, 0],
  xAxis: [1, 0, 0],
  yAxis: [0, 1, 0],
  zAxis: [0, 0, 1],
};

/** How one row of the Named UCSs list is backed. */
export type UcsRowKind = 'world' | 'named' | 'unnamed';

/** One row of the Named UCSs list: the built-in World, a saved row, or the unnamed current plane. */
export interface UcsListRow extends CadNamedUcs {
  readonly kind: UcsRowKind;
}

const UCS_WORLD_ROW: UcsListRow = {
  ...UCS_WORLD_PLANE,
  kind: 'world',
};

/**
 * The Named UCSs list: World first, then the saved rows (persisted with the
 * drawing) in host order, then (only when the active UCS is unnamed) the real
 * unnamed current plane so its Details can be inspected. Never fabricates
 * saved names.
 */
export function ucsDialogRows(
  status: Partial<CadStatus> | null | undefined,
): readonly UcsListRow[] {
  const rows: UcsListRow[] = [UCS_WORLD_ROW];
  for (const row of ucsManagerRows(status)) {
    rows.push({
      name: row.name,
      origin: row.origin,
      xAxis: row.xAxis,
      yAxis: row.yAxis,
      zAxis: row.zAxis,
      kind: 'named',
    });
  }
  const active = status?.ucs ?? null;
  if (active !== null && ucsIsUnnamed(active.name)) {
    const name = active.name.trim().length > 0 ? active.name : '*UNNAMED*';
    rows.push({
      name,
      origin: active.origin,
      xAxis: active.xAxis,
      yAxis: active.yAxis,
      zAxis: active.zAxis,
      kind: 'unnamed',
    });
  }
  return rows;
}

/** Whether one Named UCSs row is the active UCS reported by the host. */
export function ucsRowIsCurrent(row: Pick<UcsListRow, 'name' | 'kind'>, activeName: unknown): boolean {
  if (row.kind === 'world') return ucsIsWorldName(activeName);
  if (row.kind === 'unnamed') return ucsIsUnnamed(activeName);
  return String(activeName ?? '').trim().toLowerCase() === row.name.trim().toLowerCase();
}

/**
 * The exact `Set Current` command for a Named UCSs row: the real `UCS WORLD`
 * for World (World is not in the named table) and the existing
 * `UCSMAN RESTORE <name>` path for saved rows. The unnamed current row cannot
 * be restored because it is not a saved definition.
 */
export function ucsSetCurrentCommand(rawName: unknown): string | null {
  if (ucsIsUnnamed(rawName)) return null;
  if (ucsIsWorldName(rawName)) return ucsWorldCommand();
  return ucsRestoreCommand(rawName);
}

/** Format a 3-vector readout for the dialog (six decimals, trailing zeros kept). */
export function formatUcsVector(vector: readonly number[] | null | undefined): string {
  if (!Array.isArray(vector) || vector.length !== 3 || !vector.every(Number.isFinite)) return '—';
  return vector.map(value => (Object.is(value, -0) ? 0 : value).toFixed(6)).join(', ');
}

/** Read-only content of the separate `UCS Details` dialog. */
export interface UcsDetails {
  readonly name: string;
  /** Catalog key for the World/Unnamed token, or `null` when `name` is a saved name. */
  readonly nameKey: string | null;
  readonly origin: string;
  readonly xAxis: string;
  readonly yAxis: string;
  readonly zAxis: string;
  /** Catalog key of the `Relative To` value; this build only has World (UCSBASE unmodelled). */
  readonly relativeToKey: string;
}

/** Build the read-only Details fields from a real plane (World, saved or unnamed current). */
export function ucsDetailsOf(plane: CadNamedUcs | null | undefined): UcsDetails | null {
  if (plane === null || plane === undefined) return null;
  return {
    name: plane.name,
    nameKey: ucsCurrentNameKey(plane.name),
    origin: formatUcsVector(plane.origin),
    xAxis: formatUcsVector(plane.xAxis),
    yAxis: formatUcsVector(plane.yAxis),
    zAxis: formatUcsVector(plane.zAxis),
    relativeToKey: 'ucs_manager.world',
  };
}

/** The three official UCS dialog tabs, in the official order. */
export type UcsTabId = 'named' | 'orthographic' | 'settings';

export interface UcsTab {
  readonly id: UcsTabId;
  readonly labelKey: string;
}

export const UCS_TABS: readonly UcsTab[] = Object.freeze([
  Object.freeze({ id: 'named', labelKey: 'ucs_manager.tab.named' }),
  Object.freeze({ id: 'orthographic', labelKey: 'ucs_manager.tab.orthographic' }),
  Object.freeze({ id: 'settings', labelKey: 'ucs_manager.tab.settings' }),
]);

/** The Named UCSs shortcut-menu item ids and official order. */
export const UCS_NAMED_MENU_IDS = Object.freeze({
  setCurrent: 'ucs.named.set_current',
  rename: 'ucs.named.rename',
  delete: 'ucs.named.delete',
});

export const UCS_NAMED_MENU_ORDER: readonly string[] = Object.freeze([
  UCS_NAMED_MENU_IDS.setCurrent,
  UCS_NAMED_MENU_IDS.rename,
  UCS_NAMED_MENU_IDS.delete,
]);

export interface UcsNamedMenuContext {
  readonly rowName?: string | null;
  readonly rowKind?: UcsRowKind | null;
  /** False when no drawing is open; omitted defaults to true. */
  readonly ready?: boolean;
  readonly busy?: boolean;
}

/**
 * The Named UCSs right-click menu. Set Current and Delete are real host
 * commands (World and the unnamed current row are protected); Rename is
 * disabled with a pending reason because the host has no rename syntax.
 */
export function ucsNamedContextMenu(context: UcsNamedMenuContext = {}): ContextMenuModel {
  const kind: UcsRowKind = context.rowKind === 'world' || context.rowKind === 'unnamed'
    ? context.rowKind
    : 'named';
  const name = typeof context.rowName === 'string' && context.rowName.trim().length > 0
    ? context.rowName.trim()
    : null;
  const editable = context.ready !== false && context.busy !== true && name !== null;
  const setCurrentCommand = !editable || kind === 'unnamed' || name === null
    ? null
    : kind === 'world'
      ? ucsWorldCommand()
      : ucsRestoreCommand(name);
  const deleteEnabled = editable && kind === 'named' && name !== null;
  const deleteCommand = deleteEnabled ? ucsDeleteCommand(name) : null;
  const renamePending = kind === 'world'
    ? 'ucs_manager.pending.world_protected'
    : kind === 'unnamed'
      ? 'ucs_manager.pending.unnamed_current'
      : 'ucs_manager.pending.rename';
  const deletePending = kind === 'world'
    ? 'ucs_manager.pending.world_protected'
    : kind === 'unnamed'
      ? 'ucs_manager.pending.unnamed_current'
      : undefined;
  const setCurrentPending = kind === 'unnamed' ? 'ucs_manager.pending.unnamed_current' : undefined;

  const items: ContextMenuItem[] = [
    {
      id: UCS_NAMED_MENU_IDS.setCurrent,
      key: 'ucs_manager.set_current',
      command: setCurrentCommand,
      enabled: setCurrentCommand !== null,
      ...(setCurrentPending === undefined ? {} : { pendingKey: setCurrentPending }),
    },
    {
      id: UCS_NAMED_MENU_IDS.rename,
      key: 'ucs_manager.rename',
      command: null,
      enabled: false,
      pendingKey: renamePending,
    },
    {
      id: UCS_NAMED_MENU_IDS.delete,
      key: 'ucs_manager.delete',
      command: deleteCommand,
      enabled: deleteCommand !== null,
      ...(deletePending === undefined ? {} : { pendingKey: deletePending }),
    },
  ];
  return { sections: [{ id: 'ucs.menu.named', items }] };
}

/** The six official Orthographic UCS rows (disabled placeholders; Depth 0.0000 is the reference value). */
export const UCS_ORTHO_DEPTH_PLACEHOLDER = '0.0000';

export interface UcsOrthoRow {
  readonly key: string;
  readonly labelKey: string;
  /** Reference depth shown in the official dialog; not a host value. */
  readonly depth: string;
}

export const UCS_ORTHO_ROWS: readonly UcsOrthoRow[] = Object.freeze([
  Object.freeze({ key: 'top', labelKey: 'ucs_manager.ortho.top', depth: UCS_ORTHO_DEPTH_PLACEHOLDER }),
  Object.freeze({ key: 'bottom', labelKey: 'ucs_manager.ortho.bottom', depth: UCS_ORTHO_DEPTH_PLACEHOLDER }),
  Object.freeze({ key: 'front', labelKey: 'ucs_manager.ortho.front', depth: UCS_ORTHO_DEPTH_PLACEHOLDER }),
  Object.freeze({ key: 'back', labelKey: 'ucs_manager.ortho.back', depth: UCS_ORTHO_DEPTH_PLACEHOLDER }),
  Object.freeze({ key: 'left', labelKey: 'ucs_manager.ortho.left', depth: UCS_ORTHO_DEPTH_PLACEHOLDER }),
  Object.freeze({ key: 'right', labelKey: 'ucs_manager.ortho.right', depth: UCS_ORTHO_DEPTH_PLACEHOLDER }),
]);

/** The Orthographic UCSs shortcut-menu item ids. */
export const UCS_ORTHO_MENU_IDS = Object.freeze({
  reset: 'ucs.ortho.reset',
  depth: 'ucs.ortho.depth',
});

export const UCS_ORTHO_MENU_ORDER: readonly string[] = Object.freeze([
  UCS_ORTHO_MENU_IDS.reset,
  UCS_ORTHO_MENU_IDS.depth,
]);

/**
 * The Orthographic UCSs right-click menu: Reset and Depth stay visible but
 * disabled; this host has no orthographic UCS model and no Depth dialog.
 */
export function ucsOrthographicContextMenu(): ContextMenuModel {
  return {
    sections: [
      {
        id: 'ucs.menu.orthographic',
        items: [
          {
            id: UCS_ORTHO_MENU_IDS.reset,
            key: 'ucs_manager.reset',
            command: null,
            enabled: false,
            pendingKey: 'ucs_manager.pending.orthographic',
          },
          {
            id: UCS_ORTHO_MENU_IDS.depth,
            key: 'ucs_manager.depth',
            command: null,
            enabled: false,
            pendingKey: 'ucs_manager.pending.orthographic',
          },
        ],
      },
    ],
  };
}

/** One disabled Settings placeholder row; `referenceChecked` is the AutoCAD reference default. */
export interface UcsSettingRow {
  readonly key: string;
  readonly labelKey: string;
  readonly referenceChecked: boolean;
}

/** The four official `UCS Icon settings` rows, all disabled placeholders. */
export const UCS_ICON_SETTINGS_ROWS: readonly UcsSettingRow[] = Object.freeze([
  Object.freeze({ key: 'icon_on', labelKey: 'ucs_manager.settings.on', referenceChecked: true }),
  Object.freeze({ key: 'icon_origin', labelKey: 'ucs_manager.settings.icon_origin', referenceChecked: true }),
  Object.freeze({ key: 'icon_all_viewports', labelKey: 'ucs_manager.settings.icon_all_viewports', referenceChecked: false }),
  Object.freeze({ key: 'icon_select', labelKey: 'ucs_manager.settings.icon_select', referenceChecked: false }),
]);

/** The two official `UCS settings` rows, all disabled placeholders. */
export const UCS_SETTINGS_ROWS: readonly UcsSettingRow[] = Object.freeze([
  Object.freeze({ key: 'save_viewport', labelKey: 'ucs_manager.settings.save_viewport', referenceChecked: true }),
  Object.freeze({ key: 'update_plan', labelKey: 'ucs_manager.settings.update_plan', referenceChecked: false }),
]);
