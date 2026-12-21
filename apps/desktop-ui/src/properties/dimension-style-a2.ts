// DimStyle Batch A2 (`.ymodel` minor 73): Alternate Units + Tolerances.
//
// The 16 Batch A2 controls are stored-only in this build: the host stores and
// round-trips them through the DIMSTYLE table and DXF/DWG, but the synthesized
// dimension display does not consume them yet. Pure data/helpers: no React/DOM.
import type { CadDimStyleStatus } from '../cad/cad-status.ts';
import type { DimStyleDraft, DimStyleField, DimStyleFieldSpec } from './dimension-style.ts';

/** The 16 stored-only Batch A2 fields. */
export type DimStyleA2Field =
  | 'displayAlternateUnits' | 'altUnitFormat' | 'altDecimals' | 'altMultiplier'
  | 'altRound' | 'altPost' | 'altZeroSuppression'
  | 'toleranceGenerate' | 'toleranceLimits' | 'toleranceDecimals'
  | 'toleranceUpper' | 'toleranceLower' | 'toleranceVertical' | 'toleranceZeroSuppression'
  | 'altToleranceDecimals' | 'altToleranceZeroSuppression';

/** Every Batch A2 stored field in layout order. */
export const DIM_STYLE_A2_FIELDS: readonly DimStyleA2Field[] = Object.freeze([
  'displayAlternateUnits', 'altUnitFormat', 'altDecimals', 'altMultiplier',
  'altRound', 'altPost', 'altZeroSuppression',
  'toleranceGenerate', 'toleranceLimits', 'toleranceDecimals',
  'toleranceUpper', 'toleranceLower', 'toleranceVertical', 'toleranceZeroSuppression',
  'altToleranceDecimals', 'altToleranceZeroSuppression',
]);

/** The numeric Batch A2 field specs (validation families and ranges). */
const a2Spec = (spec: DimStyleFieldSpec): DimStyleFieldSpec => Object.freeze(spec);

export const DIM_STYLE_A2_NUMERIC_FIELDS: readonly DimStyleFieldSpec[] = Object.freeze([
  a2Spec({ key: 'altUnitFormat', variable: 'DIMALTU', kind: 'integer', min: 1, max: 8, rangeKey: 'dim_style.error.integer_range' }),
  a2Spec({ key: 'altDecimals', variable: 'DIMALTD', kind: 'integer', min: 0, max: 8, rangeKey: 'dim_style.error.integer_range' }),
  a2Spec({ key: 'altMultiplier', variable: 'DIMALTF', kind: 'positive' }),
  a2Spec({ key: 'altRound', variable: 'DIMALTRND', kind: 'nonNegative' }),
  a2Spec({ key: 'altZeroSuppression', variable: 'DIMALTZ', kind: 'integer', min: 0, max: 15, rangeKey: 'dim_style.error.integer_range' }),
  a2Spec({ key: 'toleranceDecimals', variable: 'DIMTDEC', kind: 'integer', min: 0, max: 8, rangeKey: 'dim_style.error.integer_range' }),
  a2Spec({ key: 'toleranceUpper', variable: 'DIMTP', kind: 'finite' }),
  a2Spec({ key: 'toleranceLower', variable: 'DIMTM', kind: 'finite' }),
  a2Spec({ key: 'toleranceVertical', variable: 'DIMTOLJ', kind: 'integer', min: 0, max: 2, rangeKey: 'dim_style.error.integer_range' }),
  a2Spec({ key: 'toleranceZeroSuppression', variable: 'DIMTZIN', kind: 'integer', min: 0, max: 15, rangeKey: 'dim_style.error.integer_range' }),
  a2Spec({ key: 'altToleranceDecimals', variable: 'DIMALTTD', kind: 'integer', min: 0, max: 8, rangeKey: 'dim_style.error.integer_range' }),
  a2Spec({ key: 'altToleranceZeroSuppression', variable: 'DIMALTTZ', kind: 'integer', min: 0, max: 15, rangeKey: 'dim_style.error.integer_range' }),
]);

/** The boolean Batch A2 fields. */
export const DIM_STYLE_A2_BOOLEAN_FIELDS: readonly {
  readonly key: DimStyleA2Field;
  readonly variable: string;
}[] = Object.freeze([
  Object.freeze({ key: 'displayAlternateUnits', variable: 'DIMALT' }),
  Object.freeze({ key: 'toleranceGenerate', variable: 'DIMTOL' }),
  Object.freeze({ key: 'toleranceLimits', variable: 'DIMLIM' }),
]);

/** The host variable name for each Batch A2 field. */
export const DIM_STYLE_A2_FIELD_VARIABLES: Readonly<Record<DimStyleA2Field, string>> = Object.freeze({
  displayAlternateUnits: 'DIMALT',
  altUnitFormat: 'DIMALTU',
  altDecimals: 'DIMALTD',
  altMultiplier: 'DIMALTF',
  altRound: 'DIMALTRND',
  altPost: 'DIMAPOST',
  altZeroSuppression: 'DIMALTZ',
  toleranceGenerate: 'DIMTOL',
  toleranceLimits: 'DIMLIM',
  toleranceDecimals: 'DIMTDEC',
  toleranceUpper: 'DIMTP',
  toleranceLower: 'DIMTM',
  toleranceVertical: 'DIMTOLJ',
  toleranceZeroSuppression: 'DIMTZIN',
  altToleranceDecimals: 'DIMALTTD',
  altToleranceZeroSuppression: 'DIMALTTZ',
});

/** Pinned metric defaults for the numeric Batch A2 fields. */
export const DIM_STYLE_A2_NUMERIC_DEFAULTS: Readonly<Record<string, number>> = Object.freeze({
  altUnitFormat: 2,
  altDecimals: 3,
  altMultiplier: 0.0394,
  altRound: 0,
  altZeroSuppression: 0,
  toleranceDecimals: 2,
  toleranceUpper: 0,
  toleranceLower: 0,
  toleranceVertical: 1,
  toleranceZeroSuppression: 8,
  altToleranceDecimals: 3,
  altToleranceZeroSuppression: 0,
});

/** Pinned defaults for the boolean Batch A2 fields. */
export const DIM_STYLE_A2_BOOLEAN_DEFAULTS: Readonly<Record<string, boolean>> = Object.freeze({
  displayAlternateUnits: false,
  toleranceGenerate: false,
  toleranceLimits: false,
});

/** The editable draft strings for the Batch A2 fields of one style row. */
export function dimStyleA2DraftValues(style: CadDimStyleStatus): Record<DimStyleA2Field, string> {
  return {
    displayAlternateUnits: String(style.displayAlternateUnits ?? DIM_STYLE_A2_BOOLEAN_DEFAULTS.displayAlternateUnits),
    altUnitFormat: String(style.altUnitFormat ?? DIM_STYLE_A2_NUMERIC_DEFAULTS.altUnitFormat),
    altDecimals: String(style.altDecimals ?? DIM_STYLE_A2_NUMERIC_DEFAULTS.altDecimals),
    altMultiplier: String(style.altMultiplier ?? DIM_STYLE_A2_NUMERIC_DEFAULTS.altMultiplier),
    altRound: String(style.altRound ?? DIM_STYLE_A2_NUMERIC_DEFAULTS.altRound),
    altPost: String(style.altPost ?? ''),
    altZeroSuppression: String(style.altZeroSuppression ?? DIM_STYLE_A2_NUMERIC_DEFAULTS.altZeroSuppression),
    toleranceGenerate: String(style.toleranceGenerate ?? DIM_STYLE_A2_BOOLEAN_DEFAULTS.toleranceGenerate),
    toleranceLimits: String(style.toleranceLimits ?? DIM_STYLE_A2_BOOLEAN_DEFAULTS.toleranceLimits),
    toleranceDecimals: String(style.toleranceDecimals ?? DIM_STYLE_A2_NUMERIC_DEFAULTS.toleranceDecimals),
    toleranceUpper: String(style.toleranceUpper ?? DIM_STYLE_A2_NUMERIC_DEFAULTS.toleranceUpper),
    toleranceLower: String(style.toleranceLower ?? DIM_STYLE_A2_NUMERIC_DEFAULTS.toleranceLower),
    toleranceVertical: String(style.toleranceVertical ?? DIM_STYLE_A2_NUMERIC_DEFAULTS.toleranceVertical),
    toleranceZeroSuppression: String(style.toleranceZeroSuppression ?? DIM_STYLE_A2_NUMERIC_DEFAULTS.toleranceZeroSuppression),
    altToleranceDecimals: String(style.altToleranceDecimals ?? DIM_STYLE_A2_NUMERIC_DEFAULTS.altToleranceDecimals),
    altToleranceZeroSuppression: String(style.altToleranceZeroSuppression ?? DIM_STYLE_A2_NUMERIC_DEFAULTS.altToleranceZeroSuppression),
  };
}

/** `DIMALTU` choices (`1..=8`): the official alternate unit formats. */
export const DIM_STYLE_ALT_UNIT_FORMAT_OPTIONS: readonly {
  readonly value: string;
  readonly labelKey: string;
}[] = Object.freeze([
  Object.freeze({ value: '1', labelKey: 'dim_style.alt_unit.1' }),
  Object.freeze({ value: '2', labelKey: 'dim_style.alt_unit.2' }),
  Object.freeze({ value: '3', labelKey: 'dim_style.alt_unit.3' }),
  Object.freeze({ value: '4', labelKey: 'dim_style.alt_unit.4' }),
  Object.freeze({ value: '5', labelKey: 'dim_style.alt_unit.5' }),
  Object.freeze({ value: '6', labelKey: 'dim_style.alt_unit.6' }),
  Object.freeze({ value: '7', labelKey: 'dim_style.alt_unit.7' }),
  Object.freeze({ value: '8', labelKey: 'dim_style.alt_unit.8' }),
]);

/** `DIMTOLJ` choices (`0` bottom, `1` middle, `2` top). */
export const DIM_STYLE_TOLERANCE_VERTICAL_OPTIONS: readonly {
  readonly value: string;
  readonly labelKey: string;
}[] = Object.freeze([
  Object.freeze({ value: '0', labelKey: 'dim_style.tolerance_vertical.bottom' }),
  Object.freeze({ value: '1', labelKey: 'dim_style.tolerance_vertical.middle' }),
  Object.freeze({ value: '2', labelKey: 'dim_style.tolerance_vertical.top' }),
]);

/** Derived official Tolerances `Method` state. */
export type DimStyleToleranceMethod =
  | 'none' | 'symmetrical' | 'deviation' | 'limits' | 'basic' | 'custom';

/** `Method` choices in official order. */
export const DIM_STYLE_TOLERANCE_METHOD_OPTIONS: readonly {
  readonly value: Exclude<DimStyleToleranceMethod, 'custom'>;
  readonly labelKey: string;
}[] = Object.freeze([
  Object.freeze({ value: 'none', labelKey: 'dim_style.tolerance_method.none' }),
  Object.freeze({ value: 'symmetrical', labelKey: 'dim_style.tolerance_method.symmetrical' }),
  Object.freeze({ value: 'deviation', labelKey: 'dim_style.tolerance_method.deviation' }),
  Object.freeze({ value: 'limits', labelKey: 'dim_style.tolerance_method.limits' }),
  Object.freeze({ value: 'basic', labelKey: 'dim_style.tolerance_method.basic' }),
]);

function draftNumber(raw: unknown): number | null {
  const text = String(raw ?? '').trim();
  if (!/^[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?$/.test(text)) return null;
  const value = Number(text);
  return Number.isFinite(value) ? value : null;
}

/**
 * Derive the official Tolerances `Method` from the stored variables:
 * None = tol 0/lim 0 + non-negative gap; Symmetrical = tol 1/lim 0 with equal
 * upper/lower; Deviation = tol 1/lim 0 with distinct values; Limits = lim 1;
 * Basic = tol 0/lim 0 with negative gap (the text-frame flag). A pair with
 * both flags set is outside the five named methods (`custom`).
 */
export function dimStyleToleranceMethod(draft: DimStyleDraft): DimStyleToleranceMethod {
  const tol = draft.toleranceGenerate === 'true';
  const lim = draft.toleranceLimits === 'true';
  if (tol && lim) return 'custom';
  if (lim) return 'limits';
  if (tol) {
    const upper = draftNumber(draft.toleranceUpper);
    const lower = draftNumber(draft.toleranceLower);
    if (upper === null || lower === null) return 'custom';
    return upper === lower ? 'symmetrical' : 'deviation';
  }
  const gap = draftNumber(draft.textGap);
  if (gap !== null && gap < 0) return 'basic';
  return 'none';
}

/** Apply one official Tolerances `Method` choice to the stored variables. */
export function dimStyleApplyToleranceMethod(
  draft: DimStyleDraft,
  method: Exclude<DimStyleToleranceMethod, 'custom'>,
): DimStyleDraft {
  const gap = draftNumber(draft.textGap);
  const magnitude = gap !== null && gap !== 0 ? Math.abs(gap) : 0.625;
  if (method === 'basic') {
    const negative = gap !== null && gap < 0 ? gap : -magnitude;
    return { ...draft, toleranceGenerate: 'false', toleranceLimits: 'false', textGap: String(negative) };
  }
  const cleared = gap !== null && gap < 0 ? { textGap: String(Math.abs(gap)) } : {};
  if (method === 'none') {
    return { ...draft, ...cleared, toleranceGenerate: 'false', toleranceLimits: 'false' };
  }
  if (method === 'limits') {
    return { ...draft, ...cleared, toleranceGenerate: 'false', toleranceLimits: 'true' };
  }
  if (method === 'symmetrical') {
    return {
      ...draft, ...cleared,
      toleranceGenerate: 'true', toleranceLimits: 'false', toleranceLower: draft.toleranceUpper,
    };
  }
  return { ...draft, ...cleared, toleranceGenerate: 'true', toleranceLimits: 'false' };
}

/** Whether the Alternate Units group is enabled (`DIMALT` on). */
export function dimStyleAlternateUnitsEnabled(draft: DimStyleDraft): boolean {
  return draft.displayAlternateUnits === 'true';
}

/** The three shared zero-suppression bit fields of Batch A2. */
export type DimStyleA2ZeroField =
  | 'altZeroSuppression' | 'toleranceZeroSuppression' | 'altToleranceZeroSuppression';

/** The four official zero-suppression checkboxes shared by those bit fields. */
export type DimStyleA2ZeroBit = 'leading' | 'trailing' | 'zeroFeet' | 'zeroInches';

function dimStyleA2ZeroCode(draft: DimStyleDraft, field: DimStyleA2ZeroField): number {
  const text = String(draft[field] ?? '').trim();
  if (!/^[+-]?\d+$/.test(text)) return 0;
  const code = Number(text);
  return Number.isInteger(code) ? code : 0;
}

/** Read the four checkboxes from one shared bit field (same encoding as DIMZIN). */
export function dimStyleA2ZeroBits(
  draft: DimStyleDraft,
  field: DimStyleA2ZeroField,
): Readonly<Record<DimStyleA2ZeroBit, boolean>> {
  const code = dimStyleA2ZeroCode(draft, field);
  const low = code & 3;
  return Object.freeze({
    leading: (code & 4) !== 0,
    trailing: (code & 8) !== 0,
    zeroFeet: low === 0 || low === 3,
    zeroInches: low === 0 || low === 2,
  });
}

function setA2ZeroField(
  draft: DimStyleDraft,
  field: DimStyleA2ZeroField,
  value: string,
): DimStyleDraft {
  if (field === 'altZeroSuppression') return { ...draft, altZeroSuppression: value };
  if (field === 'toleranceZeroSuppression') return { ...draft, toleranceZeroSuppression: value };
  return { ...draft, altToleranceZeroSuppression: value };
}

/** Toggle one checkbox, preserving every other bit of that shared bit field. */
export function dimStyleApplyA2ZeroBit(
  draft: DimStyleDraft,
  field: DimStyleA2ZeroField,
  bit: DimStyleA2ZeroBit,
  checked: boolean,
): DimStyleDraft {
  const code = dimStyleA2ZeroCode(draft, field);
  if (bit === 'leading') {
    return setA2ZeroField(draft, field, String(checked ? code | 4 : code & ~4));
  }
  if (bit === 'trailing') {
    return setA2ZeroField(draft, field, String(checked ? code | 8 : code & ~8));
  }
  const current = dimStyleA2ZeroBits(draft, field);
  const zeroFeet = bit === 'zeroFeet' ? checked : current.zeroFeet;
  const zeroInches = bit === 'zeroInches' ? checked : current.zeroInches;
  const low = zeroFeet ? (zeroInches ? 0 : 3) : (zeroInches ? 2 : 1);
  return setA2ZeroField(draft, field, String((code & ~3) | low));
}

/** Split one stored `DIMAPOST` template around its single `<>` placeholder. */
export type DimStyleAltPostfixView =
  | { readonly kind: 'template'; readonly prefix: string; readonly suffix: string }
  | { readonly kind: 'custom'; readonly text: string };

/** Read one stored `DIMAPOST` value as a prefix/suffix template or custom text. */
export function dimStyleAltPostfixView(raw: unknown): DimStyleAltPostfixView {
  const text = String(raw ?? '');
  if (text === '') return { kind: 'template', prefix: '', suffix: '' };
  const first = text.indexOf('<>');
  if (first < 0 || text.indexOf('<>', first + 2) >= 0) return { kind: 'custom', text };
  return { kind: 'template', prefix: text.slice(0, first), suffix: text.slice(first + 2) };
}

/** Compose the stored `DIMAPOST` template from a prefix and suffix. */
export function dimStyleAltPostfixCompose(prefix: string, suffix: string): string {
  return `${prefix}<>${suffix}`;
}

/** Edit the prefix of a parseable `DIMAPOST` template; custom text is untouched. */
export function dimStyleApplyAltPostfixPrefix(draft: DimStyleDraft, prefix: string): DimStyleDraft {
  const view = dimStyleAltPostfixView(draft.altPost);
  if (view.kind !== 'template') return draft;
  return { ...draft, altPost: dimStyleAltPostfixCompose(prefix, view.suffix) };
}

/** Edit the suffix of a parseable `DIMAPOST` template; custom text is untouched. */
export function dimStyleApplyAltPostfixSuffix(draft: DimStyleDraft, suffix: string): DimStyleDraft {
  const view = dimStyleAltPostfixView(draft.altPost);
  if (view.kind !== 'template') return draft;
  return { ...draft, altPost: dimStyleAltPostfixCompose(view.prefix, suffix) };
}

/** Why a field or group is disabled by another stored value. */
export type DimStyleDisabledReason =
  | 'altOff' | 'toleranceNoValue' | 'toleranceLower' | 'toleranceVertical';

/** Whether a disabled rule applies to the current draft (before the busy flag). */
export function dimStyleDisabledBy(reason: DimStyleDisabledReason, draft: DimStyleDraft): boolean {
  if (reason === 'altOff') return !dimStyleAlternateUnitsEnabled(draft);
  const method = dimStyleToleranceMethod(draft);
  if (reason === 'toleranceNoValue') return method === 'none' || method === 'basic';
  if (reason === 'toleranceLower') {
    return method === 'none' || method === 'basic';
  }
  return method === 'none' || method === 'basic' || method === 'limits';
}

/** Whether one Batch A2 field is a select with fixed options. */
export function dimStyleA2FieldIsSelect(field: DimStyleField): boolean {
  return field === 'altUnitFormat' || field === 'toleranceVertical';
}
