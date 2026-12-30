// The BIM design options panel's pure model: validation and command construction.
//
// The host owns design-option storage, the active option, assignment and every
// refusal; these helpers only answer whether the typed option name has a usable
// shape and which command line the panel should dispatch. No DOM, no React, no
// I/O and no local option store.

/** The design options panel's two inputs. `assign` is the "assign to selection" tick. */
export interface DesignOptionsInput {
  readonly name: string;
  readonly assign: boolean;
}

/** Longest design option name the host accepts, in characters. */
export const DESIGN_OPTIONS_NAME_MAX_CHARS = 64;
/** The i18n key shown when the design option name is unusable. */
export const DESIGN_OPTIONS_INVALID_KEY = 'bim.designoptions.invalid';

/**
 * Whether the trimmed name ends in a standalone `ASSIGN` token.
 *
 * The host reads a trailing `ASSIGN` (case-insensitive) as the assign flag of
 * `DESIGNOPTIONS <name> [ASSIGN]`, so a name whose last whitespace-separated
 * token is `ASSIGN` cannot be expressed on the command line. The panel rejects
 * it instead of dispatching a line the host would misparse. Names such as
 * `myASSIGN` have no standalone token and stay usable.
 */
function endsWithAssignToken(trimmed: string): boolean {
  return /(?:^|\s)ASSIGN$/i.test(trimmed);
}

/**
 * Normalize one design option name: trim the edges, then require 1..=64
 * characters without control characters (0x00-0x1f, 0x7f-0x9f) and without a
 * trailing standalone `ASSIGN` token. Inner spaces and the input's letter case
 * are preserved. A blank or unusable name returns null.
 */
export function normalizedDesignOptionName(name: string): string | null {
  const trimmed = name.trim();
  if (trimmed === '') return null;
  if ([...trimmed].length > DESIGN_OPTIONS_NAME_MAX_CHARS) return null;
  for (let index = 0; index < trimmed.length; index += 1) {
    const code = trimmed.charCodeAt(index);
    if (code < 0x20 || (code >= 0x7f && code <= 0x9f)) return null;
  }
  if (endsWithAssignToken(trimmed)) return null;
  return trimmed;
}

/**
 * `DESIGNOPTIONS <name>` or `DESIGNOPTIONS <name> ASSIGN`, or null for an
 * unusable name.
 *
 * The whole trimmed name is the argument (inner spaces are part of it and no
 * quotes are added). The host still owns the authoritative validation and the
 * refusal sentence.
 */
export function designOptionsCommand(input: DesignOptionsInput): string | null {
  const normalized = normalizedDesignOptionName(input.name);
  if (normalized === null) return null;
  return input.assign
    ? `DESIGNOPTIONS ${normalized} ASSIGN`
    : `DESIGNOPTIONS ${normalized}`;
}

/** The i18n key for an unusable design option name, or null when it is usable. */
export function designOptionNameError(name: string): string | null {
  return normalizedDesignOptionName(name) === null ? DESIGN_OPTIONS_INVALID_KEY : null;
}
