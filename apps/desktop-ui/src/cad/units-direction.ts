// Direction Control dialog model (pure data, no React/DOM).
//
// AutoCAD's UNITS > Direction... opens the separate Direction Control dialog
// with the four compass base angles plus Other + Angle. The host command stays
// the existing typed `UNITS ANGLE DIRECTION <preset|other X> <CW|CCW>` form:
// `angleBaseDegrees` is the real persisted field and the current `ANGDIR`
// (clockwise) sense is preserved from the document's units block.
import type { CadUnits } from './units-format.ts';
import { formatBaseDegrees } from './units-dialog.ts';
import type { UnitsDirectionPreset } from './units-dialog.ts';

export interface DirectionDraft {
  readonly preset: UnitsDirectionPreset;
  readonly degrees: string;
}

export interface DirectionPlan {
  /** The real typed command, or `null` when the draft is invalid/unchanged. */
  readonly command: string | null;
  readonly errorKey: string | null;
  readonly changed: boolean;
  /** The parsed base angle the draft selects, or `null` when invalid. */
  readonly baseDegrees: number | null;
}

export interface DirectionPresetOption {
  readonly preset: Exclude<UnitsDirectionPreset, 'other'>;
  readonly degrees: number;
}

/** The four compass presets with their official displayed degrees. */
export const BASE_ANGLE_OPTIONS: readonly DirectionPresetOption[] = Object.freeze([
  { preset: 'east', degrees: 0 },
  { preset: 'north', degrees: 90 },
  { preset: 'west', degrees: 180 },
  { preset: 'south', degrees: 270 },
]);

const PRESET_DEGREES: Readonly<Record<Exclude<UnitsDirectionPreset, 'other'>, number>> = Object.freeze({
  east: 0,
  north: 90,
  west: 180,
  south: 270,
});

const DECIMAL = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/;

/** Seed the Direction Control draft from the host's real angle base. */
export function directionDraft(units: CadUnits): DirectionDraft {
  return {
    preset: directionPresetOf(units.angleBaseDegrees),
    degrees: formatBaseDegrees(units.angleBaseDegrees),
  };
}

function directionPresetOf(degrees: number): UnitsDirectionPreset {
  const value = Object.is(degrees, -0) ? 0 : degrees;
  if (value === 0) return 'east';
  if (value === 90) return 'north';
  if (value === 180) return 'west';
  if (value === 270) return 'south';
  return 'other';
}

/** The fixed degrees of a compass preset, or `null` for Other. */
export function presetDegrees(preset: UnitsDirectionPreset): number | null {
  return preset === 'other' ? null : PRESET_DEGREES[preset];
}

/** Official two-decimal label text for a compass preset, or `null` for Other. */
export function presetDegreesLabel(preset: UnitsDirectionPreset): string | null {
  const degrees = presetDegrees(preset);
  return degrees === null ? null : degrees.toFixed(2);
}

/** The editable degrees text a preset selects (Other keeps its typed text). */
export function draftDegreesText(
  draft: DirectionDraft,
  patchPreset: UnitsDirectionPreset,
): string {
  if (patchPreset === 'other') return draft.degrees;
  return formatBaseDegrees(PRESET_DEGREES[patchPreset]);
}

/** Local validation key for the Direction Control draft, or `null`. */
export function directionDraftErrorKey(draft: DirectionDraft): string | null {
  if (draft.preset !== 'other') return null;
  const text = draft.degrees.trim();
  if (!DECIMAL.test(text)) return 'units_direction.error.angle';
  return Number.isFinite(Number(text)) ? null : 'units_direction.error.angle';
}

/** The real base angle in degrees the draft selects, or `null` when invalid. */
export function directionBaseDegrees(draft: DirectionDraft): number | null {
  if (directionDraftErrorKey(draft) !== null) return null;
  if (draft.preset === 'other') return Number(draft.degrees.trim());
  return PRESET_DEGREES[draft.preset];
}

/** The normalized degrees text handed back to the parent dialog draft. */
export function directionDegreesText(draft: DirectionDraft): string | null {
  const base = directionBaseDegrees(draft);
  return base === null ? null : formatBaseDegrees(base);
}

/**
 * Derive the real typed command for the changed base angle. The direction
 * command always carries the current clockwise sense so a base-angle write
 * never silently flips the angle direction.
 */
export function directionPlan(units: CadUnits, draft: DirectionDraft): DirectionPlan {
  const errorKey = directionDraftErrorKey(draft);
  if (errorKey !== null) {
    return { command: null, errorKey, changed: false, baseDegrees: null };
  }
  const baseDegrees = directionBaseDegrees(draft) as number;
  if (baseDegrees === units.angleBaseDegrees) {
    return { command: null, errorKey: null, changed: false, baseDegrees };
  }
  const direction = draft.preset === 'other'
    ? `other ${draft.degrees.trim()}`
    : draft.preset;
  const clockwise = units.angleClockwise ? 'CW' : 'CCW';
  return {
    command: `UNITS ANGLE DIRECTION ${direction} ${clockwise}`,
    errorKey: null,
    changed: true,
    baseDegrees,
  };
}
