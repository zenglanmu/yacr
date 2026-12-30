// The BIM project information panel's pure model: field tokens, current-value
// projection, validation and command construction.
//
// The host owns the document's project information block and every refusal;
// these helpers only map the host status projection onto the seven editable
// fields and build the `PROJECTINFO SET`/`CLEAR` lines the panel dispatches.
// No DOM, no React, no I/O and no local project store.

/** The seven project information field tokens, in display order. */
export type ProjectInfoField =
  | 'name'
  | 'number'
  | 'client'
  | 'address'
  | 'status'
  | 'issue_date'
  | 'author';

/** Field tokens in the order the panel lists them. */
export const PROJECT_INFO_FIELDS: readonly ProjectInfoField[] = Object.freeze<ProjectInfoField[]>([
  'name',
  'number',
  'client',
  'address',
  'status',
  'issue_date',
  'author',
]);

/** The i18n label key for each field token. */
export const PROJECT_INFO_FIELD_LABEL_KEYS: Readonly<Record<ProjectInfoField, string>> = Object.freeze({
  name: 'bim.projectinfo.field.name',
  number: 'bim.projectinfo.field.number',
  client: 'bim.projectinfo.field.client',
  address: 'bim.projectinfo.field.address',
  status: 'bim.projectinfo.field.status',
  issue_date: 'bim.projectinfo.field.issue_date',
  author: 'bim.projectinfo.field.author',
});

/** Longest field value the host accepts, in characters. */
export const PROJECT_INFO_VALUE_MAX_CHARS = 256;

/** The i18n key shown when the typed field value is unusable. */
export const PROJECT_INFO_INVALID_KEY = 'bim.projectinfo.invalid';

/** The host's `shell.status.projectInfo` projection (every field optional). */
export interface ProjectInfoStatus {
  readonly name?: string;
  readonly number?: string;
  readonly client?: string;
  readonly address?: string;
  readonly status?: string;
  readonly issueDate?: string;
  readonly author?: string;
}

/** `issue_date` is the command token; `issueDate` is the status field name. */
const STATUS_KEYS: Readonly<Record<ProjectInfoField, keyof ProjectInfoStatus>> = Object.freeze({
  name: 'name',
  number: 'number',
  client: 'client',
  address: 'address',
  status: 'status',
  issue_date: 'issueDate',
  author: 'author',
});

/** One row of the panel's current-value list. */
export interface ProjectInfoRow {
  readonly field: ProjectInfoField;
  readonly labelKey: string;
  readonly value: string;
}

/**
 * Canonical field token for a case-insensitive token, or null when the token
 * is not one of the seven fields.
 */
export function projectInfoField(token: string): ProjectInfoField | null {
  const normalized = token.trim().toLowerCase();
  return (PROJECT_INFO_FIELDS as readonly string[]).includes(normalized)
    ? (normalized as ProjectInfoField)
    : null;
}

const CONTROL_CHARACTER = /[\u0000-\u001f\u007f-\u009f]/;

/**
 * Normalize one field value: trim the edges, reject control characters
 * (0x00-0x1f, 0x7f-0x9f), collapse inner whitespace runs to one space (the
 * host typed parser joins the value tokens with single spaces), then require
 * 1..=256 code points. The input's letter case is preserved. A blank or
 * unusable value returns null.
 */
export function normalizedProjectInfoValue(value: string): string | null {
  const trimmed = value.trim();
  if (trimmed === '') return null;
  if (CONTROL_CHARACTER.test(trimmed)) return null;
  const collapsed = trimmed.split(/\s+/u).join(' ');
  if ([...collapsed].length > PROJECT_INFO_VALUE_MAX_CHARS) return null;
  return collapsed;
}

/**
 * `PROJECTINFO SET <field> <value...>`, or null for an unusable field/value.
 *
 * The whole trimmed value is the argument, with inner whitespace runs
 * collapsed to one space to match the host parser's token join; no quotes are
 * added. The host still owns the authoritative validation and the refusal
 * sentence.
 */
export function projectInfoSetCommand(field: string, value: string): string | null {
  const token = projectInfoField(field);
  const normalized = normalizedProjectInfoValue(value);
  if (token === null || normalized === null) return null;
  return `PROJECTINFO SET ${token} ${normalized}`;
}

/** `PROJECTINFO CLEAR <field>`, or null for an unknown field token. */
export function projectInfoClearCommand(field: string): string | null {
  const token = projectInfoField(field);
  return token === null ? null : `PROJECTINFO CLEAR ${token}`;
}

/** The i18n key for an unusable value, or null when the value is usable. */
export function projectInfoValueError(value: string): string | null {
  return normalizedProjectInfoValue(value) === null ? PROJECT_INFO_INVALID_KEY : null;
}

function statusRecord(info: unknown): Record<string, unknown> {
  return typeof info === 'object' && info !== null
    ? (info as Record<string, unknown>)
    : {};
}

/**
 * The current value of one field from the host's `projectInfo` block. Missing
 * blocks, null and non-string values read as the empty string; `issue_date`
 * reads the host's `issueDate` key.
 */
export function projectInfoValue(info: unknown, field: ProjectInfoField): string {
  const raw = statusRecord(info)[STATUS_KEYS[field]];
  return typeof raw === 'string' ? raw : '';
}

/** All seven current values from the host's `projectInfo` block, in field order. */
export function projectInfoValues(info: unknown): Readonly<Record<ProjectInfoField, string>> {
  const source = statusRecord(info);
  const values = {} as Record<ProjectInfoField, string>;
  for (const field of PROJECT_INFO_FIELDS) {
    const raw = source[STATUS_KEYS[field]];
    values[field] = typeof raw === 'string' ? raw : '';
  }
  return Object.freeze(values);
}

/** The current-value list rows, in panel order, with each field's label key. */
export function projectInfoRows(info: unknown): readonly ProjectInfoRow[] {
  const values = projectInfoValues(info);
  return PROJECT_INFO_FIELDS.map(field => ({
    field,
    labelKey: PROJECT_INFO_FIELD_LABEL_KEYS[field],
    value: values[field],
  }));
}
