// Polar tracking (F10) model: the six session tokens, the two bitcodes and the
// live tracking vector.
//
// Everything here is a **projection** of `cad_status`, exactly like the ORTHO /
// SNAP chips: the host stores the tokens and echoes them after every write, and
// no value is mirrored locally. The tokens are
//
//   * `AUTOSNAP` — the bitcode F10/F11 flip: bit `8` polar tracking, bit `16`
//     object snap tracking (stored, not implemented by this host);
//   * `POLARANG` — the increment angle (`90` initially);
//   * `POLARADDANG` — the additional angles (empty initially; they only take part
//     while `POLARMODE` bit `4` is set);
//   * `POLARMODE` — bit `1` measure from the last segment, bit `4` use the
//     additional angles (bits `2`/`8` belong to object snap tracking);
//   * `POLARDIST` — the PolarSnap distance (`0` = use the `SNAPUNIT` spacing);
//   * `SNAPTYPE` — `0` grid snap, `1` PolarSnap.
//
// A host that predates the block omits it, and the readers below apply the same
// documented initial values the session starts with. That is a documented
// default, never a guess about a value the host reported.
import type { CadPolarSettings, CadPolarTracking, CadStatus } from './cad-status-shape.ts';

/** `AUTOSNAP` bit `8`: polar tracking (F10). */
export const AUTOSNAP_POLAR_TRACKING = 8;

/** `AUTOSNAP` bit `16`: object snap tracking (F11, stored but not implemented). */
export const AUTOSNAP_OBJECT_SNAP_TRACKING = 16;

/** `POLARMODE` bit `1`: measure polar angles from the last segment. */
export const POLARMODE_RELATIVE_TO_LAST_SEGMENT = 1;

/** `POLARMODE` bit `4`: the additional angles take part in tracking. */
export const POLARMODE_ADDITIONAL_ANGLES = 4;

/** The documented `AUTOSNAP` initial value (`63`: every modelled bit on). */
export const DEFAULT_AUTOSNAP = 63;

/** The documented `POLARANG` initial value in degrees. */
export const DEFAULT_POLAR_INCREMENT = 90;

/** `SNAPTYPE = 0`: grid snap. */
export const SNAP_TYPE_GRID = 0;

/** `SNAPTYPE = 1`: PolarSnap. */
export const SNAP_TYPE_POLAR = 1;

/**
 * Whether Grid snap greys out the Polar distance field.
 *
 * Grid snap (`SNAPTYPE = 0`) owns no polar spacing, so the field is disabled
 * while the polar tokens are known. An older host that omits the polar block
 * never guesses this linkage: the caller already disables the field because the
 * value is unknown.
 */
export function polarDistanceLockedByGridSnap(polarKnown: boolean, snapType: number): boolean {
  return polarKnown && snapType === SNAP_TYPE_GRID;
}

/** The largest accepted `POLARADDANG` list length. */
export const MAX_POLAR_ADDITIONAL_ANGLES = 10;

/**
 * The increment angles the Drafting Settings list offers, in the documented
 * order. `POLARANG` accepts any value in `(0, 360)`, so a stored value outside
 * this set is shown as its own option (`polarIncrementOptions`).
 */
export const POLAR_ANGLE_PRESETS: readonly number[] = Object.freeze([
  5, 10, 15, 18, 22.5, 30, 45, 90,
]);

/** The documented initial settings, for a payload without the block. */
const DEFAULT_POLAR_SETTINGS: CadPolarSettings = Object.freeze({
  autosnap: DEFAULT_AUTOSNAP,
  incrementDegrees: DEFAULT_POLAR_INCREMENT,
  additionalAngles: Object.freeze([]) as readonly number[],
  mode: 0,
  distance: 0,
  snapType: SNAP_TYPE_GRID,
});

function isFiniteNumber(value: unknown): value is number {
  return typeof value === 'number' && Number.isFinite(value);
}

/** The polar token block the chrome reads, or the documented defaults. */
export function statusPolarSettings(
  status: Partial<CadStatus> | null | undefined,
): CadPolarSettings {
  const block = status?.polar;
  if (!block) return DEFAULT_POLAR_SETTINGS;
  return block;
}

/** Whether polar tracking is on (`AUTOSNAP` bit `8`). */
export function statusPolarTrackingOn(
  status: Partial<CadStatus> | null | undefined,
): boolean {
  return (statusPolarSettings(status).autosnap & AUTOSNAP_POLAR_TRACKING) !== 0;
}

/** Whether the additional angles take part in tracking (`POLARMODE` bit `4`). */
export function statusPolarAdditionalOn(
  status: Partial<CadStatus> | null | undefined,
): boolean {
  return (statusPolarSettings(status).mode & POLARMODE_ADDITIONAL_ANGLES) !== 0;
}

/** Whether polar angles are measured from the last segment (`POLARMODE` bit `1`). */
export function statusPolarRelative(
  status: Partial<CadStatus> | null | undefined,
): boolean {
  return (statusPolarSettings(status).mode & POLARMODE_RELATIVE_TO_LAST_SEGMENT) !== 0;
}

/**
 * The `SETVAR AUTOSNAP` line that sets polar tracking to `enabled`.
 *
 * The write carries the **whole** mask, so every other `AUTOSNAP` bit the host
 * reported (the marker/tooltip/magnet and object-snap-tracking bits) is preserved
 * verbatim. The host applies the `ORTHO` exclusion itself: turning the polar bit
 * on clears `ORTHO` in the same write.
 */
export function polarTrackingCommand(
  status: Partial<CadStatus> | null | undefined,
  enabled: boolean,
): string {
  const current = statusPolarSettings(status).autosnap;
  const mask = enabled
    ? (current | AUTOSNAP_POLAR_TRACKING)
    : (current & ~AUTOSNAP_POLAR_TRACKING);
  return `SETVAR AUTOSNAP ${mask}`;
}

/** The `SETVAR POLARANG <value>` line for one increment. */
export function polarIncrementCommand(degrees: number): string {
  return `SETVAR POLARANG ${degrees}`;
}

/**
 * The `SETVAR POLARADDANG <list>` line for one angle list.
 *
 * An empty list is written as `""`: a bare `SETVAR POLARADDANG` is the report form,
 * so the empty value needs its explicit spelling (the host accepts exactly this
 * token for "clear the additional angles").
 */
export function polarAdditionalCommand(angles: readonly number[]): string {
  return angles.length === 0 ? 'SETVAR POLARADDANG ""' : `SETVAR POLARADDANG ${angles.join(';')}`;
}

/** The `SETVAR POLARMODE <mask>` line that writes one `POLARMODE` bit. */
export function polarModeCommand(mode: number, bit: number, enabled: boolean): string {
  const mask = enabled ? (mode | bit) : (mode & ~bit);
  return `SETVAR POLARMODE ${mask}`;
}

/** The `SETVAR POLARDIST <value>` line for one PolarSnap distance. */
export function polarDistanceCommand(distance: number): string {
  return `SETVAR POLARDIST ${distance}`;
}

/** The `SETVAR SNAPTYPE <0|1>` line for one snap style. */
export function snapTypeCommand(snapType: number): string {
  return `SETVAR SNAPTYPE ${snapType}`;
}

/**
 * The increment list to render: the eight documented presets plus, when the
 * stored increment is outside them, that value as its own option. The stored
 * value is never replaced by a "nearest" preset, so the select shows what the host
 * actually tracks.
 */
export function polarIncrementOptions(current: number): readonly number[] {
  if (!isFiniteNumber(current) || POLAR_ANGLE_PRESETS.includes(current)) {
    return POLAR_ANGLE_PRESETS;
  }
  return Object.freeze([...POLAR_ANGLE_PRESETS, current].sort((a, b) => a - b));
}

/**
 * Parse one angle typed into the Drafting Settings additional-angle field.
 *
 * The grammar is the host's `POLARADDANG` entry grammar: one plain unsigned
 * decimal (`digits[.digits]`) in `[0, 360)`. A sign, exponent, `360` or larger, or
 * anything non-numeric is refused locally so the dialog can show the reason
 * before an IPC round trip; the host re-validates.
 */
export function parsePolarAngle(text: string): number | null {
  const trimmed = text.trim();
  if (!/^\d+(?:\.\d+)?$/.test(trimmed)) return null;
  const value = Number(trimmed);
  if (!Number.isFinite(value) || value < 0 || value >= 360) return null;
  return value;
}

/**
 * Parse one `POLARDIST` value typed into the Drafting Settings field.
 *
 * The grammar is the host's: one plain unsigned decimal (`digits[.digits]`),
 * finite and `>= 0` (`0` means "use the SNAPUNIT spacing"). A sign, exponent or
 * fraction-only token is refused locally so the dialog can show the reason before
 * an IPC round trip; the host re-validates.
 */
export function parsePolarDistance(text: string): number | null {
  const trimmed = text.trim();
  if (!/^\d+(?:\.\d+)?$/.test(trimmed)) return null;
  const value = Number(trimmed);
  return Number.isFinite(value) && value >= 0 ? value : null;
}

/** The additional-angle list as the dialog shows it (`45; 135`), or `''`. */
export function polarAdditionalText(angles: readonly number[]): string {
  return angles.map(angle => String(angle)).join('; ');
}

/**
 * The live tracking vector, formatted for the near-cursor hint, or `null`.
 *
 * An absent block is "nothing acquired" — never a fabricated angle. The text is
 * `<distance> < <angle>°`, the documented tracking-tooltip shape; the caller
 * supplies the translated label so no copy lives here.
 */
export interface PolarTrackingView {
  readonly angleDegrees: number;
  readonly distance: number;
  /** The distance/angle readout, e.g. `10.0000 < 45°`. */
  readonly text: string;
}

/** The distance precision of the tracking readout (four decimals). */
const POLAR_DISTANCE_PRECISION = 4;

export function polarTrackingView(
  status: Partial<CadStatus> | null | undefined,
): PolarTrackingView | null {
  const hint: CadPolarTracking | null | undefined = status?.polarTracking;
  if (!hint) return null;
  if (!isFiniteNumber(hint.angleDegrees) || !isFiniteNumber(hint.distance)) return null;
  return {
    angleDegrees: hint.angleDegrees,
    distance: hint.distance,
    text: `${hint.distance.toFixed(POLAR_DISTANCE_PRECISION)} < ${formatPolarAngle(hint.angleDegrees)}°`,
  };
}

/** An angle rounded for display: `45`, `22.5`, `0`. */
export function formatPolarAngle(degrees: number): string {
  const rounded = Math.round(degrees * 1e6) / 1e6;
  return String(rounded);
}
