// Multileader Style Manager model (pure data, no React/DOM).
//
// AutoCAD's bare MLEADERSTYLE opens the Multileader Style Manager; the typed
// table forms (`?`, SET, NEW, RENAME, DELETE, MODIFY) are the real host writes.
// This module owns the dialog draft, local validation and command builders; the
// host remains the authority for names, ranges, Standard protection and the
// non-retroactive snapshot rule.
import type { CadMLeaderStyleStatus, CadStatus } from '../cad/cad-status.ts';

export type MLeaderStyleNumericField =
  | 'textHeight' | 'arrowheadSize' | 'landingGap' | 'doglegLength' | 'leftAttachment';
export type MLeaderStyleSelectField = 'pathType' | 'contentType' | 'textAngleType';
export type MLeaderStyleField = MLeaderStyleNumericField | MLeaderStyleSelectField | 'textStyleName';

export interface MLeaderStyleNumericSpec {
  readonly key: MLeaderStyleNumericField;
  /** The host's MLEADERSTYLE variable name. */
  readonly variable: string;
  readonly kind: 'positive' | 'nonNegative' | 'integer';
  readonly max?: number;
}

export const MLEADER_STYLE_NUMERIC_FIELDS: readonly MLeaderStyleNumericSpec[] = Object.freeze([
  Object.freeze({ key: 'textHeight', variable: 'TEXT_HEIGHT', kind: 'positive' }),
  Object.freeze({ key: 'arrowheadSize', variable: 'ARROWHEAD_SIZE', kind: 'positive' }),
  Object.freeze({ key: 'landingGap', variable: 'LANDING_GAP', kind: 'nonNegative' }),
  Object.freeze({ key: 'doglegLength', variable: 'DOGLEG_LENGTH', kind: 'nonNegative' }),
  Object.freeze({ key: 'leftAttachment', variable: 'LEFT_ATTACHMENT', kind: 'integer', max: 10 }),
]);

export const MLEADER_PATH_TYPES: readonly string[] = Object.freeze(['INVISIBLE', 'STRAIGHT', 'SPLINE']);
export const MLEADER_CONTENT_TYPES: readonly string[] = Object.freeze(['0', '1', '2', '3']);
export const MLEADER_TEXT_ANGLES: readonly string[] = Object.freeze(['PARALLEL', 'HORIZONTAL', 'OPTIMIZED']);

export const MLEADER_STYLE_SELECT_FIELDS: readonly {
  readonly key: MLeaderStyleSelectField;
  readonly variable: string;
  readonly options: readonly string[];
}[] = Object.freeze([
  Object.freeze({ key: 'pathType', variable: 'PATH_TYPE', options: MLEADER_PATH_TYPES }),
  Object.freeze({ key: 'contentType', variable: 'CONTENT_TYPE', options: MLEADER_CONTENT_TYPES }),
  Object.freeze({ key: 'textAngleType', variable: 'TEXT_ANGLE_TYPE', options: MLEADER_TEXT_ANGLES }),
]);

export const MLEADER_STYLE_FIELDS: readonly MLeaderStyleField[] = Object.freeze([
  'textHeight', 'arrowheadSize', 'landingGap', 'doglegLength',
  'pathType', 'contentType', 'leftAttachment', 'textAngleType', 'textStyleName',
]);

export type MLeaderStyleDraft = Readonly<Record<MLeaderStyleField, string>>;

/** The four official Manager buttons, in their official top-to-bottom order. */
export const MLEADER_STYLE_MANAGER_ACTIONS = Object.freeze([
  Object.freeze({ id: 'setCurrent', labelKey: 'mleader_style.set_current' }),
  Object.freeze({ id: 'new', labelKey: 'mleader_style.new' }),
  Object.freeze({ id: 'modify', labelKey: 'mleader_style.modify' }),
  Object.freeze({ id: 'delete', labelKey: 'mleader_style.delete' }),
]);

/** Manager `List:` filters. */
export type MLeaderStyleListFilterId = 'all' | 'inUse';

export interface MLeaderStyleListFilterSpec {
  readonly id: MLeaderStyleListFilterId;
  readonly labelKey: string;
  /** Catalog key explaining why the filter is pending on an older host. */
  readonly pendingKey: string | null;
}

export const MLEADER_STYLE_LIST_FILTERS: readonly MLeaderStyleListFilterSpec[] =
  Object.freeze([
    Object.freeze({
      id: 'all',
      labelKey: 'mleader_style.list_all',
      pendingKey: null,
    }),
    Object.freeze({
      id: 'inUse',
      labelKey: 'mleader_style.list_in_use',
      pendingKey: 'mleader_style.list_pending',
    }),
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
 * host omits `inUse`/`usageCount`, so the Styles in Use filter stays pending
 * rather than guessing from names or the current flag.
 */
export function mleaderStyleUsageCountsKnown(
  styles: readonly CadMLeaderStyleStatus[],
): boolean {
  return styles.length > 0 && styles.every(hasCompleteUsage);
}

/** Whether a manager list filter is unavailable because the host reports no counts. */
export function mleaderStyleListFilterPending(
  filter: MLeaderStyleListFilterId,
  styles: readonly CadMLeaderStyleStatus[] = [],
): boolean {
  return filter === 'inUse' && !mleaderStyleUsageCountsKnown(styles);
}

/**
 * The reason the Manager Delete button is blocked for one row, or `null`.
 *
 * `Standard` and the current style are protected by name/flag; an in-use style
 * is protected only when the host reported a complete, real
 * `inUse`/`usageCount` pair marking it referenced. An older host that omits the
 * pair is not guessed at: it has no usage evidence, so the delete guard does not
 * fabricate an in-use block (the list filter still reports pending).
 */
export function mleaderStyleDeleteBlockKey(style: CadMLeaderStyleStatus): string | null {
  if (mleaderStyleIsStandard(style.name)) return 'mleader_style.standard_undeletable';
  if (style.current === true) return 'mleader_style.current_undeletable';
  if (hasCompleteUsage(style) && style.inUse === true) return 'mleader_style.in_use_undeletable';
  return null;
}

/**
 * Apply the manager list filter. `inUse` lists only rows whose real host
 * usage is positive; a current or default (`Standard`) row is included only
 * when it is actually referenced. On an older host without usage counts the
 * filter stays a pending no-op and the manager keeps the option disabled.
 */
export function filterMLeaderStyleRows(
  styles: readonly CadMLeaderStyleStatus[],
  filter: MLeaderStyleListFilterId,
): readonly CadMLeaderStyleStatus[] {
  if (filter !== 'inUse') return styles;
  if (!mleaderStyleUsageCountsKnown(styles)) return styles;
  return styles.filter(style => style.inUse === true);
}

export interface MLeaderStylePreviewRow {
  readonly field: MLeaderStyleField;
  readonly labelKey: string;
  /** The raw draft string (used when the field is invalid or not a select). */
  readonly value: string;
  /** Catalog key for the localized option label of a well-formed select value. */
  readonly optionKey: string | null;
}

/**
 * Read-only `Preview of` summary rows for one draft (or the stored draft).
 * This never invents a leader illustration; it lists the stored values.
 */
export function mleaderStylePreviewRows(
  draft: MLeaderStyleDraft,
): readonly MLeaderStylePreviewRow[] {
  return MLEADER_STYLE_FIELDS.map(field => {
    const value = String(draft[field] ?? '').trim();
    const select = MLEADER_STYLE_SELECT_FIELDS.find(spec => spec.key === field);
    const optionKey = select && mleaderStyleFieldErrorKey(field, value) === null
      ? mleaderStyleOptionKey(select.key, value)
      : null;
    return Object.freeze({ field, labelKey: `mleader_style.field.${field}`, value, optionKey });
  });
}

export interface MLeaderStyleModifyPlan {
  readonly assignments: readonly (readonly [string, string])[];
  readonly errorKey: string | null;
  readonly changed: boolean;
}

const CONTROL = /[\u0000-\u001f\u007f]/;
const NUMBER = /^[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?$/;

/** Whether typed text is the bare `MLEADERSTYLE` dialog selector. */
export function isMLeaderStyleDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'MLEADERSTYLE';
}

/** The stored multileader styles, tolerating an older host's omission. */
export function mleaderStyleRows(
  status: Partial<CadStatus> | null | undefined,
): readonly CadMLeaderStyleStatus[] {
  return Array.isArray(status?.mleaderStyles) ? status.mleaderStyles : [];
}

/** The current style row, or null when no row is flagged current. */
export function currentMLeaderStyle(
  styles: readonly CadMLeaderStyleStatus[],
): CadMLeaderStyleStatus | null {
  return styles.find(style => style.current) ?? null;
}

/** Local validation key for a style name, or `null` when it can be sent. */
export function mleaderStyleNameErrorKey(
  rawName: unknown,
  existingNames: readonly string[],
  allowSame: string | null = null,
): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0) return 'mleader_style.error.required';
  if (CONTROL.test(name) || name.includes('"')) return 'mleader_style.error.invalid_name';
  const lower = name.toLowerCase();
  const same = allowSame === null ? null : allowSame.trim().toLowerCase();
  for (const existing of existingNames) {
    const candidate = existing.trim().toLowerCase();
    if (candidate !== lower) continue;
    if (same !== null && candidate === same) continue;
    return 'mleader_style.error.duplicate';
  }
  return null;
}

/** One token for the host's quoted-token parser (names with spaces are quoted). */
export function mleaderStyleNameToken(rawName: unknown): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0 || CONTROL.test(name) || name.includes('"')) return null;
  return /\s/.test(name) ? `"${name}"` : name;
}

/** `MLEADERSTYLE SET <name>`. */
export function mleaderStyleSetCommand(rawName: unknown): string | null {
  const name = mleaderStyleNameToken(rawName);
  return name === null ? null : `MLEADERSTYLE SET ${name}`;
}

/** `MLEADERSTYLE NEW <name> [<base>]`. */
export function mleaderStyleNewCommand(rawName: unknown, rawBase: unknown = null): string | null {
  const name = mleaderStyleNameToken(rawName);
  if (name === null) return null;
  if (rawBase === null || rawBase === undefined || String(rawBase).trim() === '') {
    return `MLEADERSTYLE NEW ${name}`;
  }
  const base = mleaderStyleNameToken(rawBase);
  return base === null ? null : `MLEADERSTYLE NEW ${name} ${base}`;
}

/** `MLEADERSTYLE RENAME <old> <new>`. */
export function mleaderStyleRenameCommand(rawOld: unknown, rawNew: unknown): string | null {
  const old = mleaderStyleNameToken(rawOld);
  const next = mleaderStyleNameToken(rawNew);
  return old === null || next === null ? null : `MLEADERSTYLE RENAME ${old} ${next}`;
}

/** `MLEADERSTYLE DELETE <name>`. */
export function mleaderStyleDeleteCommand(rawName: unknown): string | null {
  const name = mleaderStyleNameToken(rawName);
  return name === null ? null : `MLEADERSTYLE DELETE ${name}`;
}

/** Old is the case-insensitive `Standard` row, which the host never deletes. */
export function mleaderStyleIsStandard(rawName: unknown): boolean {
  return String(rawName ?? '').trim().toLowerCase() === 'standard';
}

/** The editable draft strings for one style row. */
export function mleaderStyleDraft(style: CadMLeaderStyleStatus): MLeaderStyleDraft {
  return {
    textHeight: String(style.textHeight),
    arrowheadSize: String(style.arrowheadSize),
    landingGap: String(style.landingGap),
    doglegLength: String(style.doglegLength),
    leftAttachment: String(style.leftAttachment),
    pathType: String(style.pathType).toUpperCase(),
    contentType: String(style.contentType),
    textAngleType: String(style.textAngleType).toUpperCase(),
    textStyleName: style.textStyleName ?? '',
  };
}

/** Local validation key for one field, or `null` when well formed. */
export function mleaderStyleFieldErrorKey(field: MLeaderStyleField, raw: unknown): string | null {
  const text = String(raw ?? '').trim();
  const numeric = MLEADER_STYLE_NUMERIC_FIELDS.find(spec => spec.key === field);
  if (numeric) {
    if (!NUMBER.test(text)) return 'mleader_style.error.number';
    const number = Number(text);
    if (!Number.isFinite(number)) return 'mleader_style.error.number';
    if (numeric.kind === 'integer') {
      if (!/^[+-]?\d+$/.test(text) || !Number.isInteger(number)) return 'mleader_style.error.integer';
      if (number < 0 || number > (numeric.max ?? 10)) return 'mleader_style.error.integer_range';
      return null;
    }
    if (numeric.kind === 'positive' && number <= 0) return 'mleader_style.error.positive';
    if (numeric.kind === 'nonNegative' && number < 0) return 'mleader_style.error.nonnegative';
    return null;
  }
  if (field === 'textStyleName') {
    if (text.length === 0 || CONTROL.test(text) || text.includes('"')) return 'mleader_style.error.text_style';
    return null;
  }
  const select = MLEADER_STYLE_SELECT_FIELDS.find(spec => spec.key === field);
  if (!select) return 'mleader_style.error.number';
  const normalized = field === 'contentType' ? text : text.toUpperCase();
  return select.options.includes(normalized) ? null : 'mleader_style.error.option';
}

/** The changed assignments for one style draft, or the first validation error. */
export function mleaderStyleModifyPlan(
  style: CadMLeaderStyleStatus,
  draft: MLeaderStyleDraft,
): MLeaderStyleModifyPlan {
  const assignments: Array<readonly [string, string]> = [];
  for (const spec of MLEADER_STYLE_NUMERIC_FIELDS) {
    const raw = String(draft[spec.key] ?? '').trim();
    const errorKey = mleaderStyleFieldErrorKey(spec.key, raw);
    if (errorKey !== null) return { assignments: [], errorKey, changed: false };
    if (Number(raw) === style[spec.key]) continue;
    assignments.push([spec.variable, raw]);
  }
  for (const spec of MLEADER_STYLE_SELECT_FIELDS) {
    const raw = String(draft[spec.key] ?? '').trim();
    const errorKey = mleaderStyleFieldErrorKey(spec.key, raw);
    if (errorKey !== null) return { assignments: [], errorKey, changed: false };
    if (spec.key === 'contentType') {
      if (Number(raw) === style.contentType) continue;
      assignments.push([spec.variable, raw]);
    } else if (spec.key === 'pathType') {
      const value = raw.toUpperCase();
      if (value === String(style.pathType).toUpperCase()) continue;
      assignments.push([spec.variable, value]);
    } else {
      const value = raw.toUpperCase();
      if (value === String(style.textAngleType).toUpperCase()) continue;
      assignments.push([spec.variable, value]);
    }
  }
  const textStyle = String(draft.textStyleName ?? '').trim();
  const textStyleError = mleaderStyleFieldErrorKey('textStyleName', textStyle);
  if (textStyleError !== null) return { assignments: [], errorKey: textStyleError, changed: false };
  if (textStyle !== (style.textStyleName ?? '')) {
    const token = mleaderStyleNameToken(textStyle);
    if (token === null) return { assignments: [], errorKey: 'mleader_style.error.text_style', changed: false };
    assignments.push(['TEXT_STYLE', token]);
  }
  return { assignments, errorKey: null, changed: assignments.length > 0 };
}

/** `MLEADERSTYLE MODIFY <name> <field> <value> ...` for a non-empty plan. */
export function mleaderStyleModifyCommand(
  rawName: unknown,
  assignments: readonly (readonly [string, string])[],
): string | null {
  const name = mleaderStyleNameToken(rawName);
  if (name === null || assignments.length === 0) return null;
  const pairs = assignments.map(([field, value]) => `${field} ${String(value).trim()}`);
  return `MLEADERSTYLE MODIFY ${name} ${pairs.join(' ')}`;
}

/** The catalog key for a select option (`mleader_style.<prefix>.<value>`). */
export function mleaderStyleOptionKey(field: MLeaderStyleSelectField, value: string): string {
  if (field === 'pathType') return `mleader_style.path.${value.toLowerCase()}`;
  if (field === 'textAngleType') return `mleader_style.angle.${value.toLowerCase()}`;
  switch (value) {
    case '0': return 'mleader_style.content.none';
    case '1': return 'mleader_style.content.block';
    case '2': return 'mleader_style.content.mtext';
    default: return 'mleader_style.content.tolerance';
  }
}
