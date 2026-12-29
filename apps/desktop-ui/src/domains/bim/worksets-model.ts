// The BIM worksets panel's pure model: validation and command construction.
//
// The host owns the document table (`tables/worksets.json`) and every refusal;
// these helpers only answer whether the typed workset name has a usable shape
// and build the `WORKSETS` / `SYNC` / `RELOADLATEST` lines. No DOM, no React,
// no I/O and no local workset store.

/** Longest workset name the host accepts, in characters. */
export const WORKSETS_NAME_MAX_CHARS = 64;
/** The i18n key shown when the typed workset name is unusable. */
export const WORKSETS_INVALID_KEY = 'bim.worksets.invalid';
/** The command that records a local sync checkpoint. */
export const WORKSETS_SYNC_COMMAND = 'SYNC';
/** The command that rolls back to the last local sync checkpoint. */
export const WORKSETS_RELOAD_COMMAND = 'RELOADLATEST';

/**
 * Normalize one workset name: trim the edges, then require 1..=64 characters
 * without control characters. A blank or unusable name returns null.
 */
export function normalizedWorksetsName(name: string): string | null {
  const trimmed = name.trim();
  if (trimmed === '') return null;
  if ([...trimmed].length > WORKSETS_NAME_MAX_CHARS) return null;
  for (let index = 0; index < trimmed.length; index += 1) {
    const code = trimmed.charCodeAt(index);
    if (code < 0x20 || code === 0x7f) return null;
  }
  return trimmed;
}

/**
 * `WORKSETS <name>` or `WORKSETS <name> ASSIGN`, or null for an unusable name.
 *
 * The host still owns the authoritative validation and the refusal sentence.
 */
export function worksetsCommand(name: string, assign: boolean): string | null {
  const normalized = normalizedWorksetsName(name);
  if (normalized === null) return null;
  return assign ? `WORKSETS ${normalized} ASSIGN` : `WORKSETS ${normalized}`;
}

/** The i18n key for an unusable workset name, or null when it is usable. */
export function worksetsInputError(name: string): string | null {
  return normalizedWorksetsName(name) === null ? WORKSETS_INVALID_KEY : null;
}
