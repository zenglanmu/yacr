// Pure data helpers for the Model Info File page.
//
// The page edits the document summary metadata the host stores through the
// real `DWGPROPS` grammar: the five named summary fields and the document's
// custom string properties. Values travel as quoted tokens, which the host
// tokenizer joins verbatim; an empty quoted token clears a named field or
// removes a custom property. That grammar has no escape for a double quote or
// a control character, so such text is refused locally before any command is
// sent. Nothing here keeps a second copy of the document: the page seeds its
// draft from `cad_status.documentProperties`, and the host's next status is the
// confirmation.
//
// A custom row can be edited, removed (`CUSTOM "<name>" ""`) or added
// (`CUSTOM "<name>" "<value>"`). The host keeps custom properties in a map
// keyed by the trimmed name and inserts on write, so an existing name is an
// overwrite. The add form therefore rejects a name that is already visible:
// the existing row above is the one place to change that property, and the
// page never silently overwrites it. Marking a stored row for removal and then
// adding the same name is an explicit restore/update and emits one write.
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

/**
 * One page draft: field text, edited values of stored custom rows, stored
 * rows marked for removal, and new rows waiting to be written.
 */
export interface ModelInfoFileEditDraft {
  readonly fields: ModelInfoFileFields;
  readonly customValues: Readonly<Record<string, string>>;
  readonly removed: readonly string[];
  readonly added: readonly ModelInfoCustomRow[];
}

export interface ModelInfoFilePlan {
  readonly commands: readonly string[];
  readonly errorKey: string | null;
  readonly changed: boolean;
}

/** Result of staging one new custom property row in the draft. */
export type ModelInfoCustomAddResult =
  | { readonly ok: true; readonly draft: ModelInfoFileEditDraft }
  | { readonly ok: false; readonly errorKey: string };

const UNSAFE_TEXT = /["\u0000-\u001f\u007f]/;
const INVALID_KEY = 'concept.model_info.file.error.invalid';
const NAME_REQUIRED_KEY = 'concept.model_info.file.error.name_required';
const NAME_INVALID_KEY = 'concept.model_info.file.error.name_invalid';
const DUPLICATE_KEY = 'concept.model_info.file.error.duplicate';
const VALUE_REQUIRED_KEY = 'concept.model_info.file.error.value_required';
const VALUE_INVALID_KEY = 'concept.model_info.file.error.value_invalid';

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
  return { fields: snapshot.fields, customValues, removed: [], added: [] };
}

function removedOf(draft: ModelInfoFileEditDraft): readonly string[] {
  return Array.isArray(draft.removed) ? draft.removed : [];
}

function addedOf(draft: ModelInfoFileEditDraft): readonly ModelInfoCustomRow[] {
  return Array.isArray(draft.added) ? draft.added : [];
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
 * Stage a new custom property in the draft. The host command needs a non-empty
 * name and value (an empty value would remove instead of add) and cannot carry
 * quotes or control characters. A name already visible in the list is refused
 * instead of silently overwriting the host map; a stored row marked for
 * removal is restored with the new value, which emits a single update.
 * Names compare exactly like the host's map keys (case-sensitive).
 */
export function modelInfoAddCustom(
  snapshot: ModelInfoFileSnapshot,
  draft: ModelInfoFileEditDraft,
  rawName: unknown,
  rawValue: unknown,
): ModelInfoCustomAddResult {
  const name = textOf(rawName).trim();
  if (name.length === 0) return { ok: false, errorKey: NAME_REQUIRED_KEY };
  if (UNSAFE_TEXT.test(name)) return { ok: false, errorKey: NAME_INVALID_KEY };
  const value = textOf(rawValue).trim();
  if (value.length === 0) return { ok: false, errorKey: VALUE_REQUIRED_KEY };
  if (UNSAFE_TEXT.test(value)) return { ok: false, errorKey: VALUE_INVALID_KEY };

  const removed = removedOf(draft);
  const added = addedOf(draft);
  if (added.some(row => row.name === name)) return { ok: false, errorKey: DUPLICATE_KEY };
  if (snapshot.custom.some(row => row.name === name)) {
    if (!removed.includes(name)) return { ok: false, errorKey: DUPLICATE_KEY };
    return {
      ok: true,
      draft: {
        ...draft,
        customValues: { ...draft.customValues, [name]: value },
        removed: removed.filter(entry => entry !== name),
        added,
      },
    };
  }
  return { ok: true, draft: { ...draft, added: [...added, { name, value }] } };
}

/**
 * Mark one stored custom row for removal, or drop one staged new row. A name
 * that is in neither list leaves the draft untouched (no invented row).
 */
export function modelInfoRemoveCustom(
  snapshot: ModelInfoFileSnapshot,
  draft: ModelInfoFileEditDraft,
  rawName: unknown,
): ModelInfoFileEditDraft {
  const name = textOf(rawName);
  const added = addedOf(draft);
  if (added.some(row => row.name === name)) {
    return { ...draft, added: added.filter(row => row.name !== name) };
  }
  if (!snapshot.custom.some(row => row.name === name)) return draft;
  const removed = removedOf(draft);
  if (removed.includes(name)) return draft;
  return { ...draft, removed: [...removed, name] };
}

/** Undo a staged removal of one stored row; other names leave the draft alone. */
export function modelInfoRestoreCustom(
  draft: ModelInfoFileEditDraft,
  rawName: unknown,
): ModelInfoFileEditDraft {
  const removed = removedOf(draft);
  const name = textOf(rawName);
  if (!removed.includes(name)) return draft;
  return { ...draft, removed: removed.filter(entry => entry !== name) };
}

/**
 * The ordered `DWGPROPS` commands that turn the stored snapshot into the
 * draft. Only changed fields emit a command; the named fields come first in
 * display order, then the stored custom rows in their host order (a removed
 * row writes the empty value that removes it; an edited row writes its new
 * value), then staged new rows in the order they were added. Any text the
 * grammar cannot carry rejects the whole draft so no partial write starts. A
 * staged row without a name or value is never sent as a remove command.
 */
export function modelInfoFilePlan(
  current: ModelInfoFileSnapshot | null | undefined,
  draft: ModelInfoFileEditDraft | null | undefined,
): ModelInfoFilePlan | null {
  if (!current || !draft) return null;
  const commands: string[] = [];
  const invalid: ModelInfoFilePlan = { commands: [], errorKey: INVALID_KEY, changed: false };
  const removed = new Set(removedOf(draft));
  for (const field of MODEL_INFO_FILE_FIELDS) {
    const next = textOf(draft.fields[field.id]).trim();
    if (next === current.fields[field.id].trim()) continue;
    const line = modelInfoFileCommand(field.id, next);
    if (line === null) return invalid;
    commands.push(line);
  }
  for (const row of current.custom) {
    if (removed.has(row.name)) {
      const line = modelInfoCustomCommand(row.name, '');
      if (line === null) return invalid;
      commands.push(line);
      continue;
    }
    const edited = draft.customValues[row.name];
    if (edited === undefined) continue;
    const next = textOf(edited).trim();
    if (next === row.value.trim()) continue;
    const line = modelInfoCustomCommand(row.name, next);
    if (line === null) return invalid;
    commands.push(line);
  }
  for (const row of addedOf(draft)) {
    const name = textOf(row.name).trim();
    const value = textOf(row.value).trim();
    if (name.length === 0 || value.length === 0) return invalid;
    const line = modelInfoCustomCommand(name, value);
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
