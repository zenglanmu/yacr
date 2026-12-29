// Multileader Style Manager model (pure data, no React/DOM).
//
// AutoCAD's bare MLEADERSTYLE opens the Multileader Style Manager; the typed
// table forms (`?`, SET, NEW, RENAME, DELETE, MODIFY) are the real host writes.
// This module owns the dialog draft, local validation and command builders; the
// host remains the authority for names, ranges, Standard protection and the
// non-retroactive snapshot rule.
import type { CadMLeaderStyleStatus, CadStatus } from '../cad/cad-status.ts';
import { MLEADER_BLOCK_CONNECTIONS, MLEADER_CONTENT_TYPES, MLEADER_PATH_TYPES, MLEADER_STYLE_BOOLEAN_DEFAULTS, MLEADER_STYLE_BOOLEAN_FIELDS, MLEADER_STYLE_FIELDS, MLEADER_STYLE_LIST_FILTERS, MLEADER_STYLE_MANAGER_ACTIONS, MLEADER_STYLE_NUMERIC_DEFAULTS, MLEADER_STYLE_NUMERIC_FIELDS, MLEADER_STYLE_SELECT_FIELDS, MLEADER_STYLE_TEXT_FIELDS, MLEADER_TEXT_ANGLES, hasCompleteUsage, mleaderStyleListFilterPending, mleaderStyleUsageCountsKnown } from "./numeric-field.ts";
import type { MLeaderStyleBooleanField, MLeaderStyleDraft, MLeaderStyleField, MLeaderStyleListFilterId, MLeaderStyleListFilterSpec, MLeaderStyleNumericField, MLeaderStyleNumericSpec, MLeaderStyleSelectField, MLeaderStyleTextField, MLeaderStyleTextSpec } from "./numeric-field.ts";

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
const COLOR_TOKEN = /^(?:ByBlock|ByLayer|None|\d{1,3}|#[0-9a-fA-F]{6})$/;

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
  const number = (key: MLeaderStyleNumericField): string => {
    const stored = style[key];
    return String(typeof stored === 'number' ? stored : MLEADER_STYLE_NUMERIC_DEFAULTS[key]);
  };
  const flag = (key: MLeaderStyleBooleanField): string => {
    const stored = style[key];
    return String(typeof stored === 'boolean' ? stored : MLEADER_STYLE_BOOLEAN_DEFAULTS[key]);
  };
  const text = (key: MLeaderStyleTextField, fallback: string): string => {
    const stored = style[key];
    return typeof stored === 'string' ? stored : fallback;
  };
  return {
    textHeight: number('textHeight'),
    arrowheadSize: number('arrowheadSize'),
    landingGap: number('landingGap'),
    doglegLength: number('doglegLength'),
    leftAttachment: number('leftAttachment'),
    breakSize: number('breakSize'),
    maxLeaderPoints: number('maxLeaderPoints'),
    firstSegmentAngle: number('firstSegmentAngle'),
    secondSegmentAngle: number('secondSegmentAngle'),
    scaleFactor: number('scaleFactor'),
    rightAttachment: number('rightAttachment'),
    topAttachment: number('topAttachment'),
    bottomAttachment: number('bottomAttachment'),
    blockScale: number('blockScale'),
    pathType: String(style.pathType).toUpperCase(),
    contentType: String(style.contentType),
    textAngleType: String(style.textAngleType).toUpperCase(),
    blockConnection: style.blockConnection === undefined ? '0' : String(style.blockConnection),
    autoLanding: flag('autoLanding'),
    annotative: flag('annotative'),
    alwaysLeftJustify: flag('alwaysLeftJustify'),
    frameText: flag('frameText'),
    textStyleName: text('textStyleName', ''),
    leaderColor: text('leaderColor', 'ByBlock'),
    leaderLinetype: text('leaderLinetype', 'ByBlock'),
    leaderLineweight: text('leaderLineweight', 'ByBlock'),
    arrowheadBlock: text('arrowheadBlock', ''),
    defaultText: text('defaultText', ''),
    textColor: text('textColor', 'ByBlock'),
    blockName: text('blockName', ''),
    blockColor: text('blockColor', 'ByBlock'),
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
      const min = numeric.min ?? 0;
      const max = numeric.max ?? 10;
      if (number < min || number > max) return numeric.rangeKey ?? 'mleader_style.error.integer_range';
      return null;
    }
    if (numeric.kind === 'positive' && number <= 0) return 'mleader_style.error.positive';
    if (numeric.kind === 'nonNegative' && number < 0) return 'mleader_style.error.nonnegative';
    return null;
  }
  const boolean = MLEADER_STYLE_BOOLEAN_FIELDS.find(spec => spec.key === field);
  if (boolean) {
    return text === 'true' || text === 'false' ? null : 'mleader_style.error.boolean';
  }
  const textSpec = MLEADER_STYLE_TEXT_FIELDS.find(spec => spec.key === field);
  if (textSpec) {
    if (CONTROL.test(text) || text.includes('"')) return textSpec.errorKey;
    if (textSpec.color) {
      if (!COLOR_TOKEN.test(text)) return 'mleader_style.error.color';
      if (/^\d{1,3}$/.test(text) && Number(text) > 257) return 'mleader_style.error.color';
      return null;
    }
    if (textSpec.required && text.length === 0) return textSpec.errorKey;
    return null;
  }
  const select = MLEADER_STYLE_SELECT_FIELDS.find(spec => spec.key === field);
  if (!select) return 'mleader_style.error.number';
  const normalized = select.key === 'contentType' || select.key === 'blockConnection'
    ? text
    : text.toUpperCase();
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
    const stored = style[spec.key];
    const current = typeof stored === 'number' ? stored : MLEADER_STYLE_NUMERIC_DEFAULTS[spec.key];
    if (Number(raw) === current) continue;
    assignments.push([spec.variable, raw]);
  }
  for (const spec of MLEADER_STYLE_SELECT_FIELDS) {
    const raw = String(draft[spec.key] ?? '').trim();
    const errorKey = mleaderStyleFieldErrorKey(spec.key, raw);
    if (errorKey !== null) return { assignments: [], errorKey, changed: false };
    const stored = style[spec.key];
    const normalize = (value: string): string =>
      spec.key === 'contentType' || spec.key === 'blockConnection' ? value : value.toUpperCase();
    const current = stored === undefined ? spec.defaultValue : normalize(String(stored));
    const value = normalize(raw);
    if (value === current) continue;
    assignments.push([spec.variable, value]);
  }
  for (const spec of MLEADER_STYLE_BOOLEAN_FIELDS) {
    const raw = String(draft[spec.key] ?? '').trim();
    const errorKey = mleaderStyleFieldErrorKey(spec.key, raw);
    if (errorKey !== null) return { assignments: [], errorKey, changed: false };
    const stored = style[spec.key];
    const current = typeof stored === 'boolean' ? stored : spec.defaultValue;
    if ((raw === 'true') === current) continue;
    assignments.push([spec.variable, raw === 'true' ? 'ON' : 'OFF']);
  }
  for (const spec of MLEADER_STYLE_TEXT_FIELDS) {
    const raw = String(draft[spec.key] ?? '').trim();
    const errorKey = mleaderStyleFieldErrorKey(spec.key, raw);
    if (errorKey !== null) {
      return { assignments: [], errorKey, changed: false };
    }
    const stored = style[spec.key];
    const current = typeof stored === 'string' ? stored.trim() : spec.defaultValue;
    if (raw === current) continue;
    const token = raw.length === 0 ? '""' : (/\s/.test(raw) ? `"${raw}"` : raw);
    assignments.push([spec.variable, token]);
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
  if (field === 'blockConnection') {
    return value === '1'
      ? 'mleader_style.blockConnection.insertion'
      : 'mleader_style.blockConnection.center';
  }
  switch (value) {
    case '0': return 'mleader_style.content.none';
    case '1': return 'mleader_style.content.block';
    case '2': return 'mleader_style.content.mtext';
    default: return 'mleader_style.content.tolerance';
  }
}
export { MLEADER_BLOCK_CONNECTIONS, MLEADER_CONTENT_TYPES, MLEADER_PATH_TYPES, MLEADER_STYLE_BOOLEAN_DEFAULTS, MLEADER_STYLE_BOOLEAN_FIELDS, MLEADER_STYLE_FIELDS, MLEADER_STYLE_LIST_FILTERS, MLEADER_STYLE_MANAGER_ACTIONS, MLEADER_STYLE_NUMERIC_DEFAULTS, MLEADER_STYLE_NUMERIC_FIELDS, MLEADER_STYLE_SELECT_FIELDS, MLEADER_STYLE_TEXT_FIELDS, MLEADER_TEXT_ANGLES, mleaderStyleListFilterPending, mleaderStyleUsageCountsKnown } from "./numeric-field.ts";
export type { MLeaderStyleBooleanField, MLeaderStyleDraft, MLeaderStyleField, MLeaderStyleListFilterId, MLeaderStyleListFilterSpec, MLeaderStyleNumericField, MLeaderStyleNumericSpec, MLeaderStyleSelectField, MLeaderStyleTextField, MLeaderStyleTextSpec } from "./numeric-field.ts";
