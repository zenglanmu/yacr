// Pure data helpers for the Model Info File page.
//
// The page edits the document summary metadata the host stores through the
// real `DWGPROPS` grammar: the five named summary fields and the document's
// existing custom string properties. Values travel as quoted tokens, which the
// host tokenizer joins verbatim; an empty quoted token clears a named field or
// removes a custom property. That grammar has no escape for a double quote or
// a control character, so such text is refused locally before any command is
// sent. Nothing here keeps a second copy of the document: the page seeds its
// draft from `cad_status.documentProperties`, and the host's next status is the
// confirmation.
import type { ModelInfoFileSource } from './model-info.ts';

export type ModelInfoFileField = 'title' | 'author' | 'subject' | 'keywords' | 'comments';

export interface ModelInfoFileFieldSpec {
  readonly id: ModelInfoFileField;
  readonly labelKey: string;
}

/** The five named summary fields the host command accepts, in display order. */
export const MODEL_INFO_FILE_FIELDS: readonly ModelInfoFileFieldSpec[] = Object.freeze([
  { id: 'title', labelKey: 'concept.model_info.file.title' },
  { id: 'author', labelKey: 'concept.model_info.file.author' },
  { id: 'subject', labelKey: 'concept.model_info.file.subject' },
  { id: 'keywords', labelKey: 'concept.model_info.file.keywords' },
  { id: 'comments', labelKey: 'concept.model_info.file.comments' },
]);

export interface ModelInfoFileFields {
  readonly title: string;
  readonly author: string;
  readonly subject: string;
  readonly keywords: string;
  readonly comments: string;
}

export interface ModelInfoCustomRow {
  readonly name: string;
  readonly value: string;
}

/** The real values the host reports for one open document. */
export interface ModelInfoFileSnapshot {
  readonly fields: ModelInfoFileFields;
  readonly custom: readonly ModelInfoCustomRow[];
}

/** One page draft: field text plus edited values of stored custom rows. */
export interface ModelInfoFileEditDraft {
  readonly fields: ModelInfoFileFields;
  readonly customValues: Readonly<Record<string, string>>;
}

export interface ModelInfoFilePlan {
  readonly commands: readonly string[];
  readonly errorKey: string | null;
  readonly changed: boolean;
}

const UNSAFE_TEXT = /["\u0000-\u001f\u007f]/;
const INVALID_KEY = 'concept.model_info.file.error.invalid';

function textOf(value: unknown): string {
  return typeof value === 'string' ? value : '';
}

function nonEmpty(value: unknown): string | null {
  const text = textOf(value);
  return text.trim().length > 0 ? text : null;
}

function customRowsOf(value: unknown): readonly ModelInfoCustomRow[] {
  if (!Array.isArray(value)) return [];
  const rows: ModelInfoCustomRow[] = [];
  for (const entry of value) {
    if (entry === null || typeof entry !== 'object') continue;
    const name = textOf((entry as { readonly name?: unknown }).name).trim();
    if (name.length === 0) continue;
    if (rows.some(row => row.name === name)) continue;
    rows.push({ name, value: textOf((entry as { readonly value?: unknown }).value) });
  }
  return rows;
}

/**
 * Normalize the host status for the File page. A missing document label means
 * there is no document; a missing `documentProperties` block is the host's
 * "nothing stored" form and seeds empty, writable fields instead of invented
 * values.
 */
export function modelInfoFileSnapshot(
  source: ModelInfoFileSource | null | undefined,
): ModelInfoFileSnapshot | null {
  if (nonEmpty(source?.documentLabel) === null) return null;
  const props = source?.documentProperties ?? null;
  return {
    fields: {
      title: textOf(props?.title),
      author: textOf(props?.author),
      subject: textOf(props?.subject),
      keywords: textOf(props?.keywords),
      comments: textOf(props?.comments),
    },
    custom: customRowsOf(props?.custom),
  };
}

/** Seed the editable draft from the real snapshot; absent fields are empty. */
export function modelInfoFileDraft(
  snapshot: ModelInfoFileSnapshot | null | undefined,
): ModelInfoFileEditDraft | null {
  if (!snapshot) return null;
  const customValues: Record<string, string> = {};
  for (const row of snapshot.custom) customValues[row.name] = row.value;
  return { fields: snapshot.fields, customValues };
}

/**
 * `DWGPROPS <FIELD> "<text>"`, with an explicit `""` to clear the field.
 * Returns `null` for a quote or control character the host grammar cannot
 * carry.
 */
export function modelInfoFileCommand(
  field: ModelInfoFileField,
  rawValue: unknown,
): string | null {
  const value = textOf(rawValue).trim();
  if (UNSAFE_TEXT.test(value)) return null;
  const token = value.length === 0 ? '""' : `"${value}"`;
  return `DWGPROPS ${field.toUpperCase()} ${token}`;
}

/**
 * `DWGPROPS CUSTOM "<name>" "<value>"`; an empty value removes the property.
 * Returns `null` for an empty name or text the host grammar cannot carry.
 */
export function modelInfoCustomCommand(rawName: unknown, rawValue: unknown): string | null {
  const name = textOf(rawName).trim();
  if (name.length === 0 || UNSAFE_TEXT.test(name)) return null;
  const value = textOf(rawValue).trim();
  if (UNSAFE_TEXT.test(value)) return null;
  const token = value.length === 0 ? '""' : `"${value}"`;
  return `DWGPROPS CUSTOM "${name}" ${token}`;
}

/**
 * The ordered `DWGPROPS` commands that turn the stored snapshot into the
 * draft. Only changed fields emit a command; the named fields come first in
 * display order, then the stored custom rows in their host order. Any text the
 * grammar cannot carry rejects the whole draft so no partial write starts.
 */
export function modelInfoFilePlan(
  current: ModelInfoFileSnapshot | null | undefined,
  draft: ModelInfoFileEditDraft | null | undefined,
): ModelInfoFilePlan | null {
  if (!current || !draft) return null;
  const commands: string[] = [];
  const invalid: ModelInfoFilePlan = { commands: [], errorKey: INVALID_KEY, changed: false };
  for (const field of MODEL_INFO_FILE_FIELDS) {
    const next = textOf(draft.fields[field.id]).trim();
    if (next === current.fields[field.id].trim()) continue;
    const line = modelInfoFileCommand(field.id, next);
    if (line === null) return invalid;
    commands.push(line);
  }
  for (const row of current.custom) {
    const edited = draft.customValues[row.name];
    if (edited === undefined) continue;
    const next = textOf(edited).trim();
    if (next === row.value.trim()) continue;
    const line = modelInfoCustomCommand(row.name, next);
    if (line === null) return invalid;
    commands.push(line);
  }
  return { commands, errorKey: null, changed: commands.length > 0 };
}

/** Whether the page may edit: a loaded document with a real status snapshot. */
export function modelInfoFileEditable(
  hasDocument: boolean,
  snapshot: ModelInfoFileSnapshot | null | undefined,
): boolean {
  return hasDocument && snapshot !== null && snapshot !== undefined;
}

/**
 * Whether Apply is unavailable: a busy submit, an uneditable page, no plan, a
 * local validation error or an unchanged draft all keep it disabled.
 */
export function modelInfoFileApplyDisabled(
  editable: boolean,
  plan: ModelInfoFilePlan | null,
  busy: boolean,
): boolean {
  return busy || !editable || plan === null || plan.errorKey !== null || !plan.changed;
}
