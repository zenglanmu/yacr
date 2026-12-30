// The BIM placement-tables panel's pure model: validation and command construction.
//
// The host owns the table geometry, the paper/model-space semantics, the
// schedule lookup behind a refresh and every refusal. These helpers only
// answer whether the typed x/y coordinates, optional title and schedule name
// have a usable shape and build the typed lines:
//
//   * `SCHEDULE <x> <y> [title]`
//   * `LEGEND <x> <y> [title]`
//   * `SCHEDULEREFRESH <name>`
//   * `LEGENDREFRESH <name>`
//
// The optional title is trimmed, inner whitespace runs collapse to one space
// (the host parser joins the remaining tokens with single spaces) and it is
// appended only when non-empty and 1..=64 code points without control
// characters; the numeric tokens stay in front. The refresh schedule/legend
// name is trimmed and appended verbatim (inner spaces and case preserved) when
// it is 1..=64 code points without control characters (the host keeps the
// whole argument verbatim and only trims the edges). No DOM, no React, no I/O,
// no local file access and no command-parser import.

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

/** Longest schedule name the host accepts for a refresh, in code points. */
export const SCHEDULE_REFRESH_NAME_MAX_CHARS = 64;

/** Longest optional placement title the host accepts, in code points. */
export const PLACEMENT_TABLES_TITLE_MAX_CHARS = 64;

/** The i18n key for the refresh schedule name field. */
export const PLACEMENT_TABLES_REFRESH_NAME_KEY = 'bim.placement.tables.refresh_name';

/** The i18n key for the refresh schedule button. */
export const PLACEMENT_TABLES_REFRESH_KEY = 'bim.placement.tables.refresh';

/** The i18n key shown when the typed schedule name is unusable. */
export const PLACEMENT_TABLES_REFRESH_INVALID_KEY = 'bim.placement.tables.refresh_invalid';

/** Longest legend name the host accepts for a refresh, in code points. */
export const LEGEND_REFRESH_NAME_MAX_CHARS = 64;

/** The i18n key for the refresh legend name field. */
export const PLACEMENT_TABLES_LEGEND_REFRESH_NAME_KEY = 'bim.placement.tables.legend_refresh_name';

/** The i18n key for the refresh legend button. */
export const PLACEMENT_TABLES_LEGEND_REFRESH_KEY = 'bim.placement.tables.legend_refresh';

/** The i18n key shown when the typed legend name is unusable. */
export const PLACEMENT_TABLES_LEGEND_REFRESH_INVALID_KEY = 'bim.placement.tables.legend_refresh_invalid';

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
 * The normalized optional title: `''` when the user left it blank (omit it
 * from the command), the trimmed text with inner whitespace runs collapsed to
 * one space when usable, or null when it carries a control character or
 * exceeds 64 code points.
 *
 * Mirrors the host's `SCHEDULE`/`LEGEND` title rule: the typed-line parser
 * joins the remaining tokens with single spaces, then the host trims and
 * requires 1..=64 characters without control characters.
 */
export function normalizedPlacementTitle(title: string): string | null {
  const trimmed = title.trim();
  if (CONTROL_CHARS.test(trimmed)) return null;
  const collapsed = trimmed.split(/\s+/u).join(' ');
  if ([...collapsed].length > PLACEMENT_TABLES_TITLE_MAX_CHARS) return null;
  return collapsed;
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

/**
 * Normalize one schedule name for `SCHEDULEREFRESH`: trim the edges, then
 * require 1..=64 code points without control characters (0x00-0x1f,
 * 0x7f-0x9f). Inner spaces and the input's letter case are preserved. A
 * blank or unusable name returns null.
 */
export function normalizedScheduleName(name: string): string | null {
  const trimmed = name.trim();
  if (trimmed === '') return null;
  if ([...trimmed].length > SCHEDULE_REFRESH_NAME_MAX_CHARS) return null;
  if (CONTROL_CHARS.test(trimmed)) return null;
  return trimmed;
}

/**
 * `SCHEDULEREFRESH <name>`, or null for an unusable name.
 *
 * The whole trimmed name is the trailing argument (inner spaces are part of
 * it and no quotes are added). The host still owns the authoritative schedule
 * lookup, table rebuild and refusal sentence.
 */
export function scheduleRefreshCommand(name: string): string | null {
  const normalized = normalizedScheduleName(name);
  if (normalized === null) return null;
  return `SCHEDULEREFRESH ${normalized}`;
}

/** The i18n key for an unusable schedule name, or null when the name is usable. */
export function scheduleRefreshInputError(name: string): string | null {
  return normalizedScheduleName(name) === null ? PLACEMENT_TABLES_REFRESH_INVALID_KEY : null;
}

/**
 * Normalize one legend name for `LEGENDREFRESH`: trim the edges, then require
 * 1..=64 code points without control characters (0x00-0x1f, 0x7f-0x9f). Inner
 * spaces and the input's letter case are preserved. A blank or unusable name
 * returns null.
 */
export function normalizedLegendName(name: string): string | null {
  const trimmed = name.trim();
  if (trimmed === '') return null;
  if ([...trimmed].length > LEGEND_REFRESH_NAME_MAX_CHARS) return null;
  if (CONTROL_CHARS.test(trimmed)) return null;
  return trimmed;
}

/**
 * `LEGENDREFRESH <name>`, or null for an unusable name.
 *
 * The whole trimmed name is the trailing argument (inner spaces are part of
 * it, and no quotes are added). The host still owns the authoritative legend
 * lookup, table rebuild and refusal sentence.
 */
export function legendRefreshCommand(name: string): string | null {
  const normalized = normalizedLegendName(name);
  if (normalized === null) return null;
  return `LEGENDREFRESH ${normalized}`;
}

/** The i18n key for an unusable legend name, or null when the name is usable. */
export function legendRefreshInputError(name: string): string | null {
  return normalizedLegendName(name) === null ? PLACEMENT_TABLES_LEGEND_REFRESH_INVALID_KEY : null;
}
