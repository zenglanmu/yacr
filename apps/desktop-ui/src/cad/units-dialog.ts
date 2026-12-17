// Drawing Units dialog model (pure data, no React/DOM).
//
// AutoCAD's bare UNITS opens the Drawing Units dialog. This build reads the
// document's real `cad_status.units` block and edits it through the existing
// typed UNITS commands: `UNITS <unit> <precision>`, `UNITS LENGTH <format>`,
// `UNITS ANGLE <format> <precision>` and `UNITS ANGLE DIRECTION ...`. The host
// remains the authority for validation, revisions and persistence; each apply
// may publish several header revisions and records no undo step. `$INSUNITS`
// insertion scaling is not modelled and no control pretends otherwise.
import type {
  AngleFormatToken,
  CadUnits,
  LengthFormatToken,
  LengthUnitToken,
} from './units-format.ts';

export type UnitsDirectionPreset = 'east' | 'north' | 'west' | 'south' | 'other';

export interface UnitsDraft {
  readonly lengthUnit: LengthUnitToken | '';
  readonly lengthFormat: LengthFormatToken;
  readonly lengthPrecision: string;
  readonly angleFormat: AngleFormatToken;
  readonly anglePrecision: string;
  readonly directionPreset: UnitsDirectionPreset;
  readonly directionDegrees: string;
  readonly angleClockwise: boolean;
}

export interface UnitsDialogPlan {
  readonly commands: readonly string[];
  readonly errorKey: string | null;
  readonly changed: boolean;
}

export const LENGTH_UNIT_TOKENS: readonly LengthUnitToken[] = Object.freeze([
  'drawing', 'mm', 'cm', 'm', 'in', 'ft',
]);

export const LENGTH_FORMAT_TOKENS: readonly LengthFormatToken[] = Object.freeze([
  'scientific', 'decimal', 'engineering', 'architectural', 'fractional',
]);

export const ANGLE_FORMAT_TOKENS: readonly AngleFormatToken[] = Object.freeze([
  'decimal_degrees', 'degrees_minutes_seconds', 'gradians', 'radians', 'surveyors_units',
]);

export const ANGLE_FORMAT_COMMANDS: Readonly<Record<AngleFormatToken, string>> = Object.freeze({
  decimal_degrees: 'decimal',
  degrees_minutes_seconds: 'dms',
  gradians: 'gradians',
  radians: 'radians',
  surveyors_units: 'surveyors',
});

export const DIRECTION_PRESETS: readonly UnitsDirectionPreset[] = Object.freeze([
  'east', 'north', 'west', 'south', 'other',
]);

const PRESET_DEGREES: Readonly<Record<Exclude<UnitsDirectionPreset, 'other'>, number>> = Object.freeze({
  east: 0,
  north: 90,
  west: 180,
  south: 270,
});

export const PRECISION_OPTIONS: readonly number[] = Object.freeze([0, 1, 2, 3, 4, 5, 6, 7, 8]);

const DECIMAL = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/;
const PRECISION = /^\d+$/;

/** Whether typed text is the bare `UNITS` dialog selector. */
export function isUnitsDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'UNITS';
}

/** Map a stored base-angle value onto the four dialog presets or `other`. */
export function directionPresetForDegrees(degrees: number): UnitsDirectionPreset {
  const value = Object.is(degrees, -0) ? 0 : degrees;
  if (value === 0) return 'east';
  if (value === 90) return 'north';
  if (value === 180) return 'west';
  if (value === 270) return 'south';
  return 'other';
}

/** Format a base angle for the numeric input without trailing noise. */
export function formatBaseDegrees(degrees: number): string {
  if (!Number.isFinite(degrees)) return '';
  const value = Object.is(degrees, -0) ? 0 : degrees;
  return String(Number(value.toPrecision(12)));
}

/** Seed the dialog draft from the host's real units block. */
export function unitsDraft(units: CadUnits): UnitsDraft {
  return {
    lengthUnit: units.lengthUnit ?? '',
    lengthFormat: units.lengthFormat,
    lengthPrecision: String(units.lengthPrecision),
    angleFormat: units.angleFormat,
    anglePrecision: String(units.anglePrecision),
    directionPreset: directionPresetForDegrees(units.angleBaseDegrees),
    directionDegrees: formatBaseDegrees(units.angleBaseDegrees),
    angleClockwise: units.angleClockwise,
  };
}

function parsePrecision(raw: unknown): number | null {
  const text = String(raw ?? '').trim();
  if (!PRECISION.test(text)) return null;
  const value = Number(text);
  return Number.isInteger(value) && value >= 0 && value <= 8 ? value : null;
}

function parseFiniteDecimal(raw: unknown): number | null {
  const text = String(raw ?? '').trim();
  if (!DECIMAL.test(text)) return null;
  const value = Number(text);
  return Number.isFinite(value) ? value : null;
}

/** Local validation key for the draft, or `null` when every field parses. */
export function unitsDraftErrorKey(draft: UnitsDraft): string | null {
  if (parsePrecision(draft.lengthPrecision) === null
    || parsePrecision(draft.anglePrecision) === null) {
    return 'units_dialog.error.precision';
  }
  if (draft.directionPreset === 'other' && parseFiniteDecimal(draft.directionDegrees) === null) {
    return 'units_dialog.error.base_angle';
  }
  return null;
}

/**
 * Derive the real typed commands for the changed fields, in a stable order:
 * declared unit + linear precision, length format, angle format + precision,
 * then base direction + clockwise sense. An unchanged draft emits no commands.
 */
export function unitsDialogPlan(units: CadUnits, draft: UnitsDraft): UnitsDialogPlan {
  const errorKey = unitsDraftErrorKey(draft);
  if (errorKey !== null) return { commands: [], errorKey, changed: false };
  const commands: string[] = [];
  const lengthPrecision = parsePrecision(draft.lengthPrecision) as number;
  const anglePrecision = parsePrecision(draft.anglePrecision) as number;
  const currentUnit = units.lengthUnit ?? '';
  const unitChanged = draft.lengthUnit !== currentUnit;
  const precisionChanged = lengthPrecision !== units.lengthPrecision;
  if (unitChanged || precisionChanged) {
    if (draft.lengthUnit === '') {
      return { commands: [], errorKey: 'units_dialog.error.unit_required', changed: false };
    }
    commands.push(`UNITS ${draft.lengthUnit} ${lengthPrecision}`);
  }
  if (draft.lengthFormat !== units.lengthFormat) {
    commands.push(`UNITS LENGTH ${draft.lengthFormat}`);
  }
  if (draft.angleFormat !== units.angleFormat || anglePrecision !== units.anglePrecision) {
    commands.push(`UNITS ANGLE ${ANGLE_FORMAT_COMMANDS[draft.angleFormat]} ${anglePrecision}`);
  }
  const desiredBase = draft.directionPreset === 'other'
    ? (parseFiniteDecimal(draft.directionDegrees) as number)
    : PRESET_DEGREES[draft.directionPreset];
  const baseChanged = desiredBase !== units.angleBaseDegrees;
  const clockwiseChanged = draft.angleClockwise !== units.angleClockwise;
  if (baseChanged || clockwiseChanged) {
    const direction = draft.directionPreset === 'other'
      ? `other ${draft.directionDegrees.trim()}`
      : draft.directionPreset;
    commands.push(`UNITS ANGLE DIRECTION ${direction} ${draft.angleClockwise ? 'CW' : 'CCW'}`);
  }
  return { commands, errorKey: null, changed: commands.length > 0 };
}
