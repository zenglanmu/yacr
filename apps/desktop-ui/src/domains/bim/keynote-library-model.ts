// The BIM keynote library panel's pure model: validation and command
// construction.
//
// The host owns the keynote key/text table and every refusal. These helpers
// only answer whether a key and its display text have a usable shape, how a
// host list entry is parsed and which command line the panel should dispatch:
//
//   * `KEYNOTEKEY ADD <key> <text...>`
//   * `KEYNOTEKEY DELETE <key>`
//
// The host's `cad_status.keynoteLibrary` projection carries `"Key = Text"`
// entries sorted by key (possibly missing or empty). Parsing those entries is
// read-only. No DOM, no React, no I/O, no imports and no local keynote store.

/** Longest keynote key the host accepts, in characters. */
export const KEYNOTE_LIBRARY_KEY_MAX_CHARS = 64;
/** Longest keynote display text the host accepts, in characters. */
export const KEYNOTE_LIBRARY_TEXT_MAX_CHARS = 128;
/** The i18n key shown when the key or display text is unusable. */
export const KEYNOTE_LIBRARY_INVALID_KEY = 'bim.keynotelib.invalid';

const CONTROL_CHARACTER = /[\u0000-\u001f\u007f-\u009f]/;
const WHITESPACE = /\s/u;

/**
 * Normalize one keynote key: trim the edges, then require 1..=64 characters
 * without control characters (`U+0000..=U+001F`, `U+007F..=U+009F`) and
 * without any internal whitespace (one single token). Letters, digits and
 * punctuation are accepted unchanged; the input's letter case is preserved.
 * A blank or unusable key returns null.
 */
export function normalizedKeynoteKey(key: string): string | null {
  const trimmed = key.trim();
  if (trimmed === '') return null;
  if ([...trimmed].length > KEYNOTE_LIBRARY_KEY_MAX_CHARS) return null;
  if (CONTROL_CHARACTER.test(trimmed)) return null;
  if (WHITESPACE.test(trimmed)) return null;
  return trimmed;
}

/**
 * Normalize one keynote display text: trim the edges, then require 1..=128
 * characters without control characters (`U+0000..=U+001F`,
 * `U+007F..=U+009F`). Inner spaces are kept verbatim; the host joins the
 * command's remainder tokens with single spaces. A blank or unusable text
 * returns null.
 */
export function normalizedKeynoteText(text: string): string | null {
  const trimmed = text.trim();
  if (trimmed === '') return null;
  if (CONTROL_CHARACTER.test(trimmed)) return null;
  if ([...trimmed].length > KEYNOTE_LIBRARY_TEXT_MAX_CHARS) return null;
  return trimmed;
}

/**
 * `KEYNOTEKEY ADD <key> <text...>`, or null when either the key or the
 * display text is unusable. The text is the trailing remainder (inner spaces
 * are part of it and no quotes are added). The host still owns the
 * authoritative validation and the refusal sentence.
 */
export function keynoteKeyAddCommand(key: string, text: string): string | null {
  const normalizedKey = normalizedKeynoteKey(key);
  if (normalizedKey === null) return null;
  const normalizedText = normalizedKeynoteText(text);
  if (normalizedText === null) return null;
  return `KEYNOTEKEY ADD ${normalizedKey} ${normalizedText}`;
}

/**
 * `KEYNOTEKEY DELETE <key>`, or null when the key is unusable. The display
 * text is irrelevant to deletion; the host still owns the authoritative
 * validation and the refusal sentence.
 */
export function keynoteKeyDeleteCommand(key: string): string | null {
  const normalizedKey = normalizedKeynoteKey(key);
  if (normalizedKey === null) return null;
  return `KEYNOTEKEY DELETE ${normalizedKey}`;
}

/**
 * Extract the key from one host list entry (`"Key = Text"`): the trimmed text
 * before the first `=`, falling back to the whole trimmed entry when no `=`
 * is present. Returns null when the extracted key is unusable.
 */
export function keynoteKeyEntry(entry: string): string | null {
  if (typeof entry !== 'string') return null;
  const equals = entry.indexOf('=');
  const candidate = equals < 0 ? entry : entry.slice(0, equals);
  return normalizedKeynoteKey(candidate);
}

/**
 * Extract the display text from one host list entry (`"Key = Text"`): the
 * normalized text after the first `=`, or null when there is no `=` or the
 * text is unusable. The key part is not re-checked here; callers pair this
 * with `keynoteKeyEntry` so a pick only fills both fields for a usable entry.
 */
export function keynoteEntryText(entry: string): string | null {
  if (typeof entry !== 'string') return null;
  const equals = entry.indexOf('=');
  if (equals < 0) return null;
  return normalizedKeynoteText(entry.slice(equals + 1));
}

/**
 * The i18n key for an unusable key/text pair, or null when both the key and
 * the display text are usable. The panel disables ADD/UPDATE when either
 * input fails and DELETE when the key fails. When `text` is omitted only the
 * key is checked, so a key-only caller can reuse the same gate.
 */
export function keynoteKeyError(key: string, text?: string): string | null {
  if (normalizedKeynoteKey(key) === null) return KEYNOTE_LIBRARY_INVALID_KEY;
  if (text !== undefined && normalizedKeynoteText(text) === null) {
    return KEYNOTE_LIBRARY_INVALID_KEY;
  }
  return null;
}
