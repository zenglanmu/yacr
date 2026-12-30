// The BIM placement-tables panel's pure model: validation and command construction.
//
// The host owns the table geometry, the paper/model-space semantics and every
// refusal. These helpers only answer whether the typed x/y coordinates and
// optional title have a usable shape and build the typed line:
//
//   * `SCHEDULE <x> <y> [title]`
//   * `LEGEND <x> <y> [title]`
//
// The optional title is trimmed and appended verbatim (it may contain spaces)
// only when non-empty; the numeric tokens stay in front. No DOM, no React, no
// I/O, no local file access and no command-parser import.

/** The placement tables panel's raw field text. */
export interface PlacementTablesInput {
  readonly x: string;
  readonly y: string;
  readonly title: string;
}

/** The i18n key shown when the typed X/Y coordinates are unusable. */
export const PLACEMENT_TABLES_INVALID_KEY = 'bim.placement.tables.invalid';

/** The i18n key shown when the optional title carries illegal characters. */
export const PLACEMENT_TABLES_TITLE_INVALID_KEY = 'bim.placement.tables.title_invalid';

const SIGNED_DECIMAL = /^[+-]?[0-9]+(\.[0-9]+)?$/;
const CONTROL_CHARS = /[\u0000-\u001f\u007f-\u009f]/;

/**
 * Whether `text` is one finite signed decimal (`1`, `-2`, `+3.5`, `0.25`).
 *
 * Mirrors the command grammar's `isSignedDecimal`: no exponent, no bare
 * `.`/`1.`, no whitespace inside the token and no value that overflows to
 * `Infinity`. Callers trim the raw field first.
 */
export function isSignedDecimalText(text: string): boolean {
  return SIGNED_DECIMAL.test(text) && Number.isFinite(Number(text));
}

function signedToken(text: string): string | null {
  const trimmed = text.trim();
  return isSignedDecimalText(trimmed) ? trimmed : null;
}

/**
 * The trimmed optional title: `''` when the user left it blank (omit it from
 * the command), the trimmed text when usable, or null when it carries a
 * control character that would break the typed line.
 */
export function normalizedPlacementTitle(title: string): string | null {
  const trimmed = title.trim();
  if (CONTROL_CHARS.test(trimmed)) return null;
  return trimmed;
}

function placementCommand(word: 'SCHEDULE' | 'LEGEND', input: PlacementTablesInput): string | null {
  const x = signedToken(input.x);
  const y = signedToken(input.y);
  const title = normalizedPlacementTitle(input.title);
  if (x === null || y === null || title === null) return null;
  return title === '' ? `${word} ${x} ${y}` : `${word} ${x} ${y} ${title}`;
}

/** `SCHEDULE <x> <y> [title]`, or null for unusable coordinates/title. */
export function schedulePlacementCommand(input: PlacementTablesInput): string | null {
  return placementCommand('SCHEDULE', input);
}

/** `LEGEND <x> <y> [title]`, or null for unusable coordinates/title. */
export function legendPlacementCommand(input: PlacementTablesInput): string | null {
  return placementCommand('LEGEND', input);
}

/**
 * The i18n key for unusable placement fields: null while every field is still
 * empty (quiet before typing) and null when both coordinates and the optional
 * title are usable.
 */
export function placementTablesInputError(input: PlacementTablesInput): string | null {
  if (input.x.trim() === '' && input.y.trim() === '' && input.title.trim() === '') return null;
  if (normalizedPlacementTitle(input.title) === null) return PLACEMENT_TABLES_TITLE_INVALID_KEY;
  if (signedToken(input.x) === null || signedToken(input.y) === null) return PLACEMENT_TABLES_INVALID_KEY;
  return null;
}
