// Split out of `dimension-style.ts` (piece 3) to keep both files within the 500-line gate.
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
export { CONTROL, DIM_STYLE_BOOLEAN_DEFAULTS, DIM_STYLE_NUMERIC_DEFAULTS, FIT_OPTION_VALUES, NUMBER, dimStyleZeroSuppressionCode, hasCompleteUsage };
