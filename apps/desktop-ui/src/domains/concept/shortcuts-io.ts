// Import/export model for Preferences > Shortcuts.
//
// The file is a small, readable JSON document holding only the user's custom
// bindings:
//
//   {
//     "version": 1,
//     "shortcuts": { "LINE": "x", "ERASE": "y" }
//   }
//
// Commands are sorted, `null` (cleared defaults) and untouched defaults are
// not exported, and keys are canonical. Importing replaces the whole override
// table with the file's contents (an empty object clears every custom
// binding), but only after the whole document passes strict validation; a
// rejected file leaves the live table alone. This module is pure: it does not
// read files, touch storage, or notify anyone. The page owns the file picker,
// download anchor and store call.
import { validateShortcutOverrides } from './shortcut-overrides.ts';
import type { ConceptShortcutOverrides, ShortcutEditError } from './shortcut-overrides.ts';

export const CONCEPT_SHORTCUTS_FILE_VERSION = 1;
export const CONCEPT_SHORTCUTS_FILE_NAME = 'yacr-shortcuts.json';
/** Inputs above this many UTF-16 code units are refused before parsing. */
export const CONCEPT_SHORTCUTS_IMPORT_MAX_LENGTH = 65536;

/** Why an import document was rejected (or the edit error it would raise). */
export type ShortcutImportError =
  | 'too_large'
  | 'invalid_json'
  | 'invalid_format'
  | 'unsupported_version'
  | ShortcutEditError;

export type ShortcutImportResult =
  | { readonly ok: true; readonly overrides: ConceptShortcutOverrides }
  | { readonly ok: false; readonly error: ShortcutImportError };

/**
 * Serialize the live override table as the readable export document. Only
 * string (custom) bindings are written; cleared defaults (`null`) and commands
 * without an override are omitted, command keys are sorted and the result is
 * stable for the same table. Invalid entries are dropped through the shared
 * validator so an exported file always imports cleanly.
 */
export function serializeShortcutExport(overrides: ConceptShortcutOverrides): string {
  const checked = validateShortcutOverrides(overrides);
  const shortcuts: Record<string, string> = {};
  if (checked.ok) {
    for (const command of Object.keys(checked.overrides).sort()) {
      const key = checked.overrides[command];
      if (typeof key === 'string') shortcuts[command] = key;
    }
  }
  return `${JSON.stringify({ version: CONCEPT_SHORTCUTS_FILE_VERSION, shortcuts }, null, 2)}\n`;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function hasOwn(record: object, key: string): boolean {
  return Object.prototype.hasOwnProperty.call(record, key);
}

/**
 * Parse and strictly validate one import document.
 *
 * The root must be a JSON object with only `version` (optional, but when
 * present it must be the supported version) and `shortcuts` (required object).
 * Each shortcut value must be a string or `null`; commands and keys go through
 * the same rules as interactive edits. Any unknown field, command, key,
 * version, malformed JSON or oversized input rejects the whole file.
 */
export function parseShortcutImport(raw: unknown): ShortcutImportResult {
  if (typeof raw !== 'string') return { ok: false, error: 'invalid_format' };
  if (raw.length > CONCEPT_SHORTCUTS_IMPORT_MAX_LENGTH) return { ok: false, error: 'too_large' };
  if (raw.trim() === '') return { ok: false, error: 'invalid_json' };
  let data: unknown;
  try {
    data = JSON.parse(raw);
  } catch {
    return { ok: false, error: 'invalid_json' };
  }
  if (!isRecord(data)) return { ok: false, error: 'invalid_format' };
  for (const field of Object.keys(data)) {
    if (field !== 'version' && field !== 'shortcuts') return { ok: false, error: 'invalid_format' };
  }
  if (hasOwn(data, 'version') && data.version !== CONCEPT_SHORTCUTS_FILE_VERSION) {
    return { ok: false, error: 'unsupported_version' };
  }
  if (!isRecord(data.shortcuts)) return { ok: false, error: 'invalid_format' };
  const checked = validateShortcutOverrides(data.shortcuts);
  if (!checked.ok) return { ok: false, error: checked.error };
  return { ok: true, overrides: checked.overrides };
}
