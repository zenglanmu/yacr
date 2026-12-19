// Strict validation for the polar-tracking blocks of `cad_status`
// (`polar`: the six session tokens; `polarTracking`: the live tracking vector).
//
// Split out of `cad-status-parse.ts` for the code-size gate. The rules are the
// frozen Rust wire contract: the dialog paints a checkbox, a select and a list
// from `polar`, and the near-cursor overlay prints the angle and distance from
// `polarTracking`, so a malformed block is a contract violation rather than a
// value to coerce into a guessed default.

/** The polar token block (`cad_status.polar`), or `null`/absent when omitted. */
export interface RawPolarSettings {
  readonly autosnap: number;
  readonly incrementDegrees: number;
  readonly additionalAngles: readonly number[];
  readonly mode: number;
  readonly distance: number;
  readonly snapType: number;
}

/** The live tracking vector (`cad_status.polarTracking`), or absent. */
export interface RawPolarTracking {
  readonly angleDegrees: number;
  readonly distance: number;
}

/** The largest accepted `AUTOSNAP` bitcode (`1|2|4|8|16|32`). */
const AUTOSNAP_MAX = 63;
/** The largest accepted `POLARMODE` bitcode (`1|2|4|8`). */
const POLARMODE_MAX = 15;
/** The documented `POLARADDANG` entry cap. */
const POLAR_ADDITIONAL_MAX = 10;

function isRecord(value: unknown): value is Record<string, unknown> {
  return Boolean(value) && typeof value === 'object' && !Array.isArray(value);
}

function isBoundedInteger(value: unknown, max: number): boolean {
  return typeof value === 'number' && Number.isInteger(value) && value >= 0 && value <= max;
}

/**
 * Validate the optional polar blocks of one status payload.
 *
 * Throws `CAD_STATUS_INVALID` for a malformed block; an absent block (an older
 * host) is accepted and the readers then apply the documented defaults.
 */
export function parsePolarBlocks(status: Record<string, unknown>): void {
  if (status.polar !== undefined) {
    const polar = status.polar;
    if (!isRecord(polar)) throw Error('CAD_STATUS_INVALID');
    const record = polar as unknown as Record<string, unknown>;
    const angles = record.additionalAngles;
    if (!isBoundedInteger(record.autosnap, AUTOSNAP_MAX)
      || typeof record.incrementDegrees !== 'number'
      || !Number.isFinite(record.incrementDegrees)
      || record.incrementDegrees <= 0 || record.incrementDegrees >= 360
      || !Array.isArray(angles)
      || angles.length > POLAR_ADDITIONAL_MAX
      || !angles.every(angle => typeof angle === 'number'
        && Number.isFinite(angle) && angle >= 0 && angle < 360)
      || !isBoundedInteger(record.mode, POLARMODE_MAX)
      || typeof record.distance !== 'number'
      || !Number.isFinite(record.distance) || record.distance < 0
      || (record.snapType !== 0 && record.snapType !== 1)) {
      throw Error('CAD_STATUS_INVALID');
    }
  }
  if (status.polarTracking !== undefined && status.polarTracking !== null) {
    const hint = status.polarTracking;
    if (!isRecord(hint)) throw Error('CAD_STATUS_INVALID');
    const angle = hint.angleDegrees;
    const distance = hint.distance;
    if (typeof angle !== 'number' || !Number.isFinite(angle) || angle < 0 || angle >= 360
      || typeof distance !== 'number' || !Number.isFinite(distance) || distance < 0) {
      throw Error('CAD_STATUS_INVALID');
    }
  }
}
