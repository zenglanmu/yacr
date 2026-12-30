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
 * Whether the trimmed name ends in a standalone `ASSIGN` token (any ASCII
 * case). The host parser reads a trailing `ASSIGN` on the command line as the
 * assign flag, so a name like this would silently become an assign request
 * when the checkbox is unticked.
 */
function endsWithAssignToken(name: string): boolean {
  return /(?:^|\s)assign$/i.test(name);
}

/**
 * `WORKSETS <name>` or `WORKSETS <name> ASSIGN`, or null for an unusable name.
 *
 * A name whose last token is `ASSIGN` is unusable while the assign box is
 * unticked: the host would read the name's own token as the flag and assign
 * the selection instead of setting that workset name. With the box ticked the
 * extra `ASSIGN` keeps the name intact (`<name> ASSIGN ASSIGN`). The host still
 * owns the authoritative validation and the refusal sentence.
 */
export function worksetsCommand(input: WorksetsInput): string | null {
  const normalized = normalizedWorksetsName(input.name);
  if (normalized === null) return null;
  if (!input.assign && endsWithAssignToken(normalized)) return null;
  return input.assign ? `WORKSETS ${normalized} ASSIGN` : `WORKSETS ${normalized}`;
}

/**
 * The i18n key for an unusable workset name, or null when the name is usable.
 * `assign` mirrors `worksetsCommand`: a trailing `ASSIGN` token is only
 * accepted when the assign box is ticked.
 */
export function worksetsNameError(name: string, assign = false): string | null {
  const normalized = normalizedWorksetsName(name);
  if (normalized === null) return WORKSETS_INVALID_KEY;
  if (!assign && endsWithAssignToken(normalized)) return WORKSETS_INVALID_KEY;
  return null;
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
