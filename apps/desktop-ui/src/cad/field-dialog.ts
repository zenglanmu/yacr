// Field dialog model (pure data, no React/DOM).
//
// The Field dialog (bare `FIELD`) follows the reference layout: Field Category,
// Field Names, Field Value, Format List and the read-only Field Expression,
// plus an insertion-point/height area for the real creation line. The dialog
// owns only the supported AcVar subset:
//
//   * Date & Time > Date — `\AcVar Date` with a real date picture;
//   * Document > Title, Author, Subject, Keywords, Comments — `\AcVar <name>`
//     with `(none)` or the four text-case formats (`%tc1..4`).
//
// Every other category/field/format stays absent instead of being shown as a
// fake option. The typed line is:
//
//   FIELD <DATE|DOCUMENT> <name> [FORMAT <fmt>] AT <x> <y> [HEIGHT <h>]
//
// The host re-validates the category/evaluator/format, evaluates the cached
// display with the real clock and document metadata, and writes one MTEXT host
// plus its field row in one transaction. This module never invents a field
// value, an insertion point or a height: the preview is either the reported
// document property, the real current UTC clock formatted with the selected
// picture, or `----`; the point comes from the reported cursor or the user's
// text (empty otherwise); the height is left out when the field is empty.
import type { CadStatus } from './cad-status.ts';

/** The bare word that opens the Field dialog. */
export const FIELD_DIALOG_COMMAND = 'FIELD';

/**
 * Whether typed text is the **bare** `FIELD` selector.
 *
 * Every argument form (`FIELD DATE Date …`, `FIELD DOCUMENT Title …`) is the
 * host's typed creation line and must not be intercepted: the dialog assembles
 * one of those lines itself and sends it through the one command funnel.
 */
export function isFieldDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === FIELD_DIALOG_COMMAND;
}

/** The three real Field Category choices. */
export type FieldCategoryId = 'all' | 'date_time' | 'document';

export interface FieldCategoryOption {
  readonly id: FieldCategoryId;
  readonly labelKey: string;
}

export const FIELD_CATEGORY_OPTIONS: readonly FieldCategoryOption[] = Object.freeze([
  Object.freeze({ id: 'all', labelKey: 'field.category.all' }),
  Object.freeze({ id: 'date_time', labelKey: 'field.category.date_time' }),
  Object.freeze({ id: 'document', labelKey: 'field.category.document' }),
]);

/** The two field value kinds the host evaluates. */
export type FieldValueKind = 'date' | 'document';

/** One real field name (the AcVar property token is `id`). */
export interface FieldDefinition {
  readonly id: string;
  readonly category: Exclude<FieldCategoryId, 'all'>;
  readonly kind: FieldValueKind;
  readonly nameKey: string;
}

export const FIELD_DEFINITIONS: readonly FieldDefinition[] = Object.freeze([
  Object.freeze({
    id: 'Date',
    category: 'date_time',
    kind: 'date',
    nameKey: 'field.name.date',
  }),
  Object.freeze({
    id: 'Title',
    category: 'document',
    kind: 'document',
    nameKey: 'field.name.title',
  }),
  Object.freeze({
    id: 'Author',
    category: 'document',
    kind: 'document',
    nameKey: 'field.name.author',
  }),
  Object.freeze({
    id: 'Subject',
    category: 'document',
    kind: 'document',
    nameKey: 'field.name.subject',
  }),
  Object.freeze({
    id: 'Keywords',
    category: 'document',
    kind: 'document',
    nameKey: 'field.name.keywords',
  }),
  Object.freeze({
    id: 'Comments',
    category: 'document',
    kind: 'document',
    nameKey: 'field.name.comments',
  }),
]);

/** The field names listed under one category (All first, then the subset). */
export function fieldNamesForCategory(category: FieldCategoryId): readonly FieldDefinition[] {
  return category === 'all'
    ? FIELD_DEFINITIONS
    : FIELD_DEFINITIONS.filter(field => field.category === category);
}

/** One field by its AcVar property token, or `null` for an unknown id. */
export function fieldById(id: string): FieldDefinition | null {
  return FIELD_DEFINITIONS.find(field => field.id === id) ?? null;
}

/** The field selected after switching to `category`. */
export function defaultFieldForCategory(category: FieldCategoryId): FieldDefinition {
  return fieldNamesForCategory(category)[0] ?? FIELD_DEFINITIONS[0];
}

/** The date pictures the host accepts (`FIELD_DATE_FORMATS`). */
export const FIELD_DATE_FORMATS: readonly string[] = Object.freeze([
  'yyyy-MM-dd',
  'yyyy/MM/dd',
  'MM/dd/yyyy',
  'M/d/yyyy',
  'dd MMM yyyy',
  'dddd, MMMM d, yyyy',
  'HH:mm:ss',
  'yyyy-MM-dd HH:mm:ss',
]);

export interface FieldFormatOption {
  /** The option's stable id (the picture or `%tcN`, empty for none). */
  readonly id: string;
  /** Literal label for a date picture; `null` when `labelKey` names it. */
  readonly label: string | null;
  /** Catalog key for a text-case format; `null` for a date picture. */
  readonly labelKey: string | null;
  /** The format text stored in `FieldSpan.format` / the `\f` suffix. */
  readonly hostFormat: string;
}

const FIELD_DATE_FORMAT_OPTIONS: readonly FieldFormatOption[] = Object.freeze(
  FIELD_DATE_FORMATS.map(format => Object.freeze({
    id: format,
    label: format,
    labelKey: null,
    hostFormat: format,
  })),
);

const FIELD_DOCUMENT_FORMAT_OPTIONS: readonly FieldFormatOption[] = Object.freeze([
  Object.freeze({ id: '', label: null, labelKey: 'field.format.none', hostFormat: '' }),
  Object.freeze({ id: '%tc1', label: null, labelKey: 'field.format.uppercase', hostFormat: '%tc1' }),
  Object.freeze({ id: '%tc2', label: null, labelKey: 'field.format.lowercase', hostFormat: '%tc2' }),
  Object.freeze({ id: '%tc3', label: null, labelKey: 'field.format.first_capital', hostFormat: '%tc3' }),
  Object.freeze({ id: '%tc4', label: null, labelKey: 'field.format.title_case', hostFormat: '%tc4' }),
]);

/** The formats offered for one field. */
export function fieldFormatOptions(field: FieldDefinition): readonly FieldFormatOption[] {
  return field.kind === 'date' ? FIELD_DATE_FORMAT_OPTIONS : FIELD_DOCUMENT_FORMAT_OPTIONS;
}

/** The format selected when a field is chosen. */
export function defaultFieldFormat(field: FieldDefinition): string {
  return field.kind === 'date' ? FIELD_DATE_FORMATS[0] : '';
}

/** Keep a format that belongs to the field, or fall back to its default. */
export function normalizeFieldFormat(field: FieldDefinition, formatId: string): string {
  return fieldFormatOptions(field).some(option => option.id === formatId)
    ? formatId
    : defaultFieldFormat(field);
}

function hostFormatOf(field: FieldDefinition, formatId: string): string {
  const normalized = normalizeFieldFormat(field, formatId);
  return fieldFormatOptions(field).find(option => option.id === normalized)?.hostFormat ?? '';
}

/** The field code stored in the row (without the `%<…>%` wrapper). */
export function fieldCode(field: FieldDefinition, formatId: string): string {
  const format = hostFormatOf(field, formatId);
  return format === ''
    ? `\\AcVar ${field.id}`
    : `\\AcVar ${field.id} \\f "${format}"`;
}

/** The read-only `Field expression:` text. */
export function fieldExpression(field: FieldDefinition, formatId: string): string {
  return `%<${fieldCode(field, formatId)}>%`;
}

const FIELD_MONTHS: readonly string[] = Object.freeze([
  'January', 'February', 'March', 'April', 'May', 'June',
  'July', 'August', 'September', 'October', 'November', 'December',
]);
const FIELD_MONTHS_ABBR: readonly string[] = Object.freeze(
  FIELD_MONTHS.map(month => month.slice(0, 3)),
);
const FIELD_DAYS: readonly string[] = Object.freeze([
  'Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday',
]);
const FIELD_DAYS_ABBR: readonly string[] = Object.freeze(
  FIELD_DAYS.map(day => day.slice(0, 3)),
);

function padFieldNumber(value: number, width = 2): string {
  return String(value).padStart(width, '0');
}

/**
 * Format one instant with the acadrust date picture language (UTC fields, the
 * default English names), so the dialog preview follows the same clock
 * convention and tokens the host uses.
 */
export function formatFieldDate(date: Date, format: string): string {
  const year = date.getUTCFullYear();
  const month = date.getUTCMonth() + 1;
  const day = date.getUTCDate();
  const hours = date.getUTCHours();
  const minutes = date.getUTCMinutes();
  const seconds = date.getUTCSeconds();
  const weekday = date.getUTCDay();
  const hour12 = hours % 12 === 0 ? 12 : hours % 12;
  const ampm = hours < 12 ? 'AM' : 'PM';
  const chars = [...format];
  let out = '';
  let index = 0;
  while (index < chars.length) {
    const ch = chars[index];
    if (ch === '\'' || ch === '"') {
      const end = chars.slice(index + 1).indexOf(ch);
      const stop = end < 0 ? chars.length : index + 1 + end;
      out += chars.slice(index + 1, stop).join('');
      index = stop + 1;
      continue;
    }
    if (ch === '\\' && index + 1 < chars.length) {
      out += chars[index + 1];
      index += 2;
      continue;
    }
    let count = 1;
    while (index + count < chars.length && chars[index + count] === ch) count += 1;
    if (ch === 'd') {
      out += count === 1 ? String(day)
        : count === 2 ? padFieldNumber(day)
          : count === 3 ? FIELD_DAYS_ABBR[weekday]
            : FIELD_DAYS[weekday];
    } else if (ch === 'M') {
      out += count === 1 ? String(month)
        : count === 2 ? padFieldNumber(month)
          : count === 3 ? FIELD_MONTHS_ABBR[month - 1]
            : FIELD_MONTHS[month - 1];
    } else if (ch === 'y') {
      out += count === 1 ? String(Math.abs(year % 100))
        : count === 2 ? padFieldNumber(Math.abs(year % 100))
          : String(year).padStart(count, '0');
    } else if (ch === 'h') {
      out += count === 1 ? String(hour12) : padFieldNumber(hour12);
    } else if (ch === 'H') {
      out += count === 1 ? String(hours) : padFieldNumber(hours);
    } else if (ch === 'm') {
      out += count === 1 ? String(minutes) : padFieldNumber(minutes);
    } else if (ch === 's') {
      out += count === 1 ? String(seconds) : padFieldNumber(seconds);
    } else if (ch === 't') {
      out += count === 1 ? ampm.slice(0, 1) : ampm;
    } else {
      out += chars.slice(index, index + count).join('');
    }
    index += count;
  }
  return out;
}

function uppercaseFirst(value: string): string {
  const chars = [...value];
  if (chars.length === 0) return value;
  return chars[0].toUpperCase() + chars.slice(1).join('');
}

function titleCase(value: string): string {
  let out = '';
  let start = true;
  for (const ch of value) {
    out += start ? ch.toUpperCase() : ch;
    start = /\s/.test(ch);
  }
  return out;
}

/**
 * Apply the selected text-case format to one summary value.
 *
 * Empty (or whitespace-only) metadata displays `----`, the same no-value text
 * the host evaluator returns.
 */
export function applyDocumentFormat(value: unknown, formatId: string): string {
  if (typeof value !== 'string') return '----';
  const trimmed = value.trim();
  if (trimmed === '') return '----';
  if (formatId === '%tc1') return trimmed.toUpperCase();
  if (formatId === '%tc2') return trimmed.toLowerCase();
  if (formatId === '%tc3') return uppercaseFirst(trimmed);
  if (formatId === '%tc4') return titleCase(trimmed);
  return trimmed;
}

/** Whether a drawing is open and no load is in progress. */
export function fieldHasDocument(
  status: Partial<CadStatus> | null | undefined,
): boolean {
  const label = status?.documentLabel;
  if (typeof label !== 'string' || label.trim() === '') return false;
  return status?.loading !== true;
}

/** The real preview value for the current field/format, or `----`. */
export function fieldPreviewText(
  status: Partial<CadStatus> | null | undefined,
  field: FieldDefinition,
  formatId: string,
  now: Date = new Date(),
): string {
  if (!fieldHasDocument(status)) return '----';
  if (field.kind === 'date') {
    const format = normalizeFieldFormat(field, formatId);
    return formatFieldDate(now, format);
  }
  const properties = status?.documentProperties;
  const normalized = normalizeFieldFormat(field, formatId);
  switch (field.id) {
    case 'Title': return applyDocumentFormat(properties?.title, normalized);
    case 'Author': return applyDocumentFormat(properties?.author, normalized);
    case 'Subject': return applyDocumentFormat(properties?.subject, normalized);
    case 'Keywords': return applyDocumentFormat(properties?.keywords, normalized);
    case 'Comments': return applyDocumentFormat(properties?.comments, normalized);
    default: return '----';
  }
}

/** Format one known number as a plain decimal the host grammar reads back. */
export function formatFieldNumber(value: unknown): string {
  if (typeof value !== 'number' || !Number.isFinite(value)) return '';
  if (Math.abs(value) < 1e-9) return '0';
  const fixed = value.toFixed(6);
  const trimmed = fixed.includes('.') ? fixed.replace(/0+$/, '').replace(/\.$/, '') : fixed;
  return /^[+-]?[0-9]+(?:\.[0-9]+)?$/.test(trimmed) ? trimmed : '';
}

/** The insertion-point seed: the reported cursor, or empty when none exists. */
export function fieldPointSeed(
  status: Partial<CadStatus> | null | undefined,
): { readonly x: string; readonly y: string } {
  const point = status?.cursorWorld;
  if (!Array.isArray(point) || point.length < 2) return { x: '', y: '' };
  return { x: formatFieldNumber(point[0]), y: formatFieldNumber(point[1]) };
}

/** The reported current text height (`TEXTSIZE`), or empty. */
export function fieldHeightSeed(status: Partial<CadStatus> | null | undefined): string {
  const height = status?.currentProperties?.textHeight;
  if (typeof height !== 'number' || !Number.isFinite(height) || height <= 0) return '';
  return formatFieldNumber(height);
}

export interface FieldDraft {
  readonly x: string;
  readonly y: string;
  /** Empty omits `HEIGHT` (the host uses the session text height). */
  readonly height: string;
}

/** Seed the dialog's editable draft from real reported values only. */
export function fieldDraftDefaults(
  status: Partial<CadStatus> | null | undefined,
): FieldDraft {
  const point = fieldPointSeed(status);
  return { x: point.x, y: point.y, height: fieldHeightSeed(status) };
}

export type FieldPlan =
  | { readonly kind: 'command'; readonly command: string }
  | { readonly kind: 'refused'; readonly reasonKey: string };

/**
 * `X`/`Y`/`HEIGHT` text as a finite plain decimal, or `null`.
 *
 * The typed text must be a decimal spelling the host grammar reads back (no
 * hex/binary literals) and the 6-decimal printer must not alter it: an input
 * like `0.0000001` would otherwise be sent as `0`, silently moving the
 * insertion point away from what the user typed.
 */
function finiteFieldNumber(text: string): number | null {
  const trimmed = text.trim();
  if (trimmed === '') return null;
  if (!/^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/.test(trimmed)) return null;
  const value = Number(trimmed);
  if (!Number.isFinite(value)) return null;
  const printed = formatFieldNumber(value);
  if (printed === '' || Number(printed) !== value) return null;
  return value;
}

/**
 * Assemble the typed `FIELD …` line for one dialog state, or refuse it with
 * the catalog key of the offending value.
 */
export function fieldPlan(
  field: FieldDefinition,
  formatId: string,
  draft: FieldDraft,
): FieldPlan {
  const x = finiteFieldNumber(draft.x);
  const y = finiteFieldNumber(draft.y);
  if (x === null || y === null) return { kind: 'refused', reasonKey: 'field.error.point' };
  let heightToken: string | null = null;
  if (draft.height.trim() !== '') {
    const height = finiteFieldNumber(draft.height);
    if (height === null || height <= 0) {
      return { kind: 'refused', reasonKey: 'field.error.height' };
    }
    heightToken = formatFieldNumber(height);
  }
  const format = normalizeFieldFormat(field, formatId);
  const categoryToken = field.kind === 'date' ? 'DATE' : 'DOCUMENT';
  const parts: string[] = ['FIELD', categoryToken, field.id];
  if (field.kind === 'date') {
    parts.push('FORMAT', `"${format}"`);
  } else if (format !== '') {
    parts.push('FORMAT', format);
  }
  parts.push('AT', formatFieldNumber(x), formatFieldNumber(y));
  if (heightToken !== null) parts.push('HEIGHT', heightToken);
  return { kind: 'command', command: parts.join(' ') };
}

/** Whether OK may send: a valid line, a ready document and no command in flight. */
export function fieldOkAllowed(
  status: Partial<CadStatus> | null | undefined,
  busy: boolean,
  plan: FieldPlan,
): boolean {
  if (busy || plan.kind !== 'command') return false;
  return fieldHasDocument(status);
}
