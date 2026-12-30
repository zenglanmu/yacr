// The BIM annotation-tools panel's pure model: validation and command
// construction.
//
// The host owns the document semantics, the annotation geometry and every
// refusal. These helpers only answer whether one group of typed fields has a
// usable shape and build the typed line:
//
//   * `ROOMSEPARATOR <x1> <y1> <x2> <y2>`
//   * `AREABOUNDARY <x1> <y1> <x2> <y2>`
//   * `PROPERTYLINE <x> <y> <width> <height>`
//   * `KEYNOTE <x> <y> <key>`
//   * `KEYNOTELEADER <x> <y> <dx> <dy> <key>`
//   * `SPOTCOORDINATE <x> <y>`
//   * `AREATAG <x> <y> <name...>`
//   * `SPACETAG <x> <y> <name...>`
//   * `ROOMTAG <x> <y> <name...>`
//
// No DOM, no React, no I/O, no local file access and no command-parser import.

/** The i18n key shown when a typed annotation group is unusable. */
export const ANNOTATION_TOOLS_INVALID_KEY = 'bim.annotationtools.invalid';

/** Longest accepted keynote key, in characters (after trimming). */
export const KEYNOTE_KEY_MAX_CHARS = 64;

/** Longest accepted area/space/room tag name, in characters (after trimming). */
export const ANNOTATION_TAG_NAME_MAX_CHARS = 64;

/** Largest absolute coordinate or positive size the host accepts. */
export const ANNOTATION_TOOLS_MAX_EXTENT = 1_000_000;

/** The room-separator and area-boundary groups' raw field text. */
export interface AnnotationLineInput {
  readonly x1: string;
  readonly y1: string;
  readonly x2: string;
  readonly y2: string;
}

/** The property-line group's raw field text. */
export interface PropertyLineInput {
  readonly x: string;
  readonly y: string;
  readonly width: string;
  readonly height: string;
}

/** The keynote group's raw field text. */
export interface KeynoteInput {
  readonly x: string;
  readonly y: string;
  readonly key: string;
}

/** The keynote-with-leader group's raw field text. */
export interface KeynoteLeaderInput {
  readonly x: string;
  readonly y: string;
  readonly dx: string;
  readonly dy: string;
  readonly key: string;
}

/** The spot-coordinate group's raw field text. */
export interface SpotCoordinateInput {
  readonly x: string;
  readonly y: string;
}

const SIGNED_DECIMAL = /^[+-]?[0-9]+(\.[0-9]+)?$/;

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

function positiveToken(text: string): string | null {
  const token = boundedSignedToken(text);
  if (token === null) return null;
  return Number(token) > 0 ? token : null;
}

function boundedSignedToken(text: string): string | null {
  const token = signedToken(text);
  if (token === null) return null;
  return Math.abs(Number(token)) <= ANNOTATION_TOOLS_MAX_EXTENT ? token : null;
}

/**
 * Whether `text` is one finite signed decimal within the host's
 * `±1_000_000` architecture extent. The raw field is trimmed first.
 */
export function isAnnotationCoordinate(text: string): boolean {
  return boundedSignedToken(text) !== null;
}

/** Whether `text` is one finite signed decimal in `(0, 1_000_000]`. */
export function isPropertyLineSize(text: string): boolean {
  return positiveToken(text) !== null;
}

const CONTROL_CHARACTER = /[\u0000-\u001f\u007f-\u009f]/;
const WHITESPACE = /\s/u;

/**
 * Trimmed keynote key, or null when it is not one non-whitespace token of
 * 1..=64 characters without control characters (`U+0000..=U+001F` and
 * `U+007F..=U+009F`). Letters, digits and punctuation are accepted unchanged;
 * internal whitespace is refused instead of being rewritten.
 */
export function keynoteKey(raw: string): string | null {
  const key = raw.trim();
  if (key === '') return null;
  if ([...key].length > KEYNOTE_KEY_MAX_CHARS) return null;
  if (CONTROL_CHARACTER.test(key)) return null;
  if (WHITESPACE.test(key)) return null;
  return key;
}

/**
 * `ROOMSEPARATOR <x1> <y1> <x2> <y2>`, or null when any field is not a finite
 * signed decimal within `±1_000_000` or both endpoints are numerically equal
 * (the host refuses a zero-length separator as `roomseparator.length`).
 */
export function roomSeparatorCommand(input: AnnotationLineInput): string | null {
  const x1 = boundedSignedToken(input.x1);
  const y1 = boundedSignedToken(input.y1);
  const x2 = boundedSignedToken(input.x2);
  const y2 = boundedSignedToken(input.y2);
  if (x1 === null || y1 === null || x2 === null || y2 === null) return null;
  if (Number(x1) === Number(x2) && Number(y1) === Number(y2)) return null;
  return `ROOMSEPARATOR ${x1} ${y1} ${x2} ${y2}`;
}

/**
 * `AREABOUNDARY <x1> <y1> <x2> <y2>`, or null when any field is not a finite
 * signed decimal within `±1_000_000` or both endpoints are numerically equal
 * (the host refuses a zero-length boundary as `areaboundary.length`).
 */
export function areaBoundaryCommand(input: AnnotationLineInput): string | null {
  const x1 = boundedSignedToken(input.x1);
  const y1 = boundedSignedToken(input.y1);
  const x2 = boundedSignedToken(input.x2);
  const y2 = boundedSignedToken(input.y2);
  if (x1 === null || y1 === null || x2 === null || y2 === null) return null;
  if (Number(x1) === Number(x2) && Number(y1) === Number(y2)) return null;
  return `AREABOUNDARY ${x1} ${y1} ${x2} ${y2}`;
}

/**
 * `PROPERTYLINE <x> <y> <width> <height>`, or null when a coordinate is
 * outside `±1_000_000` or the width/height is not in `(0, 1_000_000]`.
 */
export function propertyLineCommand(input: PropertyLineInput): string | null {
  const x = boundedSignedToken(input.x);
  const y = boundedSignedToken(input.y);
  const width = positiveToken(input.width);
  const height = positiveToken(input.height);
  if (x === null || y === null || width === null || height === null) return null;
  return `PROPERTYLINE ${x} ${y} ${width} ${height}`;
}

/**
 * `KEYNOTE <x> <y> <key>`, or null when a coordinate is not a finite signed
 * decimal or the key violates the one-token contract.
 */
export function keynoteCommand(input: KeynoteInput): string | null {
  const x = boundedSignedToken(input.x);
  const y = boundedSignedToken(input.y);
  const key = keynoteKey(input.key);
  if (x === null || y === null || key === null) return null;
  return `KEYNOTE ${x} ${y} ${key}`;
}

/**
 * `KEYNOTELEADER <x> <y> <dx> <dy> <key>`, or null when a coordinate/offset
 * is not a finite signed decimal, the key violates the one-token contract or
 * the leader offset is zero (`dx == 0 && dy == 0`, refused by the host as
 * `keynoteleader.offset`).
 */
export function keynoteLeaderCommand(input: KeynoteLeaderInput): string | null {
  const x = boundedSignedToken(input.x);
  const y = boundedSignedToken(input.y);
  const dx = boundedSignedToken(input.dx);
  const dy = boundedSignedToken(input.dy);
  const key = keynoteKey(input.key);
  if (x === null || y === null || dx === null || dy === null || key === null) return null;
  if (Number(dx) === 0 && Number(dy) === 0) return null;
  return `KEYNOTELEADER ${x} ${y} ${dx} ${dy} ${key}`;
}

/**
 * `SPOTCOORDINATE <x> <y>`, or null when a coordinate is not a finite signed
 * decimal.
 */
export function spotCoordinateCommand(input: SpotCoordinateInput): string | null {
  const x = boundedSignedToken(input.x);
  const y = boundedSignedToken(input.y);
  if (x === null || y === null) return null;
  return `SPOTCOORDINATE ${x} ${y}`;
}

/** The three typed tag markers this panel emits. */
export type AnnotationTagKind = 'AREATAG' | 'SPACETAG' | 'ROOMTAG';

/**
 * Trimmed area/space/room tag name, or null when it is not 1..=64 characters
 * without control characters (`U+0000..=U+001F` and `U+007F..=U+009F`).
 * Internal whitespace runs collapse to one space, matching the host parser
 * joining the remaining tokens with single spaces; letters, digits and
 * punctuation are kept verbatim (case is preserved).
 */
export function annotationTagName(raw: string): string | null {
  const trimmed = raw.trim();
  if (trimmed === '') return null;
  if (CONTROL_CHARACTER.test(trimmed)) return null;
  const name = trimmed.split(/\s+/u).join(' ');
  if ([...name].length > ANNOTATION_TAG_NAME_MAX_CHARS) return null;
  return name;
}

/**
 * `AREATAG <x> <y> <name...>`, `SPACETAG <x> <y> <name...>` or
 * `ROOMTAG <x> <y> <name...>`, or null when
 * a coordinate is not a finite signed decimal or the name violates the
 * 1..=64-character, no-control-character contract.
 */
export function annotationTagCommand(
  kind: AnnotationTagKind,
  x: string,
  y: string,
  name: string,
): string | null {
  const xToken = boundedSignedToken(x);
  const yToken = boundedSignedToken(y);
  const nameToken = annotationTagName(name);
  if (xToken === null || yToken === null || nameToken === null) return null;
  return `${kind} ${xToken} ${yToken} ${nameToken}`;
}

/** `AREATAG <x> <y> <name...>`, or null when any field is unusable. */
export function areaTagCommand(x: string, y: string, name: string): string | null {
  return annotationTagCommand('AREATAG', x, y, name);
}

/** `SPACETAG <x> <y> <name...>`, or null when any field is unusable. */
export function spaceTagCommand(x: string, y: string, name: string): string | null {
  return annotationTagCommand('SPACETAG', x, y, name);
}

/** `ROOMTAG <x> <y> <name...>`, or null when any field is unusable. */
export function roomTagCommand(x: string, y: string, name: string): string | null {
  return annotationTagCommand('ROOMTAG', x, y, name);
}

function anyTyped(values: readonly string[]): boolean {
  return values.some(value => value.trim() !== '');
}

/**
 * The i18n key for an unusable room-separator group: null while the fields
 * are still all empty (quiet before typing) and null when the built command is
 * valid.
 */
export function roomSeparatorInputError(input: AnnotationLineInput): string | null {
  if (!anyTyped([input.x1, input.y1, input.x2, input.y2])) return null;
  return roomSeparatorCommand(input) === null ? ANNOTATION_TOOLS_INVALID_KEY : null;
}

/** The i18n key for an unusable area-boundary group, or null. */
export function areaBoundaryInputError(input: AnnotationLineInput): string | null {
  if (!anyTyped([input.x1, input.y1, input.x2, input.y2])) return null;
  return areaBoundaryCommand(input) === null ? ANNOTATION_TOOLS_INVALID_KEY : null;
}

/** The i18n key for an unusable property-line group, or null. */
export function propertyLineInputError(input: PropertyLineInput): string | null {
  if (!anyTyped([input.x, input.y, input.width, input.height])) return null;
  return propertyLineCommand(input) === null ? ANNOTATION_TOOLS_INVALID_KEY : null;
}

/** The i18n key for an unusable keynote group, or null. */
export function keynoteInputError(input: KeynoteInput): string | null {
  if (!anyTyped([input.x, input.y, input.key])) return null;
  return keynoteCommand(input) === null ? ANNOTATION_TOOLS_INVALID_KEY : null;
}

/** The i18n key for an unusable keynote-leader group, or null. */
export function keynoteLeaderInputError(input: KeynoteLeaderInput): string | null {
  if (!anyTyped([input.x, input.y, input.dx, input.dy, input.key])) return null;
  return keynoteLeaderCommand(input) === null ? ANNOTATION_TOOLS_INVALID_KEY : null;
}

/** The i18n key for an unusable spot-coordinate group, or null. */
export function spotCoordinateInputError(input: SpotCoordinateInput): string | null {
  if (!anyTyped([input.x, input.y])) return null;
  return spotCoordinateCommand(input) === null ? ANNOTATION_TOOLS_INVALID_KEY : null;
}

/**
 * The i18n key for an unusable area/space/room tag group: null while the fields
 * are still all empty (quiet before typing) and null when the built command is
 * valid.
 */
export function annotationTagInputError(
  kind: AnnotationTagKind,
  x: string,
  y: string,
  name: string,
): string | null {
  if (!anyTyped([x, y, name])) return null;
  return annotationTagCommand(kind, x, y, name) === null ? ANNOTATION_TOOLS_INVALID_KEY : null;
}

/** The i18n key for an unusable area-tag group, or null. */
export function areaTagInputError(x: string, y: string, name: string): string | null {
  return annotationTagInputError('AREATAG', x, y, name);
}

/** The i18n key for an unusable space-tag group, or null. */
export function spaceTagInputError(x: string, y: string, name: string): string | null {
  return annotationTagInputError('SPACETAG', x, y, name);
}

/** The i18n key for an unusable room-tag group, or null. */
export function roomTagInputError(x: string, y: string, name: string): string | null {
  return annotationTagInputError('ROOMTAG', x, y, name);
}
