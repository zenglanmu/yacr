// Drawing Units Sample Output derivation (pure data, no React/DOM).
//
// The official Drawing Units dialog previews two sample readouts: a length
// sample in the current linear format/precision and an angle sample in the
// current angular format/precision/base/direction. Everything here is derived
// from the live draft through the same `units-format.ts` formatters the status
// bar and command echo use, so the preview can never disagree with them.
import { formatAngle, formatLength } from './units-format.ts';
import type { UnitsFormat } from './units-format.ts';
import { unitsDraftErrorKey } from './units-dialog.ts';
import type { UnitsDraft } from './units-dialog.ts';

export interface UnitsSampleOutput {
  /** False when the draft has invalid precision/Other-angle input. */
  readonly valid: boolean;
  /** The derived length sample line, or `null` when the draft is invalid. */
  readonly lengthText: string | null;
  /** The derived angle sample, or `null` when the draft is invalid. */
  readonly angleText: string | null;
}

/** The three spacings the official length sample shows. */
export const SAMPLE_LENGTHS: readonly number[] = Object.freeze([1.5, 2, 0]);

/** The measured angle the angle sample formats. */
export const SAMPLE_ANGLE_DEGREES = 45;

const PRESET_DEGREES: Readonly<Record<string, number>> = Object.freeze({
  east: 0,
  north: 90,
  west: 180,
  south: 270,
});

/** The formatter configuration the draft would write, or `null` when invalid. */
export function sampleUnitsFormat(draft: UnitsDraft): UnitsFormat | null {
  if (unitsDraftErrorKey(draft) !== null) return null;
  const baseDegrees = draft.directionPreset === 'other'
    ? Number(draft.directionDegrees.trim())
    : PRESET_DEGREES[draft.directionPreset];
  if (!Number.isFinite(baseDegrees)) return null;
  return {
    lengthFormat: draft.lengthFormat,
    lengthPrecision: Number(draft.lengthPrecision),
    angleFormat: draft.angleFormat,
    anglePrecision: Number(draft.anglePrecision),
    angleBaseDegrees: baseDegrees,
    angleClockwise: draft.angleClockwise,
  };
}

/** Derive both real sample lines from the current draft. */
export function unitsSampleOutput(draft: UnitsDraft): UnitsSampleOutput {
  const format = sampleUnitsFormat(draft);
  if (format === null) return { valid: false, lengthText: null, angleText: null };
  const lengths = SAMPLE_LENGTHS
    .map(value => formatLength(value, format))
    .filter((text): text is string => text !== null);
  const angle = formatAngle(SAMPLE_ANGLE_DEGREES, format);
  return {
    valid: lengths.length === SAMPLE_LENGTHS.length && angle !== null,
    lengthText: lengths.length === SAMPLE_LENGTHS.length ? lengths.join(', ') : null,
    angleText: angle,
  };
}
