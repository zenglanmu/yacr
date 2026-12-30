// The BIM phasing panel's pure model: validation and command construction.
//
// The host owns the document table (`tables/phases.json`) and every refusal;
// these helpers only answer whether the typed phase name has a usable shape.
// No DOM, no React, no I/O and no local phase store.

/** Longest phase name the host accepts, in characters. */
export const PHASING_NAME_MAX_CHARS = 64;
/** The i18n key shown when the phase name is unusable. */
export const PHASING_INVALID_KEY = 'bim.phasing.invalid';

/**
 * Normalize one phase name: trim the edges, then require 1..=64 characters
 * without control characters. A blank or unusable name returns null.
 */
export function normalizedPhasingName(name: string): string | null {
  const trimmed = name.trim();
  if (trimmed === '') return null;
  if ([...trimmed].length > PHASING_NAME_MAX_CHARS) return null;
  for (let index = 0; index < trimmed.length; index += 1) {
    const code = trimmed.charCodeAt(index);
    if (code < 0x20 || (code >= 0x7f && code <= 0x9f)) return null;
  }
  return trimmed;
}

/**
 * `PHASING <name>`, or null for an unusable name.
 *
 * The host still owns the authoritative validation and the refusal sentence.
 */
export function phasingCommand(name: string): string | null {
  const normalized = normalizedPhasingName(name);
  return normalized === null ? null : `PHASING ${normalized}`;
}

/** The i18n key for the first invalid input, or null when the name is usable. */
export function phasingInputError(name: string): string | null {
  return phasingCommand(name) === null ? PHASING_INVALID_KEY : null;
}
