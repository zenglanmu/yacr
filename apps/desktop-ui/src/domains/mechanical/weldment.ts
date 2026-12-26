// Weldment write lines shared by the FeatureManager strips and the Weldment
// tray panel. The syntax layer (`rollback_argument.rs`, `weldment_*_argument`)
// checks finite positive numbers; the document host
// (`crates/cad-app/src/app_weldment`) owns selection and the numeric bounds and
// refuses anything else by name. Where an existing FeatureManager strip already
// pinned a narrower host bound (member size, end-cap, gusset, weld leg, profile
// sizes), the builder keeps that bound; `ENDTRIM` leaves its 1..=60 range to
// the host so the host's own refusal is shown verbatim.

import type { CadWeldProfileStatus } from '../../cad/cad-status-types.ts';
import type { Translator } from '../../i18n.ts';

/** The tray panel's local validation keys (one per builder family). */
const WELDMENT_PANEL_INVALID_KEYS = {
  member: 'weldment.panel.invalid.member',
  endCap: 'weldment.panel.invalid.endcap',
  gusset: 'weldment.panel.invalid.gusset',
  weldBead: 'weldment.panel.invalid.weld',
  endTrim: 'weldment.panel.invalid.trim',
  profileAdd: 'weldment.panel.invalid.profile',
  profileName: 'weldment.panel.invalid.profile_name',
} as const;

export type WeldmentPanelField = keyof typeof WELDMENT_PANEL_INVALID_KEYS;

/** The catalog key naming the unusable input for one panel operation. */
export function weldmentPanelInvalidKey(field: WeldmentPanelField): string {
  return WELDMENT_PANEL_INVALID_KEYS[field];
}

/** `STRUCTURALMEMBER <size>`; the host accepts 1..=200 model units. */
export function structuralMemberCommand(size: string | number): string | null {
  const parsed = typeof size === 'number' ? size : Number(size);
  if (!Number.isFinite(parsed) || parsed < 1 || parsed > 200) return null;
  return `STRUCTURALMEMBER ${parsed}`;
}

/**
 * `ENDCAP <thickness>`; the host accepts 0.5..=50 model units and closes the
 * selected structural members.
 */
export function endCapCommand(thickness: string | number): string | null {
  const parsed = typeof thickness === 'number' ? thickness : Number(thickness);
  if (!Number.isFinite(parsed) || parsed < 0.5 || parsed > 50) return null;
  return `ENDCAP ${parsed}`;
}

/**
 * `GUSSET <height> <thickness>`: a triangular plate between two selected
 * members; the host accepts height 1..=500 and thickness 0.5..=50.
 */
export function gussetCommand(
  height: string | number,
  thickness: string | number,
): string | null {
  const h = typeof height === 'number' ? height : Number(height);
  const t = typeof thickness === 'number' ? thickness : Number(thickness);
  if (!Number.isFinite(h) || h < 1 || h > 500) return null;
  if (!Number.isFinite(t) || t < 0.5 || t > 50) return null;
  return `GUSSET ${h} ${t}`;
}

/**
 * `WELDBEAD <leg> <length>`: a fillet bead between two selected members; the
 * host accepts leg 1..=50 and bounds the length by the member span.
 */
export function weldBeadCommand(
  leg: string | number,
  length: string | number,
): string | null {
  const l = typeof leg === 'number' ? leg : Number(leg);
  const n = typeof length === 'number' ? length : Number(length);
  if (!Number.isFinite(l) || l < 1 || l > 50) return null;
  if (!Number.isFinite(n) || n <= 0) return null;
  return `WELDBEAD ${l} ${n}`;
}

// `WeldProfile::validate` in `app_weldment/weldment_member.rs` owns the name
// rule: 1..=32 ASCII letters/digits/`_`/`-`/`.`, trimmed and with no whitespace
// or control characters (`weldment.profile_name`).
function profileName(name: string): string | null {
  const token = name.trim();
  return /^[A-Za-z0-9_.-]{1,32}$/.test(token) ? token : null;
}

/** `WELDPROFILE ADD <name> RECT <w> <h>` or `null`. */
export function weldProfileAddRectCommand(name: string, width: string | number, height: string | number): string | null {
  const token = profileName(name);
  const w = typeof width === 'number' ? width : Number(width);
  const h = typeof height === 'number' ? height : Number(height);
  if (token === null) return null;
  if (!Number.isFinite(w) || w < 1 || w > 500) return null;
  if (!Number.isFinite(h) || h < 1 || h > 500) return null;
  return `WELDPROFILE ADD ${token} RECT ${w} ${h}`;
}

/** `WELDPROFILE ADD <name> TUBE <size> <wall>` or `null`. */
export function weldProfileAddTubeCommand(name: string, size: string | number, wall: string | number): string | null {
  const token = profileName(name);
  const s = typeof size === 'number' ? size : Number(size);
  const t = typeof wall === 'number' ? wall : Number(wall);
  if (token === null) return null;
  if (!Number.isFinite(s) || s < 1 || s > 500) return null;
  if (!Number.isFinite(t) || t <= 0 || t * 2 >= s) return null;
  return `WELDPROFILE ADD ${token} TUBE ${s} ${t}`;
}

/**
 * `WELDPROFILE ADD <name> RECT <width> <height>` or
 * `WELDPROFILE ADD <name> TUBE <size> <wall>`, or `null`.
 *
 * `kind` is matched case-insensitively and normalized to `RECT`/`TUBE`; any
 * other token is refused before IPC. Section sizes follow the host's
 * `WeldProfile::validate` bounds (1..=500, with a tube wall less than half the
 * side).
 */
export function weldProfileAddCommand(
  name: string,
  kind: string,
  first: string | number,
  second: string | number,
): string | null {
  switch (kind.trim().toUpperCase()) {
    case 'RECT': return weldProfileAddRectCommand(name, first, second);
    case 'TUBE': return weldProfileAddTubeCommand(name, first, second);
    default: return null;
  }
}

export function weldProfileRenameCommand(from: string, to: string): string | null {
  const oldName = profileName(from);
  const newName = profileName(to);
  if (oldName === null || newName === null) return null;
  return `WELDPROFILE RENAME ${oldName} ${newName}`;
}

export function weldProfileDeleteCommand(name: string): string | null {
  const token = profileName(name);
  return token === null ? null : `WELDPROFILE DELETE ${token}`;
}

/**
 * The read-only summary of one document weldment profile row
 * (`cad_status.weldProfiles[]`, round 106): the localized section-kind label
 * plus the row's real stored dimensions, e.g. `Rectangle (RECT) 40×60` or
 * `Square tube (TUBE) 40×40×3`.
 *
 * A tube's `width` is its side length (`width == height == size`); a solid
 * rectangle's width and height are reported as stored. A tube row without a
 * wall (which `parseCadStatus` rejects, so this can only come from a hand-built
 * fixture) falls back to the size pair without inventing a wall thickness.
 */
export function weldProfileSummary(profile: CadWeldProfileStatus, t: Translator): string {
  if (profile.kind === 'tube') {
    const kind = t('weldment.panel.profile.kind.tube');
    const size = profile.width;
    const wall = profile.wall;
    if (typeof wall === 'number') {
      return t('weldment.panel.profile.summary.tube', { kind, size, wall });
    }
    return t('weldment.panel.profile.summary.rect', { kind, width: size, height: size });
  }
  return t('weldment.panel.profile.summary.rect', {
    kind: t('weldment.panel.profile.kind.rect'),
    width: profile.width,
    height: profile.height,
  });
}

/** `STRUCTURALMEMBER PROFILE <name>` or `null`. */
export function structuralMemberProfileCommand(name: string): string | null {
  const token = profileName(name);
  return token === null ? null : `STRUCTURALMEMBER PROFILE ${token}`;
}

/**
 * `ENDTRIM <angle>`: fixed-angle cut on the selected square members.
 *
 * The syntax layer (`rollback_argument.rs::endtrim_argument`) checks only a
 * finite positive angle; `app_weldment/end_trim.rs` owns the 1..=60 degree
 * bound and refuses anything else with `weldment.trim_angle`. The builder
 * therefore leaves the range to the host so its refusal is shown verbatim.
 */
export function endTrimCommand(angle: string | number): string | null {
  const parsed = typeof angle === 'number' ? angle : Number(angle);
  if (!Number.isFinite(parsed) || parsed <= 0) return null;
  return `ENDTRIM ${parsed}`;
}

// `WELDSYMBOL <kind> <length> <angle>` is shared with the Drawing Symbols
// panel; the single builder and kind list live in the drawing symbol helpers.
export { weldSymbolCommand } from '../drawing/symbols.ts';

// `WELDCUTLISTEXPORT <path.csv>` is shared with the Drawing Tables panel; the
// single path grammar and builder live in the drawing table helpers. The
// mechanical Weldment panel reuses them instead of duplicating the `.csv` rule.
export {
  weldCutListExportCommand,
  weldCutListExportPathValid,
} from '../drawing/tables.ts';
