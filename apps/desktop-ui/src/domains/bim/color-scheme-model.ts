// The BIM color scheme panel's pure model: validation and command construction.
//
// The host owns the document table (`tables/color-schemes.json`) and every
// refusal; these helpers only answer whether the typed rule has a usable shape
// and build the `COLORSCHEME` line. No DOM, no React, no I/O and no local
// scheme store.

/** Longest rule label the host accepts, in characters. */
export const COLOR_SCHEME_LABEL_MAX_CHARS = 32;
/** Largest area bound the host accepts (exclusive upper end). */
export const COLOR_SCHEME_MAX_AREA = 1_000_000_000;
/** The i18n key shown when the typed rule is unusable. */
export const COLOR_SCHEME_INVALID_KEY = 'bim.colorscheme.invalid';

/** Raw text fields of one area color scheme rule. */
export interface ColorSchemeInput {
  label: string;
  min: string;
  max: string;
  color: string;
}

/**
 * Normalize one rule label: trim the edges, then require 1..=32 characters
 * without control characters. A blank or unusable label returns null.
 */
export function normalizedColorSchemeLabel(label: string): string | null {
  const trimmed = label.trim();
  if (trimmed === '') return null;
  const chars = [...trimmed];
  if (chars.length > COLOR_SCHEME_LABEL_MAX_CHARS) return null;
  for (const char of chars) {
    const code = char.codePointAt(0) ?? 0;
    if (code < 0x20 || (code >= 0x7f && code <= 0x9f)) return null;
  }
  return trimmed;
}

/**
 * Normalize one color: accept `#RRGGBB` or `RRGGBB`, case-insensitively, and
 * answer uppercase `#RRGGBB`. Anything else returns null.
 */
export function normalizedColorSchemeColor(color: string): string | null {
  const raw = color.trim();
  const hex = raw.startsWith('#') ? raw.slice(1) : raw;
  if (!/^[0-9a-fA-F]{6}$/.test(hex)) return null;
  return `#${hex.toUpperCase()}`;
}

function parseAreaBound(text: string): number | null {
  const trimmed = text.trim();
  if (trimmed === '') return null;
  const value = Number(trimmed);
  if (!Number.isFinite(value)) return null;
  if (value < 0 || value > COLOR_SCHEME_MAX_AREA) return null;
  return value;
}

/**
 * `COLORSCHEME <label> <min> <max> <color>`, or null for an unusable rule.
 *
 * The host still owns the authoritative validation and the refusal sentence.
 */
export function colorSchemeCommand(input: ColorSchemeInput): string | null {
  const label = normalizedColorSchemeLabel(input.label);
  if (label === null) return null;
  const min = parseAreaBound(input.min);
  const max = parseAreaBound(input.max);
  if (min === null || max === null || !(min < max)) return null;
  const color = normalizedColorSchemeColor(input.color);
  if (color === null) return null;
  return `COLORSCHEME ${label} ${min} ${max} ${color}`;
}

/** The i18n key for the first invalid input, or null when the rule is usable. */
export function colorSchemeInputError(input: ColorSchemeInput): string | null {
  return colorSchemeCommand(input) === null ? COLOR_SCHEME_INVALID_KEY : null;
}
