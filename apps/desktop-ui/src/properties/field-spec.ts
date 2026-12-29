// Split out of `dimension-style.ts` (piece 2) to keep both files within the 500-line gate.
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
