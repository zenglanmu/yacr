// Drawing Properties dialog model (pure data, no React/DOM).
//
// The dialog reads the host's `cad_status.documentProperties` block (the
// drawing header's DocumentMetadata projected verbatim) and writes one field at
// a time through the existing `DWGPROPS <FIELD> <text>` / `DWGPROPS CUSTOM`
// command grammar. Nothing here stores a second copy of the document: the draft
// lives in the dialog, and the host's next status is the confirmation.
import type { CadDocumentProperties } from '../cad/cad-status-shape.ts';

export type DrawingPropertyField = 'title' | 'author' | 'subject' | 'keywords' | 'comments';

/**
 * The official Drawing Properties tab order: General, Summary, Statistics,
 * Custom. General and Statistics have no host data model and render read-only
 * `Not modelled` placeholders; Summary and Custom are real.
 */
export type DrawingPropertyTab = 'general' | 'summary' | 'statistics' | 'custom';

export const DRAWING_PROPERTY_TABS: readonly DrawingPropertyTab[] = Object.freeze([
  'general', 'summary', 'statistics', 'custom',
]);

/** The five editable Summary fields, in the official AutoCAD 2024 order. */
export const DRAWING_PROPERTY_FIELDS: readonly DrawingPropertyField[] = Object.freeze([
  'title', 'subject', 'author', 'keywords', 'comments',
]);

/** The official Summary field that the host does not model (disabled + pending). */
export const DRAWING_PROPERTY_SUMMARY_PENDING_FIELDS: readonly string[] = Object.freeze([
  'hyperlink_base',
]);

/** The official General tab field labels, all read-only placeholders here. */
export const DRAWING_PROPERTY_GENERAL_FIELDS: readonly string[] = Object.freeze([
  'file_name', 'type', 'location', 'size', 'msdos_name', 'created', 'modified', 'accessed',
]);

/** The official General tab Attributes checkboxes (read-only placeholders). */
export const DRAWING_PROPERTY_GENERAL_ATTRIBUTES: readonly string[] = Object.freeze([
  'read_only', 'hidden', 'archive', 'system',
]);

/** The official Statistics tab field labels, all read-only placeholders here. */
export const DRAWING_PROPERTY_STATISTICS_FIELDS: readonly string[] = Object.freeze([
  'created', 'modified', 'last_saved_by', 'revision_number', 'total_editing_time',
]);

export type DrawingPropertyFields = Readonly<Record<DrawingPropertyField, string>>;

export interface DrawingCustomProperty {
  readonly name: string;
  readonly value: string;
}

export interface DrawingPropertiesSnapshot {
  readonly fields: DrawingPropertyFields;
  readonly custom: readonly DrawingCustomProperty[];
}

export interface DrawingPropertiesInput {
  readonly fields: DrawingPropertyFields;
  /** Edited values for existing custom rows, keyed by property name. */
  readonly customValues: Readonly<Record<string, string>>;
  readonly added: readonly DrawingCustomProperty[];
  readonly removed: readonly string[];
}

export interface DrawingPropertiesPlan {
  readonly lines: readonly string[];
  readonly errorKey: string | null;
}

/** Whether typed text is the bare `DWGPROPS` dialog selector. */
export function isDrawingPropertiesDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'DWGPROPS';
}

function textOf(value: unknown): string {
  return typeof value === 'string' ? value : '';
}

/** Normalize the optional status block, tolerating an older host's omission. */
export function drawingPropertiesSnapshot(
  status: { readonly documentProperties?: CadDocumentProperties | null } | null | undefined,
): DrawingPropertiesSnapshot {
  const raw = status?.documentProperties ?? null;
  const customRaw = Array.isArray(raw?.custom) ? raw.custom : [];
  const custom = customRaw
    .filter(row => row !== null && typeof row === 'object'
      && typeof row.name === 'string' && row.name.trim().length > 0
      && typeof row.value === 'string')
    .map(row => ({ name: row.name, value: row.value }));
  return {
    fields: {
      title: textOf(raw?.title),
      author: textOf(raw?.author),
      subject: textOf(raw?.subject),
      keywords: textOf(raw?.keywords),
      comments: textOf(raw?.comments),
    },
    custom,
  };
}

export function drawingPropertyFieldKey(field: DrawingPropertyField): string {
  return `drawing_properties.field.${field}`;
}

/** Catalog key for one tab label. */
export function drawingPropertyTabLabelKey(tab: DrawingPropertyTab): string {
  return `drawing_properties.tab.${tab}`;
}

/**
 * Catalog key for one read-only placeholder label (General fields, Statistics
 * fields, hyperlink base and the Attributes checkboxes). These are real
 * official labels with no host value behind them.
 */
export function drawingPropertyLabelKey(field: string): string {
  return `drawing_properties.field.${field}`;
}

const UNSAFE_VALUE = /["\u0000-\u001f\u007f]/;
const UNSAFE_NAME = /["\u0000-\u001f\u007f]/;

/** `DWGPROPS <FIELD> <text>`, with an explicit `""` for a clear. */
export function drawingPropertyCommand(field: DrawingPropertyField, rawValue: unknown): string | null {
  const value = String(rawValue ?? '');
  if (UNSAFE_VALUE.test(value)) return null;
  const trimmed = value.trim();
  const token = trimmed.length === 0 ? '""' : trimmed;
  return `DWGPROPS ${field.toUpperCase()} ${token}`;
}

/** `DWGPROPS CUSTOM <name> <value>`, quoting spaced names; empty value removes. */
export function customPropertyCommand(rawName: unknown, rawValue: unknown): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0 || UNSAFE_NAME.test(name)) return null;
  const value = String(rawValue ?? '');
  if (UNSAFE_VALUE.test(value)) return null;
  const nameToken = /\s/.test(name) ? `"${name}"` : name;
  const trimmed = value.trim();
  const valueToken = trimmed.length === 0 ? '""' : trimmed;
  return `DWGPROPS CUSTOM ${nameToken} ${valueToken}`;
}

/** Local validation for a new custom property name. */
export function customPropertyNameErrorKey(
  rawName: unknown,
  existingNames: readonly string[] = [],
): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0) return 'drawing_properties.error.name_required';
  if (UNSAFE_NAME.test(name)) return 'drawing_properties.error.name_invalid';
  const lower = name.toLowerCase();
  if (existingNames.some(existing => existing.trim().toLowerCase() === lower)) {
    return 'drawing_properties.error.duplicate';
  }
  return null;
}

/**
 * Local validation for the Add Custom Property dialog: a unique, tokenizer-safe
 * name and a value the `DWGPROPS CUSTOM` grammar can carry. An empty value is
 * valid (the host stores an empty string); quotes/control characters are not.
 */
export function customPropertyDraftErrorKey(
  rawName: unknown,
  rawValue: unknown,
  existingNames: readonly string[] = [],
): string | null {
  const nameError = customPropertyNameErrorKey(rawName, existingNames);
  if (nameError !== null) return nameError;
  if (customPropertyCommand(rawName, rawValue) === null) {
    return 'drawing_properties.error.quotes';
  }
  return null;
}

/** The ordered commands needed to turn `current` into `input`. */
export function drawingPropertiesPlan(
  current: DrawingPropertiesSnapshot,
  input: DrawingPropertiesInput,
): DrawingPropertiesPlan {
  const lines: string[] = [];
  for (const field of DRAWING_PROPERTY_FIELDS) {
    const next = input.fields[field].trim();
    if (next === current.fields[field].trim()) continue;
    const line = drawingPropertyCommand(field, next);
    if (line === null) return { lines: [], errorKey: 'drawing_properties.error.quotes' };
    lines.push(line);
  }
  const removed = new Set(input.removed);
  for (const name of input.removed) {
    const line = customPropertyCommand(name, '');
    if (line === null) return { lines: [], errorKey: 'drawing_properties.error.name_invalid' };
    lines.push(line);
  }
  for (const row of current.custom) {
    if (removed.has(row.name)) continue;
    const edited = input.customValues[row.name];
    if (edited === undefined) continue;
    const next = edited.trim();
    if (next === row.value.trim()) continue;
    const line = customPropertyCommand(row.name, next);
    if (line === null) return { lines: [], errorKey: 'drawing_properties.error.quotes' };
    lines.push(line);
  }
  for (const row of input.added) {
    const line = customPropertyCommand(row.name, row.value);
    if (line === null) return { lines: [], errorKey: 'drawing_properties.error.name_invalid' };
    lines.push(line);
  }
  return { lines, errorKey: null };
}
