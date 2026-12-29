// The BIM worksets panel's pure model: validation and command construction.
//
// The host owns workset storage, the active workset and every refusal; these
// helpers only answer whether the typed workset name has a usable shape and
// which command line the panel should dispatch. No DOM, no React, no I/O and
// no local workset store.

/** The worksets panel's two inputs. `assign` is the "assign to selection" tick. */
export interface WorksetsInput {
  readonly name: string;
  readonly assign: boolean;
}

/** Longest workset name the host accepts, in characters. */
export const WORKSETS_NAME_MAX_CHARS = 64;
/** The i18n key shown when the workset name is unusable. */
export const WORKSETS_INVALID_KEY = 'bim.worksets.invalid';

/**
 * Normalize one workset name: trim the edges, then require 1..=64 characters
 * without control characters (0x00-0x1f, 0x7f-0x9f). Inner spaces and the
 * input's letter case are preserved. A blank or unusable name returns null.
 */
export function normalizedWorksetsName(name: string): string | null {
  const trimmed = name.trim();
  if (trimmed === '') return null;
  if ([...trimmed].length > WORKSETS_NAME_MAX_CHARS) return null;
  for (let index = 0; index < trimmed.length; index += 1) {
    const code = trimmed.charCodeAt(index);
    if (code < 0x20 || (code >= 0x7f && code <= 0x9f)) return null;
  }
  return trimmed;
}

/**
 * `WORKSETS <name>` or `WORKSETS <name> ASSIGN`, or null for an unusable name.
 *
 * The host still owns the authoritative validation and the refusal sentence.
 */
export function worksetsCommand(input: WorksetsInput): string | null {
  const normalized = normalizedWorksetsName(input.name);
  if (normalized === null) return null;
  return input.assign ? `WORKSETS ${normalized} ASSIGN` : `WORKSETS ${normalized}`;
}

/** The i18n key for an unusable workset name, or null when the name is usable. */
export function worksetsNameError(name: string): string | null {
  return normalizedWorksetsName(name) === null ? WORKSETS_INVALID_KEY : null;
}

/**
 * `SYNC`. The host decides whether a workset is configured; the panel keeps
 * the button clickable and never fakes a local sync state.
 */
export function worksetsSyncCommand(): string {
  return 'SYNC';
}

/**
 * `RELOADLATEST`. As with sync, the host owns the configured-workset check.
 */
export function worksetsReloadCommand(): string {
  return 'RELOADLATEST';
}
