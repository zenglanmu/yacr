// The BIM assembly panel's pure model: validation and command construction.
//
// The host owns the current selection, the assembly semantics and every
// refusal. These helpers only answer whether the typed assembly name has a
// usable shape and build the typed line:
//
//   * `ASSEMBLY <name...>` (the name trimmed, 1..=64 characters, no control
//     characters 0x00-0x1f or 0x7f-0x9f, spaces kept verbatim, never quoted)
//
// No DOM, no React, no I/O, no local selection or status store and no command
// parser import.

/** Longest assembly name the host accepts, in characters. */
export const ASSEMBLY_NAME_MAX_CHARS = 64;

/** The i18n key shown when the assembly name is unusable. */
export const ASSEMBLY_INVALID_KEY = 'bim.assembly.invalid';

/**
 * Normalize one assembly name: trim the edges, then require 1..=64 characters
 * without control characters (`0x00-0x1f`, `0x7f-0x9f`). A blank or unusable
 * name returns null; inner spaces and the input case are preserved.
 */
export function normalizedAssemblyName(name: string): string | null {
  const trimmed = name.trim();
  if (trimmed === '') return null;
  if ([...trimmed].length > ASSEMBLY_NAME_MAX_CHARS) return null;
  for (const char of trimmed) {
    const code = char.codePointAt(0) ?? 0;
    if (code < 0x20 || (code >= 0x7f && code <= 0x9f)) return null;
  }
  return trimmed;
}

/**
 * `ASSEMBLY <name...>`, or null for an unusable name.
 *
 * The line carries the trimmed name without quotes. The host still owns the
 * authoritative name validation, the selection check and the refusal sentence.
 */
export function assemblyCommand(name: string): string | null {
  const normalized = normalizedAssemblyName(name);
  return normalized === null ? null : `ASSEMBLY ${normalized}`;
}

/** The i18n key for an unusable name, or null when the name is usable. */
export function assemblyInputError(name: string): string | null {
  return assemblyCommand(name) === null ? ASSEMBLY_INVALID_KEY : null;
}
