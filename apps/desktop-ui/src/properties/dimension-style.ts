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
import { DIM_STYLE_ALL_FIELDS, DIM_STYLE_ARC_LENGTH_SYMBOL_OPTIONS, DIM_STYLE_BOOLEAN_FIELDS, DIM_STYLE_FIELDS, DIM_STYLE_FIELD_VARIABLES, DIM_STYLE_FRACTION_FORMAT_OPTIONS, DIM_STYLE_PREVIEW_FIELDS, DIM_STYLE_SELECT_FIELDS, DIM_STYLE_TEXT_VERTICAL_OPTIONS, DIM_STYLE_UNIT_FORMAT_OPTIONS, dimStyleFieldDescriptionKey, dimStyleFieldLabelKey } from "./field-spec.ts";
import type { DimStyleField, DimStyleFieldSpec, DimStyleSelectFieldSpec } from "./field-spec.ts";
import { CONTROL, DIM_STYLE_BOOLEAN_DEFAULTS, DIM_STYLE_LIST_FILTERS, DIM_STYLE_NUMERIC_DEFAULTS, DIM_STYLE_ZERO_SUPPRESSION_OPTIONS, FIT_OPTION_VALUES, NUMBER, currentDimensionStyle, dimStyleApplyCenterMarkKind, dimStyleApplyFitOption, dimStyleApplyLayoutOnly, dimStyleApplyPostfixPrefix, dimStyleApplyPostfixSuffix, dimStyleApplyTextAlignment, dimStyleApplyTextFrame, dimStyleApplyZeroSuppressionBit, dimStyleCenterMarkKind, dimStyleComposePostfix, dimStyleDeleteBlockReason, dimStyleDeleteCommand, dimStyleDeleteReasonKey, dimStyleFieldInputMode, dimStyleFieldKind, dimStyleFitOption, dimStyleIsStandard, dimStyleLayoutOnly, dimStyleListFilterPending, dimStyleNameErrorKey, dimStyleNameToken, dimStyleNewCommand, dimStylePostfixView, dimStyleRenameCommand, dimStyleSetCommand, dimStyleTextAlignment, dimStyleTextFrame, dimStyleUsageCountsKnown, dimStyleZeroSuppressionBits, dimStyleZeroSuppressionCode, dimensionStyleRows, filterDimStyleRows, hasCompleteUsage, isDimensionStyleDialogCommand } from "./field-kind.ts";
import type { DimStyleCenterMarkKind, DimStyleDeleteBlockReason, DimStyleDraft, DimStyleFitOption, DimStyleListFilterId, DimStyleListFilterSpec, DimStyleModifyPlan, DimStylePostfixView, DimStyleTextAlignment, DimStyleZeroSuppressionBit } from "./field-kind.ts";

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
export { DIM_STYLE_ALL_FIELDS, DIM_STYLE_ARC_LENGTH_SYMBOL_OPTIONS, DIM_STYLE_BOOLEAN_FIELDS, DIM_STYLE_FIELDS, DIM_STYLE_FIELD_VARIABLES, DIM_STYLE_FRACTION_FORMAT_OPTIONS, DIM_STYLE_PREVIEW_FIELDS, DIM_STYLE_SELECT_FIELDS, DIM_STYLE_TEXT_VERTICAL_OPTIONS, DIM_STYLE_UNIT_FORMAT_OPTIONS, dimStyleFieldDescriptionKey, dimStyleFieldLabelKey } from "./field-spec.ts";
export type { DimStyleField, DimStyleFieldSpec, DimStyleSelectFieldSpec } from "./field-spec.ts";
export { DIM_STYLE_LIST_FILTERS, DIM_STYLE_ZERO_SUPPRESSION_OPTIONS, currentDimensionStyle, dimStyleApplyCenterMarkKind, dimStyleApplyFitOption, dimStyleApplyLayoutOnly, dimStyleApplyPostfixPrefix, dimStyleApplyPostfixSuffix, dimStyleApplyTextAlignment, dimStyleApplyTextFrame, dimStyleApplyZeroSuppressionBit, dimStyleCenterMarkKind, dimStyleComposePostfix, dimStyleDeleteBlockReason, dimStyleDeleteCommand, dimStyleDeleteReasonKey, dimStyleFieldInputMode, dimStyleFieldKind, dimStyleFitOption, dimStyleIsStandard, dimStyleLayoutOnly, dimStyleListFilterPending, dimStyleNameErrorKey, dimStyleNameToken, dimStyleNewCommand, dimStylePostfixView, dimStyleRenameCommand, dimStyleSetCommand, dimStyleTextAlignment, dimStyleTextFrame, dimStyleUsageCountsKnown, dimStyleZeroSuppressionBits, dimensionStyleRows, filterDimStyleRows, isDimensionStyleDialogCommand } from "./field-kind.ts";
export type { DimStyleCenterMarkKind, DimStyleDeleteBlockReason, DimStyleDraft, DimStyleFitOption, DimStyleListFilterId, DimStyleListFilterSpec, DimStyleModifyPlan, DimStylePostfixView, DimStyleTextAlignment, DimStyleZeroSuppressionBit } from "./field-kind.ts";
