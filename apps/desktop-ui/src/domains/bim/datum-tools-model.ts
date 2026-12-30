// The BIM datum-and-scope panel's pure model: validation and command
// construction.
//
// The host owns the document semantics, the reference geometry and every
// refusal. These helpers only answer whether one group of typed fields has a
// usable shape and build the typed line:
//
//   * `PROJECTBASEPOINT <x> <y> <z>`
//   * `SURVEYPOINT <x> <y> <z>`
//   * `SCOPEBOX <x1> <y1> <x2> <y2> [name...]`
//   * `SECTIONBOX <x1> <y1> <z1> <x2> <y2> <z2>`
//   * `SCOPECROP <name...>`
//
// No DOM, no React, no I/O, no local file access and no command-parser import.

/** The i18n key shown when a typed datum/scope group is unusable. */
export const DATUM_TOOLS_INVALID_KEY = 'bim.datumtools.invalid';

/** Longest accepted scope-box name, in characters (after trimming). */
export const DATUM_NAME_MAX_CHARS = 64;

/** Largest absolute coordinate the host accepts. */
export const DATUM_TOOLS_MAX_EXTENT = 1_000_000;

/** The project-base-point and survey-point groups' raw field text. */
export interface DatumPointInput {
  readonly x: string;
  readonly y: string;
  readonly z: string;
}

/** The scope-box group's raw field text (name is optional). */
export interface ScopeBoxInput {
  readonly x1: string;
  readonly y1: string;
  readonly x2: string;
  readonly y2: string;
  readonly name: string;
}

/** The section-box group's raw field text. */
export interface SectionBoxInput {
  readonly x1: string;
  readonly y1: string;
  readonly z1: string;
  readonly x2: string;
  readonly y2: string;
  readonly z2: string;
}

/** The scope-crop group's raw field text. */
export interface ScopeCropInput {
  readonly name: string;
}

const SIGNED_DECIMAL = /^[+-]?[0-9]+(\.[0-9]+)?$/;
const CONTROL_CHARACTER = /[\u0000-\u001f\u007f-\u009f]/;

/**
 * Whether `text` is one finite signed decimal (`1`, `-2`, `+3.5`, `0.25`).
 *
 * Mirrors the command grammar's `isSignedDecimal`: no exponent, no bare
 * `.`/`1.`, no whitespace inside the token and no value that overflows to
 * `Infinity`. Callers trim the raw field first.
 */
export function isSignedDecimal(text: string): boolean {
  return SIGNED_DECIMAL.test(text) && Number.isFinite(Number(text));
}

function signedToken(text: string): string | null {
  const trimmed = text.trim();
  return isSignedDecimal(trimmed) ? trimmed : null;
}

function boundedSignedToken(text: string): string | null {
  const token = signedToken(text);
  if (token === null) return null;
  return Math.abs(Number(token)) <= DATUM_TOOLS_MAX_EXTENT ? token : null;
}

/**
 * Whether `text` is one finite signed decimal within the host's
 * `±1_000_000` architecture extent. The raw field is trimmed first.
 */
export function isDatumCoordinate(text: string): boolean {
  return boundedSignedToken(text) !== null;
}

function anyTyped(values: readonly string[]): boolean {
  return values.some(value => value.trim() !== '');
}

/**
 * Trimmed scope-box name, or null when it violates the host's name contract:
 * 1..=64 characters (code points) without control characters. Spaces are
 * allowed inside the name; internal whitespace runs collapse to one space so
 * `SCOPEBOX` (whose host parser joins the remaining tokens with single
 * spaces) and `SCOPECROP` (whose host parser keeps the remainder verbatim)
 * address the same stored name.
 */
export function datumName(raw: string): string | null {
  const name = raw.trim();
  if (name === '') return null;
  if (CONTROL_CHARACTER.test(name)) return null;
  const collapsed = name.split(/\s+/u).join(' ');
  if ([...collapsed].length > DATUM_NAME_MAX_CHARS) return null;
  return collapsed;
}

/**
 * `PROJECTBASEPOINT <x> <y> <z>`, or null when any field is not a finite
 * signed decimal within `±1_000_000`.
 */
export function projectBasePointCommand(input: DatumPointInput): string | null {
  const x = boundedSignedToken(input.x);
  const y = boundedSignedToken(input.y);
  const z = boundedSignedToken(input.z);
  if (x === null || y === null || z === null) return null;
  return `PROJECTBASEPOINT ${x} ${y} ${z}`;
}

/**
 * `SURVEYPOINT <x> <y> <z>`, or null when any field is not a finite signed
 * decimal within `±1_000_000`.
 */
export function surveyPointCommand(input: DatumPointInput): string | null {
  const x = boundedSignedToken(input.x);
  const y = boundedSignedToken(input.y);
  const z = boundedSignedToken(input.z);
  if (x === null || y === null || z === null) return null;
  return `SURVEYPOINT ${x} ${y} ${z}`;
}

/**
 * `SCOPEBOX <x1> <y1> <x2> <y2> [name...]`, or null when any coordinate is
 * not a finite signed decimal within `±1_000_000`, both X corners (or both Y
 * corners) are numerically equal (zero width/height), or a non-blank name
 * violates the name contract. A blank name omits the trailing name; the host
 * then auto-names the box.
 */
export function scopeBoxCommand(input: ScopeBoxInput): string | null {
  const x1 = boundedSignedToken(input.x1);
  const y1 = boundedSignedToken(input.y1);
  const x2 = boundedSignedToken(input.x2);
  const y2 = boundedSignedToken(input.y2);
  if (x1 === null || y1 === null || x2 === null || y2 === null) return null;
  if (Number(x1) === Number(x2)) return null;
  if (Number(y1) === Number(y2)) return null;
  const base = `SCOPEBOX ${x1} ${y1} ${x2} ${y2}`;
  if (input.name.trim() === '') return base;
  const name = datumName(input.name);
  if (name === null) return null;
  return `${base} ${name}`;
}

/**
 * `SECTIONBOX <x1> <y1> <z1> <x2> <y2> <z2>`, or null when any coordinate is
 * not a finite signed decimal within `±1_000_000` or any axis has zero
 * thickness (the two corner values along that axis are numerically equal).
 */
export function sectionBoxCommand(input: SectionBoxInput): string | null {
  const x1 = boundedSignedToken(input.x1);
  const y1 = boundedSignedToken(input.y1);
  const z1 = boundedSignedToken(input.z1);
  const x2 = boundedSignedToken(input.x2);
  const y2 = boundedSignedToken(input.y2);
  const z2 = boundedSignedToken(input.z2);
  if (x1 === null || y1 === null || z1 === null || x2 === null || y2 === null || z2 === null) {
    return null;
  }
  if (Number(x1) === Number(x2)) return null;
  if (Number(y1) === Number(y2)) return null;
  if (Number(z1) === Number(z2)) return null;
  return `SECTIONBOX ${x1} ${y1} ${z1} ${x2} ${y2} ${z2}`;
}

/**
 * `SCOPECROP <name...>`, or null when the trimmed name is empty or violates
 * the name contract (1..=64 characters, no control characters).
 */
export function scopeCropCommand(input: ScopeCropInput): string | null {
  const name = datumName(input.name);
  if (name === null) return null;
  return `SCOPECROP ${name}`;
}

/**
 * The i18n key for an unusable project-base-point group: null while the
 * fields are still all empty (quiet before typing) and null when the built
 * command is valid.
 */
export function projectBasePointInputError(input: DatumPointInput): string | null {
  if (!anyTyped([input.x, input.y, input.z])) return null;
  return projectBasePointCommand(input) === null ? DATUM_TOOLS_INVALID_KEY : null;
}

/** The i18n key for an unusable survey-point group, or null. */
export function surveyPointInputError(input: DatumPointInput): string | null {
  if (!anyTyped([input.x, input.y, input.z])) return null;
  return surveyPointCommand(input) === null ? DATUM_TOOLS_INVALID_KEY : null;
}

/** The i18n key for an unusable scope-box group, or null. */
export function scopeBoxInputError(input: ScopeBoxInput): string | null {
  if (!anyTyped([input.x1, input.y1, input.x2, input.y2, input.name])) return null;
  return scopeBoxCommand(input) === null ? DATUM_TOOLS_INVALID_KEY : null;
}

/** The i18n key for an unusable section-box group, or null. */
export function sectionBoxInputError(input: SectionBoxInput): string | null {
  if (!anyTyped([input.x1, input.y1, input.z1, input.x2, input.y2, input.z2])) return null;
  return sectionBoxCommand(input) === null ? DATUM_TOOLS_INVALID_KEY : null;
}

/** The i18n key for an unusable scope-crop group, or null. */
export function scopeCropInputError(input: ScopeCropInput): string | null {
  if (!anyTyped([input.name])) return null;
  return scopeCropCommand(input) === null ? DATUM_TOOLS_INVALID_KEY : null;
}
