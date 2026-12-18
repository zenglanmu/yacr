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

/** The Depth cell of the six preset rows: the preset origin is world 0 on its normal. */
export const UCS_ORTHO_DEPTH_PLACEHOLDER = '0.0000';

/**
 * Numeric tolerance for "the active UCS *is* this preset".
 *
 * The axis components are unit vectors, so 1e-6 admits a basis that agrees with
 * the preset to roughly 0.00006°; the origin component is in world units. The
 * host normalises the typed basis (`WorkPlane::from_three_points`) and a preset
 * written with exact ±1 components survives that round trip unchanged, so this
 * tolerance only separates "a numerically identical plane" from "a rotated or
 * offset one", never two different presets (they differ by 90°).
 */
export const UCS_ORTHO_TOLERANCE = 1e-6;

export interface UcsOrthoRow {
  readonly key: string;
  readonly labelKey: string;
  /** Reference depth shown in the dialog; the preset origin has this elevation. */
  readonly depth: string;
  /** The exact typed `UCS` line that applies this preset. */
  readonly command: string;
  readonly origin: WorldPoint;
  readonly xAxis: WorldPoint;
  readonly yAxis: WorldPoint;
  /** Local Z (`xAxis × yAxis`): the side the plane faces, i.e. the view side. */
  readonly zAxis: WorldPoint;
}

const ORIGIN_0: WorldPoint = Object.freeze([0, 0, 0]) as WorldPoint;

/**
 * The six Orthographic UCS presets.
 *
 * Each preset is world origin 0,0,0 (Depth 0) and takes its in-plane axes from
 * the matching standard view of this host (`cad-app` `StandardView::eye_offset`
 * / `up_hint`, `ViewBasis::from_forward_up`): the preset's local Z points at the
 * viewer (the `eye_offset` side) and local X/Y are that view's screen right/up.
 * `z = x × y` holds for all six (pinned by the unit tests), so every preset is a
 * right-handed orthonormal basis the host accepts verbatim.
 *
 * `UCS 3POINT` takes origin + a point on the +X side + a point on the +Y side,
 * so the axis matrix is written out as unit points and only the linear
 * directions matter (the host orthogonalises Y against X; they are already
 * perpendicular here).
 */
export const UCS_ORTHO_ROWS: readonly UcsOrthoRow[] = Object.freeze([
  Object.freeze({
    key: 'top',
    labelKey: 'ucs_manager.ortho.top',
    depth: UCS_ORTHO_DEPTH_PLACEHOLDER,
    command: 'UCS WORLD',
    origin: ORIGIN_0,
    xAxis: Object.freeze([1, 0, 0]) as WorldPoint,
    yAxis: Object.freeze([0, 1, 0]) as WorldPoint,
    zAxis: Object.freeze([0, 0, 1]) as WorldPoint,
  }),
  Object.freeze({
    key: 'bottom',
    labelKey: 'ucs_manager.ortho.bottom',
    depth: UCS_ORTHO_DEPTH_PLACEHOLDER,
    command: 'UCS 3POINT 0 0 0 -1 0 0 0 1 0',
    origin: ORIGIN_0,
    xAxis: Object.freeze([-1, 0, 0]) as WorldPoint,
    yAxis: Object.freeze([0, 1, 0]) as WorldPoint,
    zAxis: Object.freeze([0, 0, -1]) as WorldPoint,
  }),
  Object.freeze({
    key: 'front',
    labelKey: 'ucs_manager.ortho.front',
    depth: UCS_ORTHO_DEPTH_PLACEHOLDER,
    command: 'UCS 3POINT 0 0 0 1 0 0 0 0 1',
    origin: ORIGIN_0,
    xAxis: Object.freeze([1, 0, 0]) as WorldPoint,
    yAxis: Object.freeze([0, 0, 1]) as WorldPoint,
    zAxis: Object.freeze([0, -1, 0]) as WorldPoint,
  }),
  Object.freeze({
    key: 'back',
    labelKey: 'ucs_manager.ortho.back',
    depth: UCS_ORTHO_DEPTH_PLACEHOLDER,
    command: 'UCS 3POINT 0 0 0 -1 0 0 0 0 1',
    origin: ORIGIN_0,
    xAxis: Object.freeze([-1, 0, 0]) as WorldPoint,
    yAxis: Object.freeze([0, 0, 1]) as WorldPoint,
    zAxis: Object.freeze([0, 1, 0]) as WorldPoint,
  }),
  Object.freeze({
    key: 'left',
    labelKey: 'ucs_manager.ortho.left',
    depth: UCS_ORTHO_DEPTH_PLACEHOLDER,
    command: 'UCS 3POINT 0 0 0 0 -1 0 0 0 1',
    origin: ORIGIN_0,
    xAxis: Object.freeze([0, -1, 0]) as WorldPoint,
    yAxis: Object.freeze([0, 0, 1]) as WorldPoint,
    zAxis: Object.freeze([-1, 0, 0]) as WorldPoint,
  }),
  Object.freeze({
    key: 'right',
    labelKey: 'ucs_manager.ortho.right',
    depth: UCS_ORTHO_DEPTH_PLACEHOLDER,
    command: 'UCS 3POINT 0 0 0 0 1 0 0 0 1',
    origin: ORIGIN_0,
    xAxis: Object.freeze([0, 1, 0]) as WorldPoint,
    yAxis: Object.freeze([0, 0, 1]) as WorldPoint,
    zAxis: Object.freeze([1, 0, 0]) as WorldPoint,
  }),
]);

/** One preset row by its stable key, or `null` for an unknown key. */
export function ucsOrthoRow(key: unknown): UcsOrthoRow | null {
  const wanted = String(key ?? '').trim();
  if (wanted.length === 0) return null;
  return UCS_ORTHO_ROWS.find(row => row.key === wanted) ?? null;
}

/** The exact `Set Current` line of one preset, or `null` for an unknown key. */
export function ucsOrthoSetCurrentCommand(key: unknown): string | null {
  return ucsOrthoRow(key)?.command ?? null;
}

/** The preset as a plane record (the read-only Details dialog's input shape). */
export function ucsOrthoPlane(row: UcsOrthoRow): CadNamedUcs {
  return {
    name: row.key,
    origin: row.origin,
    xAxis: row.xAxis,
    yAxis: row.yAxis,
    zAxis: row.zAxis,
  };
}

function vectorMatches(
  actual: readonly number[] | null | undefined,
  expected: readonly number[],
  tolerance: number,
): boolean {
  if (!Array.isArray(actual) || actual.length !== 3) return false;
  return expected.every((value, index) => {
    const found = actual[index];
    return typeof found === 'number'
      && Number.isFinite(found)
      && Math.abs(found - value) <= tolerance;
  });
}

/** Whether the host's active plane is this preset (origin and all three axes). */
export function ucsPlaneMatchesPreset(
  plane: Pick<CadNamedUcs, 'origin' | 'xAxis' | 'yAxis' | 'zAxis'> | null | undefined,
  preset: Pick<UcsOrthoRow, 'origin' | 'xAxis' | 'yAxis' | 'zAxis'>,
  tolerance: number = UCS_ORTHO_TOLERANCE,
): boolean {
  if (plane === null || plane === undefined) return false;
  return vectorMatches(plane.origin, preset.origin, tolerance)
    && vectorMatches(plane.xAxis, preset.xAxis, tolerance)
    && vectorMatches(plane.yAxis, preset.yAxis, tolerance)
    && vectorMatches(plane.zAxis, preset.zAxis, tolerance);
}

/**
 * The preset key matching the host's active UCS, or `null` when the active
 * plane is not one of the six presets (a saved/named or unnamed plane). Read
 * only from `cad_status.ucs`, so a `Set Current` is never mirrored locally.
 */
export function ucsOrthoCurrentKey(
  status: Partial<CadStatus> | null | undefined,
  tolerance: number = UCS_ORTHO_TOLERANCE,
): string | null {
  const plane = status?.ucs ?? null;
  if (plane === null) return null;
  for (const row of UCS_ORTHO_ROWS) {
    if (ucsPlaneMatchesPreset(plane, row, tolerance)) return row.key;
  }
  return null;
}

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
 * disabled. The preset plane itself is applied by `Set Current`; per-preset
 * depth and the depth dialog are not modelled by this host.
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
            pendingKey: 'ucs_manager.pending.ortho_menu',
          },
          {
            id: UCS_ORTHO_MENU_IDS.depth,
            key: 'ucs_manager.depth',
            command: null,
            enabled: false,
            pendingKey: 'ucs_manager.pending.ortho_menu',
          },
        ],
      },
    ],
  };
}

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
