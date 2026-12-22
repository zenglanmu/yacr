// Dimension Style Manager model (pure data, no React/DOM).
//
// The bare DIMSTYLE selector opens the Dimension Style Manager; the argument
// forms (SET/NEW/RENAME/DELETE/MODIFY) are the real host writes this build
// already owns. The dialog reads the stored `cad_status.dimStyles[]` projection and
// builds those commands; the host remains the authority for names, ranges,
// in-use protection and the non-retroactive snapshot rule.
import type { CadDimStyleStatus, CadStatus } from '../cad/cad-status.ts';
import {
  DIM_STYLE_A2_BOOLEAN_DEFAULTS,
  DIM_STYLE_A2_BOOLEAN_FIELDS,
  DIM_STYLE_A2_FIELD_VARIABLES,
  DIM_STYLE_A2_FIELDS,
  DIM_STYLE_A2_NUMERIC_DEFAULTS,
  DIM_STYLE_A2_NUMERIC_FIELDS,
  dimStyleA2DraftValues,
  dimStyleA2FieldIsSelect,
} from './dimension-style-a2.ts';
import type { DimStyleA2Field } from './dimension-style-a2.ts';
import {
  DIM_STYLE_A3_BOOLEAN_DEFAULTS,
  DIM_STYLE_A3_BOOLEAN_FIELDS,
  DIM_STYLE_A3_FIELD_VARIABLES,
  DIM_STYLE_A3_FIELDS,
  DIM_STYLE_A3_NUMERIC_DEFAULTS,
  DIM_STYLE_A3_NUMERIC_FIELDS,
  DIM_STYLE_A3_SELECT_FIELDS,
  dimStyleA3DraftError,
  dimStyleA3DraftValues,
  dimStyleA3FieldErrorKey,
  dimStyleA3FieldKind,
  dimStyleA3TextPlan,
  resolveDimStyleStatus,
} from './dimension-style-a3.ts';
import type { DimStyleA3Field } from './dimension-style-a3.ts';

export type DimStyleField =
  | 'textHeight' | 'arrowSize' | 'scale' | 'decimals'
  | 'extOffset' | 'extBeyond' | 'textGap' | 'rounding'
  | 'centerMark' | 'linearFactor'
  | 'textVerticalPosition' | 'zeroSuppression' | 'linearUnitFormat' | 'decimalSeparator'
  | 'textJustification' | 'textFit' | 'dimLineColor' | 'extLineColor' | 'textColor'
  | 'dimLineExtension' | 'dimLineIncrement'
  | 'textVertical' | 'postfix' | 'textStyleName'
  | 'suppressExt1' | 'suppressExt2' | 'suppressDim1' | 'suppressDim2'
  | 'textInsideHorizontal' | 'textOutsideHorizontal' | 'textInsideExtensions'
  | 'textOutsideFlowLine' | 'continueMode'
  | 'dimLineLinetype' | 'dimLineLineweight' | 'extLineLineweight' | 'textFractionScale'
  | 'fractionFormat' | 'arcLengthSymbol' | 'arrowBlock1' | 'arrowBlock2' | 'leaderArrowBlock'
  | 'fixedLengthExt' | 'fixedLengthExtLength' | 'radiusJogAngle'
  | 'textFill' | 'textFillColor' | 'textDirection'
  | 'suppressOutsideArrows' | 'textMove' | 'placeTextManually'
  | 'angularUnitFormat' | 'angularDecimals' | 'angularZeroSuppression'
  | DimStyleA2Field | DimStyleA3Field;

export interface DimStyleFieldSpec {
  readonly key: DimStyleField;
  /** The host's DIMSTYLE variable name. */
  readonly variable: string;
  /** Validation family mirrored locally for friendly errors. */
  readonly kind: 'positive' | 'nonNegative' | 'integer' | 'finite' | 'nonzero' | 'range';
  /** Optional integer bounds (inclusive) for `integer` fields. */
  readonly min?: number;
  readonly max?: number;
  /** Catalog error key for an out-of-range integer. */
  readonly rangeKey?: string;
}

/** The common variables shown in the compact modify form, in form order. */
export const DIM_STYLE_FIELDS: readonly DimStyleFieldSpec[] = Object.freeze([
  Object.freeze({ key: 'textHeight', variable: 'DIMTXT', kind: 'positive' }),
  Object.freeze({ key: 'arrowSize', variable: 'DIMASZ', kind: 'positive' }),
  // `DIMSCALE 0` is the scale-to-layout value; negative scales stay refused.
  Object.freeze({ key: 'scale', variable: 'DIMSCALE', kind: 'nonNegative' }),
  Object.freeze({ key: 'decimals', variable: 'DIMDEC', kind: 'integer' }),
  Object.freeze({ key: 'extOffset', variable: 'DIMEXO', kind: 'nonNegative' }),
  Object.freeze({ key: 'extBeyond', variable: 'DIMEXE', kind: 'nonNegative' }),
  // Negative DIMGAP is the official "draw frame around text" flag, so the
  // local grammar admits any finite number and keeps the sign.
  Object.freeze({ key: 'textGap', variable: 'DIMGAP', kind: 'finite' }),
  Object.freeze({ key: 'rounding', variable: 'DIMRND', kind: 'nonNegative' }),
  Object.freeze({ key: 'centerMark', variable: 'DIMCEN', kind: 'finite' }),
  Object.freeze({ key: 'linearFactor', variable: 'DIMLFAC', kind: 'nonzero' }),
  Object.freeze({ key: 'textVerticalPosition', variable: 'DIMTVP', kind: 'finite' }),
  Object.freeze({ key: 'zeroSuppression', variable: 'DIMZIN', kind: 'integer', min: -32768, max: 32767, rangeKey: 'dim_style.error.integer_range' }),
  Object.freeze({ key: 'linearUnitFormat', variable: 'DIMLUNIT', kind: 'integer', min: -32768, max: 32767, rangeKey: 'dim_style.error.integer_range' }),
  Object.freeze({ key: 'decimalSeparator', variable: 'DIMDSEP', kind: 'integer', min: -32768, max: 32767, rangeKey: 'dim_style.error.integer_range' }),
  Object.freeze({ key: 'textJustification', variable: 'DIMJUST', kind: 'integer', min: -32768, max: 32767, rangeKey: 'dim_style.error.integer_range' }),
  Object.freeze({ key: 'textFit', variable: 'DIMATFIT', kind: 'integer', min: -32768, max: 32767, rangeKey: 'dim_style.error.integer_range' }),
  Object.freeze({ key: 'dimLineColor', variable: 'DIMCLRD', kind: 'integer', min: -32768, max: 32767, rangeKey: 'dim_style.error.integer_range' }),
  Object.freeze({ key: 'extLineColor', variable: 'DIMCLRE', kind: 'integer', min: -32768, max: 32767, rangeKey: 'dim_style.error.integer_range' }),
  Object.freeze({ key: 'textColor', variable: 'DIMCLRT', kind: 'integer', min: -32768, max: 32767, rangeKey: 'dim_style.error.integer_range' }),
  Object.freeze({ key: 'dimLineExtension', variable: 'DIMDLE', kind: 'nonNegative' }),
  Object.freeze({ key: 'dimLineIncrement', variable: 'DIMDLI', kind: 'positive' }),
  Object.freeze({ key: 'textFractionScale', variable: 'DIMTFAC', kind: 'positive' }),
  Object.freeze({ key: 'fractionFormat', variable: 'DIMFRAC', kind: 'integer', min: 0, max: 4, rangeKey: 'dim_style.error.integer_range' }),
  Object.freeze({ key: 'arcLengthSymbol', variable: 'DIMARCSYM', kind: 'integer', min: 0, max: 2, rangeKey: 'dim_style.error.integer_range' }),
  // Batch A1 numeric controls (stored-only, minor 71).
  Object.freeze({ key: 'fixedLengthExtLength', variable: 'DIMFXL', kind: 'positive' }),
  Object.freeze({ key: 'radiusJogAngle', variable: 'DIMJOGANG', kind: 'range', min: 5, max: 90, rangeKey: 'dim_style.error.radius_jog_angle_range' }),
  Object.freeze({ key: 'textFill', variable: 'DIMTFILL', kind: 'integer', min: 0, max: 2, rangeKey: 'dim_style.error.integer_range' }),
  Object.freeze({ key: 'textFillColor', variable: 'DIMTFILLCLR', kind: 'integer', min: 0, max: 256, rangeKey: 'dim_style.error.integer_range' }),
  Object.freeze({ key: 'textMove', variable: 'DIMTMOVE', kind: 'integer', min: 0, max: 2, rangeKey: 'dim_style.error.integer_range' }),
  Object.freeze({ key: 'angularUnitFormat', variable: 'DIMAUNIT', kind: 'integer', min: 0, max: 3, rangeKey: 'dim_style.error.integer_range' }),
  Object.freeze({ key: 'angularDecimals', variable: 'DIMADEC', kind: 'integer', min: -1, max: 8, rangeKey: 'dim_style.error.integer_range' }),
  Object.freeze({ key: 'angularZeroSuppression', variable: 'DIMAZIN', kind: 'integer', min: 0, max: 3, rangeKey: 'dim_style.error.integer_range' }),
  // Batch A2 numeric controls (stored-only, minor 73).
  ...DIM_STYLE_A2_NUMERIC_FIELDS,
  // Batch A3 numeric controls (stored-only, minor 75).
  ...DIM_STYLE_A3_NUMERIC_FIELDS,
]);

/** The vertical text-position choices (`DIMTAD` 0..4). */
export const DIM_STYLE_TEXT_VERTICAL_OPTIONS: readonly string[] = Object.freeze(['0', '1', '2', '3', '4']);

/** The four suppression switches (`ON`/`OFF` in the host grammar). */
export const DIM_STYLE_BOOLEAN_FIELDS: readonly {
  readonly key: DimStyleField;
  readonly variable: string;
}[] = Object.freeze([
  Object.freeze({ key: 'suppressExt1', variable: 'DIMSE1' }),
  Object.freeze({ key: 'suppressExt2', variable: 'DIMSE2' }),
  Object.freeze({ key: 'suppressDim1', variable: 'DIMSD1' }),
  Object.freeze({ key: 'suppressDim2', variable: 'DIMSD2' }),
  Object.freeze({ key: 'textInsideHorizontal', variable: 'DIMTIH' }),
  Object.freeze({ key: 'textOutsideHorizontal', variable: 'DIMTOH' }),
  Object.freeze({ key: 'textInsideExtensions', variable: 'DIMTIX' }),
  Object.freeze({ key: 'textOutsideFlowLine', variable: 'DIMTOFL' }),
  Object.freeze({ key: 'continueMode', variable: 'DIMCONTINUEMODE' }),
  // Batch A1 boolean controls (stored-only, minor 71).
  Object.freeze({ key: 'fixedLengthExt', variable: 'DIMFXLON' }),
  Object.freeze({ key: 'textDirection', variable: 'DIMTXTDIRECTION' }),
  Object.freeze({ key: 'suppressOutsideArrows', variable: 'DIMSOXD' }),
  Object.freeze({ key: 'placeTextManually', variable: 'DIMUPT' }),
  // Batch A2 boolean controls (stored-only, minor 73).
  ...DIM_STYLE_A2_BOOLEAN_FIELDS,
  // Batch A3 boolean controls (stored-only, minor 75).
  ...DIM_STYLE_A3_BOOLEAN_FIELDS,
]);

/**
 * The fields whose value is a name/token chosen from a drawing list rather than
 * typed. `emptyAllowed` marks the arrow-block fields, where the empty name means
 * the built-in arrow.
 */
export interface DimStyleSelectFieldSpec {
  readonly key: DimStyleField;
  readonly variable: string;
  readonly emptyAllowed: boolean;
  /** The value an older host that omits the field resolves to. */
  readonly defaultValue: string;
}

export const DIM_STYLE_SELECT_FIELDS: readonly DimStyleSelectFieldSpec[] = Object.freeze([
  Object.freeze({ key: 'dimLineLinetype', variable: 'DIMLTYPE', emptyAllowed: false, defaultValue: 'ByBlock' }),
  Object.freeze({ key: 'dimLineLineweight', variable: 'DIMLWD', emptyAllowed: false, defaultValue: 'ByBlock' }),
  Object.freeze({ key: 'extLineLineweight', variable: 'DIMLWE', emptyAllowed: false, defaultValue: 'ByBlock' }),
  Object.freeze({ key: 'arrowBlock1', variable: 'DIMBLK1', emptyAllowed: true, defaultValue: '' }),
  Object.freeze({ key: 'arrowBlock2', variable: 'DIMBLK2', emptyAllowed: true, defaultValue: '' }),
  Object.freeze({ key: 'leaderArrowBlock', variable: 'DIMLDRBLK', emptyAllowed: true, defaultValue: '' }),
  // Batch A3 extension-line linetype selects (stored-only, minor 75).
  ...DIM_STYLE_A3_SELECT_FIELDS,
]);

/** The documented `DIMFRAC` choices (`0..=2`; 3/4 are stored but unlabeled). */
export const DIM_STYLE_FRACTION_FORMAT_OPTIONS: readonly {
  readonly value: string;
  readonly labelKey: string;
}[] = Object.freeze([
  Object.freeze({ value: '0', labelKey: 'dim_style.fraction_format.horizontal' }),
  Object.freeze({ value: '1', labelKey: 'dim_style.fraction_format.diagonal' }),
  Object.freeze({ value: '2', labelKey: 'dim_style.fraction_format.not_stacked' }),
]);

/** The documented `DIMARCSYM` choices (`0..=2`). */
export const DIM_STYLE_ARC_LENGTH_SYMBOL_OPTIONS: readonly {
  readonly value: string;
  readonly labelKey: string;
}[] = Object.freeze([
  Object.freeze({ value: '0', labelKey: 'dim_style.arc_length.preceding' }),
  Object.freeze({ value: '1', labelKey: 'dim_style.arc_length.above' }),
  Object.freeze({ value: '2', labelKey: 'dim_style.arc_length.none' }),
]);

/**
 * Every stored field, in the historical model order, followed by the extended
 * fields, the Batch A1 fields, the Batch A2 fields and the Batch A3 fields in
 * layout order.
 */
export const DIM_STYLE_ALL_FIELDS: readonly DimStyleField[] = Object.freeze([
  'textHeight', 'arrowSize', 'scale', 'decimals',
  'extOffset', 'extBeyond', 'textGap', 'rounding',
  'centerMark', 'linearFactor',
  'textVerticalPosition', 'zeroSuppression', 'linearUnitFormat', 'decimalSeparator',
  'textJustification', 'textFit', 'dimLineColor', 'extLineColor', 'textColor',
  'dimLineExtension', 'dimLineIncrement',
  'textVertical', 'postfix', 'textStyleName',
  'suppressExt1', 'suppressExt2', 'suppressDim1', 'suppressDim2',
  'textInsideHorizontal', 'textOutsideHorizontal', 'textInsideExtensions',
  'textOutsideFlowLine', 'continueMode',
  'dimLineLinetype', 'dimLineLineweight', 'extLineLineweight', 'textFractionScale',
  'fractionFormat', 'arcLengthSymbol', 'arrowBlock1', 'arrowBlock2', 'leaderArrowBlock',
  'fixedLengthExt', 'fixedLengthExtLength', 'radiusJogAngle',
  'textFill', 'textFillColor', 'textDirection',
  'suppressOutsideArrows', 'textMove', 'placeTextManually',
  'angularUnitFormat', 'angularDecimals', 'angularZeroSuppression',
  ...DIM_STYLE_A2_FIELDS,
  ...DIM_STYLE_A3_FIELDS,
]);

/** The host variable name for each stored field (used by Compare and labels). */
export const DIM_STYLE_FIELD_VARIABLES: Readonly<Record<DimStyleField, string>> = Object.freeze({
  textHeight: 'DIMTXT',
  arrowSize: 'DIMASZ',
  scale: 'DIMSCALE',
  decimals: 'DIMDEC',
  extOffset: 'DIMEXO',
  extBeyond: 'DIMEXE',
  textGap: 'DIMGAP',
  rounding: 'DIMRND',
  centerMark: 'DIMCEN',
  linearFactor: 'DIMLFAC',
  textVerticalPosition: 'DIMTVP',
  zeroSuppression: 'DIMZIN',
  linearUnitFormat: 'DIMLUNIT',
  decimalSeparator: 'DIMDSEP',
  textJustification: 'DIMJUST',
  textFit: 'DIMATFIT',
  dimLineColor: 'DIMCLRD',
  extLineColor: 'DIMCLRE',
  textColor: 'DIMCLRT',
  dimLineExtension: 'DIMDLE',
  dimLineIncrement: 'DIMDLI',
  dimLineLinetype: 'DIMLTYPE',
  dimLineLineweight: 'DIMLWD',
  extLineLineweight: 'DIMLWE',
  textFractionScale: 'DIMTFAC',
  fractionFormat: 'DIMFRAC',
  arcLengthSymbol: 'DIMARCSYM',
  arrowBlock1: 'DIMBLK1',
  arrowBlock2: 'DIMBLK2',
  leaderArrowBlock: 'DIMLDRBLK',
  textVertical: 'DIMTAD',
  postfix: 'DIMPOST',
  textStyleName: 'DIMTXSTY',
  suppressExt1: 'DIMSE1',
  suppressExt2: 'DIMSE2',
  suppressDim1: 'DIMSD1',
  suppressDim2: 'DIMSD2',
  textInsideHorizontal: 'DIMTIH',
  textOutsideHorizontal: 'DIMTOH',
  textInsideExtensions: 'DIMTIX',
  textOutsideFlowLine: 'DIMTOFL',
  continueMode: 'DIMCONTINUEMODE',
  fixedLengthExt: 'DIMFXLON',
  fixedLengthExtLength: 'DIMFXL',
  radiusJogAngle: 'DIMJOGANG',
  textFill: 'DIMTFILL',
  textFillColor: 'DIMTFILLCLR',
  textDirection: 'DIMTXTDIRECTION',
  suppressOutsideArrows: 'DIMSOXD',
  textMove: 'DIMTMOVE',
  placeTextManually: 'DIMUPT',
  angularUnitFormat: 'DIMAUNIT',
  angularDecimals: 'DIMADEC',
  angularZeroSuppression: 'DIMAZIN',
  ...DIM_STYLE_A2_FIELD_VARIABLES,
  ...DIM_STYLE_A3_FIELD_VARIABLES,
});

/** The read-only rows shown in the manager-style `Preview of:` summary. */
export const DIM_STYLE_PREVIEW_FIELDS: readonly DimStyleField[] = Object.freeze([
  'textHeight', 'arrowSize', 'scale', 'decimals', 'textStyleName',
]);

/** The official linear unit-format choices (`DIMLUNIT` 1..5). */
export const DIM_STYLE_UNIT_FORMAT_OPTIONS: readonly string[] = Object.freeze(['1', '2', '3', '4', '5']);

/** Catalog key for one stored field's label. */
export function dimStyleFieldLabelKey(field: DimStyleField): string {
  return `dim_style.field.${field}`;
}

/** Catalog key for one stored field's Compare description. */
export function dimStyleFieldDescriptionKey(field: DimStyleField): string {
  return `dim_style.desc.${field}`;
}

/** Control family for one stored field. */
export function dimStyleFieldKind(field: DimStyleField): 'number' | 'boolean' | 'text' | 'select' {
  const a3Kind = dimStyleA3FieldKind(field);
  if (a3Kind !== null) return a3Kind;
  if (field === 'textVertical' || field === 'textStyleName' || field === 'angularUnitFormat') return 'select';
  if (dimStyleA2FieldIsSelect(field)) return 'select';
  if (DIM_STYLE_SELECT_FIELDS.some(spec => spec.key === field)) return 'select';
  if (field === 'postfix' || field === 'altPost') return 'text';
  if (field in DIM_STYLE_BOOLEAN_DEFAULTS) return 'boolean';
  return 'number';
}

/** Keyboard hint for a numeric/text stored field. */
export function dimStyleFieldInputMode(field: DimStyleField): 'numeric' | 'decimal' | 'text' {
  const kind = dimStyleFieldKind(field);
  if (kind === 'text' || kind === 'select') return 'text';
  const spec = DIM_STYLE_FIELDS.find(candidate => candidate.key === field);
  return spec?.kind === 'integer' ? 'numeric' : 'decimal';
}

/** Derived official `Text alignment` choice (`DIMTIH`/`DIMTOH` pair). */
export type DimStyleTextAlignment = 'horizontal' | 'aligned' | 'iso' | 'mixed';

/** Read the official three-way text alignment from the two stored switches. */
export function dimStyleTextAlignment(draft: DimStyleDraft): DimStyleTextAlignment {
  const inside = draft.textInsideHorizontal === 'true';
  const outside = draft.textOutsideHorizontal === 'true';
  if (inside && outside) return 'horizontal';
  if (!inside && !outside) return 'aligned';
  if (!inside && outside) return 'iso';
  return 'mixed';
}

/** Apply one official text-alignment choice to the two stored switches. */
export function dimStyleApplyTextAlignment(
  draft: DimStyleDraft,
  alignment: Exclude<DimStyleTextAlignment, 'mixed'>,
): DimStyleDraft {
  if (alignment === 'horizontal') return { ...draft, textInsideHorizontal: 'true', textOutsideHorizontal: 'true' };
  if (alignment === 'aligned') return { ...draft, textInsideHorizontal: 'false', textOutsideHorizontal: 'false' };
  return { ...draft, textInsideHorizontal: 'false', textOutsideHorizontal: 'true' };
}

/** Derived official `Fit options` choice (`DIMATFIT` plus `DIMTIX`). */
export type DimStyleFitOption = 'either' | 'arrows' | 'text' | 'both' | 'between' | 'custom';

const FIT_OPTION_VALUES: Readonly<Record<'either' | 'arrows' | 'text' | 'both', string>> = Object.freeze({
  either: '3',
  arrows: '1',
  text: '2',
  both: '0',
});

/** Read the official Fit-options radio state from `DIMATFIT`/`DIMTIX`. */
export function dimStyleFitOption(draft: DimStyleDraft): DimStyleFitOption {
  if (draft.textInsideExtensions === 'true') return 'between';
  if (draft.textFit === '3') return 'either';
  if (draft.textFit === '1') return 'arrows';
  if (draft.textFit === '2') return 'text';
  if (draft.textFit === '0') return 'both';
  return 'custom';
}

/** Apply one official Fit-options choice to `DIMATFIT`/`DIMTIX`. */
export function dimStyleApplyFitOption(
  draft: DimStyleDraft,
  option: Exclude<DimStyleFitOption, 'custom'>,
): DimStyleDraft {
  if (option === 'between') return { ...draft, textInsideExtensions: 'true' };
  return { ...draft, textInsideExtensions: 'false', textFit: FIT_OPTION_VALUES[option] };
}

/** Derived official `Center marks` type from the sign of `DIMCEN`. */
export type DimStyleCenterMarkKind = 'none' | 'mark' | 'line';

/** Read the center-mark kind: 0 none, positive mark, negative line. */
export function dimStyleCenterMarkKind(draft: DimStyleDraft): DimStyleCenterMarkKind {
  const value = Number(String(draft.centerMark ?? '').trim());
  if (!Number.isFinite(value) || value === 0) return 'none';
  return value < 0 ? 'line' : 'mark';
}

/** Apply a center-mark kind while preserving (or defaulting) the magnitude. */
export function dimStyleApplyCenterMarkKind(
  draft: DimStyleDraft,
  kind: DimStyleCenterMarkKind,
): DimStyleDraft {
  if (kind === 'none') return { ...draft, centerMark: '0' };
  const value = Number(String(draft.centerMark ?? '').trim());
  const magnitude = Number.isFinite(value) && value !== 0 ? Math.abs(value) : 2.5;
  return { ...draft, centerMark: String(kind === 'line' ? -magnitude : magnitude) };
}

/**
 * The four official `DIMZIN` zero-suppression checkboxes in the Primary Units
 * tab. `leading` (4) and `trailing` (8) are independent bits. The low two bits
 * (`0..=3`) are the official feet-and-inch combination: `0` suppresses zero
 * feet and zero inches, `1` includes both, `2` includes zero feet and
 * suppresses zero inches, `3` suppresses zero feet and includes zero inches.
 */
export type DimStyleZeroSuppressionBit = 'leading' | 'trailing' | 'zeroFeet' | 'zeroInches';

export const DIM_STYLE_ZERO_SUPPRESSION_OPTIONS: readonly {
  readonly bit: DimStyleZeroSuppressionBit;
  readonly labelKey: string;
}[] = Object.freeze([
  Object.freeze({ bit: 'leading', labelKey: 'dim_style.zero.leading' }),
  Object.freeze({ bit: 'trailing', labelKey: 'dim_style.zero.trailing' }),
  Object.freeze({ bit: 'zeroFeet', labelKey: 'dim_style.zero.feet' }),
  Object.freeze({ bit: 'zeroInches', labelKey: 'dim_style.zero.inches' }),
]);

function dimStyleZeroSuppressionCode(draft: DimStyleDraft): number {
  const text = String(draft.zeroSuppression ?? '').trim();
  if (!/^[+-]?\d+$/.test(text)) return 0;
  const code = Number(text);
  return Number.isInteger(code) ? code : 0;
}

/** Read the four official zero-suppression checkboxes from `DIMZIN`. */
export function dimStyleZeroSuppressionBits(
  draft: DimStyleDraft,
): Readonly<Record<DimStyleZeroSuppressionBit, boolean>> {
  const code = dimStyleZeroSuppressionCode(draft);
  const low = code & 3;
  return Object.freeze({
    leading: (code & 4) !== 0,
    trailing: (code & 8) !== 0,
    zeroFeet: low === 0 || low === 3,
    zeroInches: low === 0 || low === 2,
  });
}

/**
 * Toggle one zero-suppression checkbox, preserving every other bit (including
 * a stored bit this build does not label). The feet/inch pair is encoded as
 * the official low two-bit combination rather than two independent bits.
 */
export function dimStyleApplyZeroSuppressionBit(
  draft: DimStyleDraft,
  bit: DimStyleZeroSuppressionBit,
  checked: boolean,
): DimStyleDraft {
  const code = dimStyleZeroSuppressionCode(draft);
  if (bit === 'leading') {
    return { ...draft, zeroSuppression: String(checked ? code | 4 : code & ~4) };
  }
  if (bit === 'trailing') {
    return { ...draft, zeroSuppression: String(checked ? code | 8 : code & ~8) };
  }
  const current = dimStyleZeroSuppressionBits(draft);
  const zeroFeet = bit === 'zeroFeet' ? checked : current.zeroFeet;
  const zeroInches = bit === 'zeroInches' ? checked : current.zeroInches;
  const low = zeroFeet ? (zeroInches ? 0 : 3) : (zeroInches ? 2 : 1);
  const next = (code & ~3) | low;
  return { ...draft, zeroSuppression: String(next) };
}

/**
 * The official `DIMPOST` template split around its single `<>` measurement
 * placeholder. A stored value without exactly one placeholder is literal text
 * (the measurement is suppressed), so it stays a read-only custom value
 * instead of being squeezed into a prefix/suffix pair that would change what
 * the renderer prints.
 */
export type DimStylePostfixView =
  | { readonly kind: 'template'; readonly prefix: string; readonly suffix: string }
  | { readonly kind: 'custom'; readonly text: string };

/** Read one stored `DIMPOST` value as a prefix/suffix template or custom text. */
export function dimStylePostfixView(raw: unknown): DimStylePostfixView {
  const text = String(raw ?? '');
  if (text === '') return { kind: 'template', prefix: '', suffix: '' };
  const first = text.indexOf('<>');
  if (first < 0 || text.indexOf('<>', first + 2) >= 0) return { kind: 'custom', text };
  return { kind: 'template', prefix: text.slice(0, first), suffix: text.slice(first + 2) };
}

/** Compose the stored `DIMPOST` template from a prefix and suffix. */
export function dimStyleComposePostfix(prefix: string, suffix: string): string {
  return `${prefix}<>${suffix}`;
}

/** Edit the prefix of a parseable template; custom text is left untouched. */
export function dimStyleApplyPostfixPrefix(draft: DimStyleDraft, prefix: string): DimStyleDraft {
  const view = dimStylePostfixView(draft.postfix);
  if (view.kind !== 'template') return draft;
  return { ...draft, postfix: dimStyleComposePostfix(prefix, view.suffix) };
}

/** Edit the suffix of a parseable template; custom text is left untouched. */
export function dimStyleApplyPostfixSuffix(draft: DimStyleDraft, suffix: string): DimStyleDraft {
  const view = dimStylePostfixView(draft.postfix);
  if (view.kind !== 'template') return draft;
  return { ...draft, postfix: dimStyleComposePostfix(view.prefix, suffix) };
}

/** Whether `DIMLFAC` is negative (the official layout-only measurement flag). */
export function dimStyleLayoutOnly(draft: DimStyleDraft): boolean {
  const value = Number(String(draft.linearFactor ?? '').trim());
  return Number.isFinite(value) && value < 0;
}

/**
 * Set or clear the `DIMLFAC` layout-only flag by flipping the sign while
 * preserving the scale factor's magnitude. A zero/missing stored value uses the
 * documented default magnitude `1`.
 */
export function dimStyleApplyLayoutOnly(draft: DimStyleDraft, checked: boolean): DimStyleDraft {
  const value = Number(String(draft.linearFactor ?? '').trim());
  const magnitude = Number.isFinite(value) && value !== 0 ? Math.abs(value) : 1;
  return { ...draft, linearFactor: String(checked ? -magnitude : magnitude) };
}

/** Whether `DIMGAP` is negative (the official draw-frame-around-text flag). */
export function dimStyleTextFrame(draft: DimStyleDraft): boolean {
  const value = Number(String(draft.textGap ?? '').trim());
  return Number.isFinite(value) && value < 0;
}

/**
 * Set or clear the `DIMGAP` frame flag by flipping the sign while preserving
 * the gap magnitude. A zero stored gap uses the documented default `0.625`
 * when the frame is switched on.
 */
export function dimStyleApplyTextFrame(draft: DimStyleDraft, checked: boolean): DimStyleDraft {
  const value = Number(String(draft.textGap ?? '').trim());
  const valid = Number.isFinite(value);
  const magnitude = valid && value !== 0 ? Math.abs(value) : 0.625;
  if (!checked && valid && value >= 0) return draft;
  return { ...draft, textGap: String(checked ? -magnitude : valid && value !== 0 ? Math.abs(value) : 0) };
}

/** Manager `List:` choices. */
export type DimStyleListFilterId = 'all' | 'inUse';

export interface DimStyleListFilterSpec {
  readonly id: DimStyleListFilterId;
  readonly labelKey: string;
}

export const DIM_STYLE_LIST_FILTERS: readonly DimStyleListFilterSpec[] = Object.freeze([
  Object.freeze({ id: 'all', labelKey: 'dim_style.list.all' }),
  Object.freeze({ id: 'inUse', labelKey: 'dim_style.list.in_use' }),
]);

/** Whether one row carries a complete, consistent `inUse`/`usageCount` pair. */
function hasCompleteUsage(row: {
  readonly inUse?: boolean;
  readonly usageCount?: number;
}): boolean {
  return typeof row.inUse === 'boolean'
    && typeof row.usageCount === 'number'
    && Number.isSafeInteger(row.usageCount)
    && row.usageCount >= 0
    && row.inUse === (row.usageCount > 0);
}

/**
 * Whether the host reported real usage counts for every stored row. An older
 * host omits `inUse`/`usageCount`, so the Styles in use filter stays pending
 * rather than guessing from names or the current flag.
 */
export function dimStyleUsageCountsKnown(
  styles: readonly CadDimStyleStatus[],
): boolean {
  return styles.length > 0 && styles.every(hasCompleteUsage);
}

/** Whether a manager list filter is unavailable because the host reports no counts. */
export function dimStyleListFilterPending(
  filter: DimStyleListFilterId,
  styles: readonly CadDimStyleStatus[] = [],
): boolean {
  return filter === 'inUse' && !dimStyleUsageCountsKnown(styles);
}

/**
 * Apply the manager list filter. `inUse` lists only rows whose real host
 * usage is positive; a current or default (`Standard`) row is included only
 * when it is actually referenced. On an older host without usage counts the
 * filter stays a pending no-op and the manager keeps the option disabled.
 */
export function filterDimStyleRows(
  styles: readonly CadDimStyleStatus[],
  filter: DimStyleListFilterId,
): readonly CadDimStyleStatus[] {
  if (filter !== 'inUse') return styles;
  if (!dimStyleUsageCountsKnown(styles)) return styles;
  return styles.filter(style => style.inUse === true);
}

/** Defaults for the additive fields when an older host omits them. */
const DIM_STYLE_NUMERIC_DEFAULTS: Readonly<Record<string, number>> = Object.freeze({
  textVerticalPosition: 0,
  zeroSuppression: 8,
  linearUnitFormat: 2,
  decimalSeparator: 46,
  textJustification: 0,
  textFit: 3,
  dimLineColor: 0,
  extLineColor: 0,
  textColor: 0,
  dimLineExtension: 0,
  dimLineIncrement: 3.75,
  textFractionScale: 1,
  fractionFormat: 0,
  arcLengthSymbol: 0,
  fixedLengthExtLength: 1,
  radiusJogAngle: 45,
  textFill: 0,
  textFillColor: 0,
  textMove: 0,
  angularUnitFormat: 0,
  angularDecimals: 0,
  angularZeroSuppression: 0,
  ...DIM_STYLE_A2_NUMERIC_DEFAULTS,
  ...DIM_STYLE_A3_NUMERIC_DEFAULTS,
});

const DIM_STYLE_BOOLEAN_DEFAULTS: Readonly<Record<string, boolean>> = Object.freeze({
  suppressExt1: false,
  suppressExt2: false,
  suppressDim1: false,
  suppressDim2: false,
  textInsideHorizontal: true,
  textOutsideHorizontal: true,
  textInsideExtensions: false,
  textOutsideFlowLine: true,
  continueMode: true,
  fixedLengthExt: false,
  textDirection: false,
  suppressOutsideArrows: false,
  placeTextManually: false,
  ...DIM_STYLE_A2_BOOLEAN_DEFAULTS,
  ...DIM_STYLE_A3_BOOLEAN_DEFAULTS,
});

export type DimStyleDraft = Readonly<Record<DimStyleField, string>>;

export interface DimStyleModifyPlan {
  readonly assignments: readonly (readonly [string, string])[];
  readonly errorKey: string | null;
  readonly changed: boolean;
}

const CONTROL = /[\u0000-\u001f\u007f]/;
const NUMBER = /^[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?$/;

/** Whether typed text is the bare `DIMSTYLE` dialog selector. */
export function isDimensionStyleDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'DIMSTYLE';
}

/** The stored dimension styles, tolerating an older host's omission. */
export function dimensionStyleRows(
  status: Partial<CadStatus> | null | undefined,
): readonly CadDimStyleStatus[] {
  return Array.isArray(status?.dimStyles) ? status.dimStyles : [];
}

/** The current style row, or null when no row is flagged current. */
export function currentDimensionStyle(
  styles: readonly CadDimStyleStatus[],
): CadDimStyleStatus | null {
  return styles.find(style => style.current) ?? null;
}

/** Local validation key for a style name, or `null` when it can be sent. */
export function dimStyleNameErrorKey(
  rawName: unknown,
  existingNames: readonly string[],
  allowSame: string | null = null,
): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0) return 'dim_style.error.required';
  if (CONTROL.test(name) || name.includes('"')) return 'dim_style.error.invalid_name';
  const lower = name.toLowerCase();
  const same = allowSame === null ? null : allowSame.trim().toLowerCase();
  for (const existing of existingNames) {
    const candidate = existing.trim().toLowerCase();
    if (candidate !== lower) continue;
    if (same !== null && candidate === same) continue;
    return 'dim_style.error.duplicate';
  }
  return null;
}

/** One token for the host's quoted-token parser (names with spaces are quoted). */
export function dimStyleNameToken(rawName: unknown): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0 || CONTROL.test(name) || name.includes('"')) return null;
  return /\s/.test(name) ? `"${name}"` : name;
}

/** `DIMSTYLE SET <name>` (the host takes the rest of the line verbatim). */
export function dimStyleSetCommand(rawName: unknown): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0 || CONTROL.test(name) || name.includes('"')) return null;
  return `DIMSTYLE SET ${name}`;
}

/** `DIMSTYLE NEW <name> [<base>]`. */
export function dimStyleNewCommand(rawName: unknown, rawBase: unknown = null): string | null {
  const name = dimStyleNameToken(rawName);
  if (name === null) return null;
  if (rawBase === null || rawBase === undefined || String(rawBase).trim() === '') {
    return `DIMSTYLE NEW ${name}`;
  }
  const base = dimStyleNameToken(rawBase);
  return base === null ? null : `DIMSTYLE NEW ${name} ${base}`;
}

/** `DIMSTYLE RENAME <old> <new>`. */
export function dimStyleRenameCommand(rawOld: unknown, rawNew: unknown): string | null {
  const old = dimStyleNameToken(rawOld);
  const next = dimStyleNameToken(rawNew);
  return old === null || next === null ? null : `DIMSTYLE RENAME ${old} ${next}`;
}

/** `DIMSTYLE DELETE <name>`. */
export function dimStyleDeleteCommand(rawName: unknown): string | null {
  const name = dimStyleNameToken(rawName);
  return name === null ? null : `DIMSTYLE DELETE ${name}`;
}

/** Old is the case-insensitive `Standard` row, which the host never deletes. */
export function dimStyleIsStandard(rawName: unknown): boolean {
  return String(rawName ?? '').trim().toLowerCase() === 'standard';
}

/**
 * Why the Manager's Delete action is blocked for one row, in the host's
 * protection order (`Standard` -> current -> in-use). `null` means the client
 * has no known block; the host still refuses any remaining real rules.
 * An older host that omits `inUse` is not guessed: without a reported usage
 * count only `Standard`/current block locally.
 */
export type DimStyleDeleteBlockReason = 'standard' | 'current' | 'inUse';

export function dimStyleDeleteBlockReason(
  style: Pick<CadDimStyleStatus, 'name' | 'current' | 'inUse'> | null | undefined,
): DimStyleDeleteBlockReason | null {
  if (!style) return null;
  if (dimStyleIsStandard(style.name)) return 'standard';
  if (style.current) return 'current';
  if (style.inUse === true) return 'inUse';
  return null;
}

/** Catalog key for one Delete block reason. */
export function dimStyleDeleteReasonKey(reason: DimStyleDeleteBlockReason): string {
  if (reason === 'standard') return 'dim_style.standard_undeletable';
  if (reason === 'current') return 'dim_style.current_undeletable';
  return 'dim_style.in_use_undeletable';
}

/** The editable draft strings for one style row. */
export function dimStyleDraft(style: CadDimStyleStatus): DimStyleDraft {
  return {
    textHeight: String(style.textHeight),
    arrowSize: String(style.arrowSize),
    scale: String(style.scale),
    decimals: String(style.decimals),
    extOffset: String(style.extOffset),
    extBeyond: String(style.extBeyond),
    textGap: String(style.textGap),
    rounding: String(style.rounding),
    centerMark: String(style.centerMark),
    linearFactor: String(style.linearFactor),
    textVerticalPosition: String(style.textVerticalPosition ?? DIM_STYLE_NUMERIC_DEFAULTS.textVerticalPosition),
    zeroSuppression: String(style.zeroSuppression ?? DIM_STYLE_NUMERIC_DEFAULTS.zeroSuppression),
    linearUnitFormat: String(style.linearUnitFormat ?? DIM_STYLE_NUMERIC_DEFAULTS.linearUnitFormat),
    decimalSeparator: String(style.decimalSeparator ?? DIM_STYLE_NUMERIC_DEFAULTS.decimalSeparator),
    textJustification: String(style.textJustification ?? DIM_STYLE_NUMERIC_DEFAULTS.textJustification),
    textFit: String(style.textFit ?? DIM_STYLE_NUMERIC_DEFAULTS.textFit),
    dimLineColor: String(style.dimLineColor ?? DIM_STYLE_NUMERIC_DEFAULTS.dimLineColor),
    extLineColor: String(style.extLineColor ?? DIM_STYLE_NUMERIC_DEFAULTS.extLineColor),
    textColor: String(style.textColor ?? DIM_STYLE_NUMERIC_DEFAULTS.textColor),
    dimLineExtension: String(style.dimLineExtension ?? DIM_STYLE_NUMERIC_DEFAULTS.dimLineExtension),
    dimLineIncrement: String(style.dimLineIncrement ?? DIM_STYLE_NUMERIC_DEFAULTS.dimLineIncrement),
    textVertical: String(style.textVertical ?? 1),
    postfix: style.postfix ?? '',
    textStyleName: style.textStyleName ?? '',
    suppressExt1: String(style.suppressExt1 ?? DIM_STYLE_BOOLEAN_DEFAULTS.suppressExt1),
    suppressExt2: String(style.suppressExt2 ?? DIM_STYLE_BOOLEAN_DEFAULTS.suppressExt2),
    suppressDim1: String(style.suppressDim1 ?? DIM_STYLE_BOOLEAN_DEFAULTS.suppressDim1),
    suppressDim2: String(style.suppressDim2 ?? DIM_STYLE_BOOLEAN_DEFAULTS.suppressDim2),
    textInsideHorizontal: String(style.textInsideHorizontal ?? DIM_STYLE_BOOLEAN_DEFAULTS.textInsideHorizontal),
    textOutsideHorizontal: String(style.textOutsideHorizontal ?? DIM_STYLE_BOOLEAN_DEFAULTS.textOutsideHorizontal),
    textInsideExtensions: String(style.textInsideExtensions ?? DIM_STYLE_BOOLEAN_DEFAULTS.textInsideExtensions),
    textOutsideFlowLine: String(style.textOutsideFlowLine ?? DIM_STYLE_BOOLEAN_DEFAULTS.textOutsideFlowLine),
    continueMode: String(style.continueMode ?? DIM_STYLE_BOOLEAN_DEFAULTS.continueMode),
    dimLineLinetype: String(style.dimLineLinetype ?? 'ByBlock'),
    dimLineLineweight: String(style.dimLineLineweight ?? 'ByBlock'),
    extLineLineweight: String(style.extLineLineweight ?? 'ByBlock'),
    textFractionScale: String(style.textFractionScale ?? 1),
    fractionFormat: String(style.fractionFormat ?? 0),
    arcLengthSymbol: String(style.arcLengthSymbol ?? 0),
    arrowBlock1: String(style.arrowBlock1 ?? ''),
    arrowBlock2: String(style.arrowBlock2 ?? ''),
    leaderArrowBlock: String(style.leaderArrowBlock ?? ''),
    fixedLengthExt: String(style.fixedLengthExt ?? DIM_STYLE_BOOLEAN_DEFAULTS.fixedLengthExt),
    fixedLengthExtLength: String(style.fixedLengthExtLength ?? DIM_STYLE_NUMERIC_DEFAULTS.fixedLengthExtLength),
    radiusJogAngle: String(style.radiusJogAngle ?? DIM_STYLE_NUMERIC_DEFAULTS.radiusJogAngle),
    textFill: String(style.textFill ?? DIM_STYLE_NUMERIC_DEFAULTS.textFill),
    textFillColor: String(style.textFillColor ?? DIM_STYLE_NUMERIC_DEFAULTS.textFillColor),
    textDirection: String(style.textDirection ?? DIM_STYLE_BOOLEAN_DEFAULTS.textDirection),
    suppressOutsideArrows: String(style.suppressOutsideArrows ?? DIM_STYLE_BOOLEAN_DEFAULTS.suppressOutsideArrows),
    textMove: String(style.textMove ?? DIM_STYLE_NUMERIC_DEFAULTS.textMove),
    placeTextManually: String(style.placeTextManually ?? DIM_STYLE_BOOLEAN_DEFAULTS.placeTextManually),
    angularUnitFormat: String(style.angularUnitFormat ?? DIM_STYLE_NUMERIC_DEFAULTS.angularUnitFormat),
    angularDecimals: String(style.angularDecimals ?? DIM_STYLE_NUMERIC_DEFAULTS.angularDecimals),
    angularZeroSuppression: String(style.angularZeroSuppression ?? DIM_STYLE_NUMERIC_DEFAULTS.angularZeroSuppression),
    ...dimStyleA2DraftValues(style),
    ...dimStyleA3DraftValues(style),
  };
}

/** Local validation key for one field, or `null` when well formed. */
export function dimStyleFieldErrorKey(field: DimStyleField, raw: unknown): string | null {
  const rawText = String(raw ?? '');
  const a3Error = dimStyleA3FieldErrorKey(field, raw);
  if (a3Error !== undefined) return a3Error;
  if (field === 'postfix' || field === 'altPost') {
    return CONTROL.test(rawText) || rawText.includes('"') ? 'dim_style.error.value' : null;
  }
  const text = rawText.trim();
  const spec = DIM_STYLE_FIELDS.find(candidate => candidate.key === field);
  if (spec) {
    if (!NUMBER.test(text)) return 'dim_style.error.number';
    const number = Number(text);
    if (!Number.isFinite(number)) return 'dim_style.error.number';
    if (spec.kind === 'integer') {
      if (!/^[+-]?\d+$/.test(text) || !Number.isInteger(number)) return 'dim_style.error.integer';
      const min = spec.min ?? 0;
      const max = spec.max ?? 8;
      if (number < min || number > max) return spec.rangeKey ?? 'dim_style.error.decimals_range';
      return null;
    }
    if (spec.kind === 'positive' && number <= 0) return 'dim_style.error.positive';
    if (spec.kind === 'nonNegative' && number < 0) return 'dim_style.error.nonnegative';
    if (spec.kind === 'nonzero' && number === 0) return 'dim_style.error.nonzero';
    if (spec.kind === 'range'
      && (number < (spec.min ?? Number.NEGATIVE_INFINITY)
        || number > (spec.max ?? Number.POSITIVE_INFINITY))) {
      return spec.rangeKey ?? 'dim_style.error.integer_range';
    }
    return null;
  }
  if (field === 'textVertical') {
    if (!DIM_STYLE_TEXT_VERTICAL_OPTIONS.includes(text)) return 'dim_style.error.text_vertical_range';
    return null;
  }

  if (field === 'textStyleName') {
    if (text.length === 0 || CONTROL.test(text) || text.includes('"')) return 'dim_style.error.value';
    return null;
  }
  const select = DIM_STYLE_SELECT_FIELDS.find(spec => spec.key === field);
  if (select) {
    if (text.length === 0) return select.emptyAllowed ? null : 'dim_style.error.value';
    return CONTROL.test(text) || text.includes('"') ? 'dim_style.error.value' : null;
  }
  if (field in DIM_STYLE_BOOLEAN_DEFAULTS) {
    return text === 'true' || text === 'false' ? null : 'dim_style.error.value';
  }
  return 'dim_style.error.number';
}

function dimStyleQuotedToken(value: string): string {
  return /\s/.test(value) ? `"${value}"` : value;
}

/** The changed assignments for one style draft, or the first validation error. */
export function dimStyleModifyPlan(
  style: CadDimStyleStatus,
  draft: DimStyleDraft,
): DimStyleModifyPlan {
  const resolvedStyle = resolveDimStyleStatus(style);
  const a3DraftError = dimStyleA3DraftError(draft);
  if (a3DraftError !== null) return { assignments: [], errorKey: a3DraftError, changed: false };
  const assignments: Array<readonly [string, string]> = [];
  for (const spec of DIM_STYLE_FIELDS) {
    const raw = String(draft[spec.key] ?? '').trim();
    const errorKey = dimStyleFieldErrorKey(spec.key, raw);
    if (errorKey !== null) return { assignments: [], errorKey, changed: false };
    const parsed = Number(raw);
    const fallback = DIM_STYLE_NUMERIC_DEFAULTS[spec.key];
    const current = resolvedStyle[spec.key] ?? fallback;
    if (current !== undefined && parsed === current) continue;
    assignments.push([spec.variable, raw]);
  }
  const vertical = String(draft.textVertical ?? '').trim();
  const verticalError = dimStyleFieldErrorKey('textVertical', vertical);
  if (verticalError !== null) return { assignments: [], errorKey: verticalError, changed: false };
  if (Number(vertical) !== (resolvedStyle.textVertical ?? 1)) assignments.push(['DIMTAD', vertical]);

  // An empty stored template and `<>` print the same bare measurement. Compare
  // the normalized forms so merely opening the dialog never emits DIMPOST, and
  // an unchanged custom (no `<>`) value is preserved byte for byte.
  const postfix = String(draft.postfix ?? '');
  const storedPostfix = String(resolvedStyle.postfix ?? '');
  const normalizedPostfix = postfix === '' ? '<>' : postfix;
  const normalizedStored = storedPostfix === '' ? '<>' : storedPostfix;
  if (normalizedPostfix !== normalizedStored) {
    const postfixError = dimStyleFieldErrorKey('postfix', postfix);
    if (postfixError !== null) return { assignments: [], errorKey: postfixError, changed: false };
    assignments.push(['DIMPOST', dimStyleQuotedToken(normalizedPostfix)]);
  }

  // `DIMAPOST` is the alternate prefix/suffix template with the same empty ↔
  // `<>` normalization; an unchanged custom value is preserved byte for byte.
  const altPost = String(draft.altPost ?? '');
  const storedAltPost = String(resolvedStyle.altPost ?? '');
  const normalizedAltPost = altPost === '' ? '<>' : altPost;
  const normalizedStoredAltPost = storedAltPost === '' ? '<>' : storedAltPost;
  if (normalizedAltPost !== normalizedStoredAltPost) {
    const altPostError = dimStyleFieldErrorKey('altPost', altPost);
    if (altPostError !== null) return { assignments: [], errorKey: altPostError, changed: false };
    assignments.push(['DIMAPOST', dimStyleQuotedToken(normalizedAltPost)]);
  }

  const textStyle = String(draft.textStyleName ?? '').trim();
  const textStyleError = dimStyleFieldErrorKey('textStyleName', textStyle);
  if (textStyleError !== null) return { assignments: [], errorKey: textStyleError, changed: false };
  if (textStyle !== (resolvedStyle.textStyleName ?? '')) {
    assignments.push(['DIMTXSTY', dimStyleQuotedToken(textStyle)]);
  }

  // Name tokens chosen from a drawing list (linetype, lineweights, arrow blocks).
  for (const spec of DIM_STYLE_SELECT_FIELDS) {
    const raw = String(draft[spec.key] ?? '').trim();
    const errorKey = dimStyleFieldErrorKey(spec.key, raw);
    if (errorKey !== null) return { assignments: [], errorKey, changed: false };
    const stored = typeof resolvedStyle[spec.key] === 'string'
      ? String(resolvedStyle[spec.key])
      : spec.defaultValue;
    if (raw === stored.trim()) continue;
    assignments.push([spec.variable, raw.length === 0 ? '""' : dimStyleQuotedToken(raw)]);
  }

  const a3Text = dimStyleA3TextPlan(resolvedStyle, draft);
  if (a3Text.errorKey !== null) return { assignments: [], errorKey: a3Text.errorKey, changed: false };
  assignments.push(...a3Text.assignments);

  for (const spec of DIM_STYLE_BOOLEAN_FIELDS) {
    const raw = String(draft[spec.key] ?? '').trim();
    const errorKey = dimStyleFieldErrorKey(spec.key, raw);
    if (errorKey !== null) return { assignments: [], errorKey, changed: false };
    const desired = raw === 'true';
    const stored = resolvedStyle[spec.key as keyof CadDimStyleStatus];
    const current = typeof stored === 'boolean'
      ? stored
      : DIM_STYLE_BOOLEAN_DEFAULTS[spec.key] === true;
    if (desired === current) continue;
    assignments.push([spec.variable, desired ? 'ON' : 'OFF']);
  }
  return { assignments, errorKey: null, changed: assignments.length > 0 };
}

/** `DIMSTYLE MODIFY <name> <field> <value> ...` for a non-empty plan. */
export function dimStyleModifyCommand(
  rawName: unknown,
  assignments: readonly (readonly [string, string])[],
): string | null {
  const name = dimStyleNameToken(rawName);
  if (name === null || assignments.length === 0) return null;
  const pairs = assignments.map(([field, value]) => `${field} ${String(value).trim()}`);
  return `DIMSTYLE MODIFY ${name} ${pairs.join(' ')}`;
}
