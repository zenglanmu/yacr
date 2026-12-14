// Drawing sheet management write lines.
//
// The host's typed `LAYOUT` grammar splits its arguments with
// `split_word` (whitespace), so `RENAME`/`COPY`/`DELETE` can address a name
// only as a single token. This module is the one place that turns a user-typed
// name into that token: it trims, bounds the length and rejects anything the
// grammar cannot carry (whitespace, a double quote, control characters). A
// rejected name yields `null`, which the panel reports before any IPC — a name
// with a space is never quoted or escaped into a line the grammar would
// mis-split.

/** The longest sheet name the panel will send (the host allows more). */
export const MAX_SHEET_NAME_LENGTH = 64;

/**
 * Normalise one sheet name for the typed `LAYOUT` grammar.
 *
 * Only ordinary leading/trailing spaces are trimmed; an empty result is invalid.
 * A `"`, a control character (including CR/LF/tab) or any whitespace other than
 * an ordinary space is rejected **before** trimming, so a pasted newline is not
 * silently turned into a valid name. Internal spaces are also rejected: the host
 * grammar cannot carry them. Returns the cleaned token, or `null`.
 */
export function safeSheetName(value: unknown): string | null {
  if (typeof value !== 'string') return null;
  // C0 and C1 controls (including CR, LF, tab and DEL) are never a name.
  if (/[\u0000-\u001f\u007f-\u009f]/.test(value)) return null;
  // Whitespace other than U+0020 (NBSP, other Unicode spaces, BOM, …).
  if (/[^\S ]/.test(value)) return null;
  if (value.includes('"')) return null;
  const name = value.trim();
  if (name === '') return null;
  if ([...name].length > MAX_SHEET_NAME_LENGTH) return null;
  // After the edge trim, any remaining space is internal and unrepresentable.
  if (name.includes(' ')) return null;
  return name;
}

/** `LAYOUT RENAME <old> <new>`, or `null` when either name is unsafe. */
export function renameSheetCommand(oldName: string, newName: string): string | null {
  const from = safeSheetName(oldName);
  const to = safeSheetName(newName);
  if (from === null || to === null) return null;
  return `LAYOUT RENAME ${from} ${to}`;
}

/** `LAYOUT COPY <source> <new-name>`, or `null` when either name is unsafe. */
export function copySheetCommand(sourceName: string, newName: string): string | null {
  const source = safeSheetName(sourceName);
  const target = safeSheetName(newName);
  if (source === null || target === null) return null;
  return `LAYOUT COPY ${source} ${target}`;
}

/** `LAYOUT DELETE <name>`, or `null` when the name is unsafe. */
export function deleteSheetCommand(name: string): string | null {
  const token = safeSheetName(name);
  return token === null ? null : `LAYOUT DELETE ${token}`;
}

/** The bare command that appends a fresh sheet. */
export function newSheetCommand(): 'NEWSHEET' {
  return 'NEWSHEET';
}
