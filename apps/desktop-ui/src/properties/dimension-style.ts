// Dimension Style Manager model (pure data, no React/DOM).
//
// AutoCAD's bare DIMSTYLE opens the Dimension Style Manager; the argument forms
// (SET/NEW/RENAME/DELETE/MODIFY) are the real host writes this build already
// owns. The dialog reads the stored `cad_status.dimStyles[]` projection and
// builds those commands; the host remains the authority for names, ranges,
// in-use protection and the non-retroactive snapshot rule.
import type { CadDimStyleStatus, CadStatus } from '../cad/cad-status.ts';

export type DimStyleField =
  | 'textHeight' | 'arrowSize' | 'scale' | 'decimals'
  | 'extOffset' | 'extBeyond' | 'textGap' | 'rounding'
  | 'centerMark' | 'linearFactor'
  | 'textVertical' | 'postfix' | 'textStyleName'
  | 'suppressExt1' | 'suppressExt2' | 'suppressDim1' | 'suppressDim2';

export interface DimStyleFieldSpec {
  readonly key: DimStyleField;
  /** The host's DIMSTYLE variable name. */
  readonly variable: string;
  /** Validation family mirrored locally for friendly errors. */
  readonly kind: 'positive' | 'nonNegative' | 'integer' | 'finite' | 'nonzero';
}

/** The common variables shown in the compact modify form, in form order. */
export const DIM_STYLE_FIELDS: readonly DimStyleFieldSpec[] = Object.freeze([
  Object.freeze({ key: 'textHeight', variable: 'DIMTXT', kind: 'positive' }),
  Object.freeze({ key: 'arrowSize', variable: 'DIMASZ', kind: 'positive' }),
  Object.freeze({ key: 'scale', variable: 'DIMSCALE', kind: 'positive' }),
  Object.freeze({ key: 'decimals', variable: 'DIMDEC', kind: 'integer' }),
  Object.freeze({ key: 'extOffset', variable: 'DIMEXO', kind: 'nonNegative' }),
  Object.freeze({ key: 'extBeyond', variable: 'DIMEXE', kind: 'nonNegative' }),
  Object.freeze({ key: 'textGap', variable: 'DIMGAP', kind: 'nonNegative' }),
  Object.freeze({ key: 'rounding', variable: 'DIMRND', kind: 'nonNegative' }),
  Object.freeze({ key: 'centerMark', variable: 'DIMCEN', kind: 'finite' }),
  Object.freeze({ key: 'linearFactor', variable: 'DIMLFAC', kind: 'nonzero' }),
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
]);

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
    textVertical: String(style.textVertical ?? 1),
    postfix: style.postfix ?? '',
    textStyleName: style.textStyleName ?? '',
    suppressExt1: String(style.suppressExt1 === true),
    suppressExt2: String(style.suppressExt2 === true),
    suppressDim1: String(style.suppressDim1 === true),
    suppressDim2: String(style.suppressDim2 === true),
  };
}

/** Local validation key for one field, or `null` when well formed. */
export function dimStyleFieldErrorKey(field: DimStyleField, raw: unknown): string | null {
  const rawText = String(raw ?? '');
  if (field === 'postfix') {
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
      if (number < 0 || number > 8) return 'dim_style.error.decimals_range';
      return null;
    }
    if (spec.kind === 'positive' && number <= 0) return 'dim_style.error.positive';
    if (spec.kind === 'nonNegative' && number < 0) return 'dim_style.error.nonnegative';
    if (spec.kind === 'nonzero' && number === 0) return 'dim_style.error.nonzero';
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
  if (field === 'suppressExt1' || field === 'suppressExt2'
    || field === 'suppressDim1' || field === 'suppressDim2') {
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
  const assignments: Array<readonly [string, string]> = [];
  for (const spec of DIM_STYLE_FIELDS) {
    const raw = String(draft[spec.key] ?? '').trim();
    const errorKey = dimStyleFieldErrorKey(spec.key, raw);
    if (errorKey !== null) return { assignments: [], errorKey, changed: false };
    const parsed = Number(raw);
    if (parsed === style[spec.key]) continue;
    assignments.push([spec.variable, raw]);
  }
  const vertical = String(draft.textVertical ?? '').trim();
  const verticalError = dimStyleFieldErrorKey('textVertical', vertical);
  if (verticalError !== null) return { assignments: [], errorKey: verticalError, changed: false };
  if (Number(vertical) !== (style.textVertical ?? 1)) assignments.push(['DIMTAD', vertical]);

  const postfix = String(draft.postfix ?? '');
  const postfixError = dimStyleFieldErrorKey('postfix', postfix);
  if (postfixError !== null) return { assignments: [], errorKey: postfixError, changed: false };
  if (postfix !== (style.postfix ?? '')) {
    assignments.push(['DIMPOST', postfix.length === 0 ? '""' : dimStyleQuotedToken(postfix)]);
  }

  const textStyle = String(draft.textStyleName ?? '').trim();
  const textStyleError = dimStyleFieldErrorKey('textStyleName', textStyle);
  if (textStyleError !== null) return { assignments: [], errorKey: textStyleError, changed: false };
  if (textStyle !== (style.textStyleName ?? '')) {
    assignments.push(['DIMTXSTY', dimStyleQuotedToken(textStyle)]);
  }

  for (const spec of DIM_STYLE_BOOLEAN_FIELDS) {
    const raw = String(draft[spec.key] ?? '').trim();
    const errorKey = dimStyleFieldErrorKey(spec.key, raw);
    if (errorKey !== null) return { assignments: [], errorKey, changed: false };
    const desired = raw === 'true';
    const current = style[spec.key as 'suppressExt1' | 'suppressExt2' | 'suppressDim1' | 'suppressDim2'] === true;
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
