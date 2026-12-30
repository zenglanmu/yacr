// The BIM mullion-tools panel's pure model: validation and command
// construction.
//
// The host owns the document semantics, the mullion geometry and every refusal.
// These helpers only answer whether the typed field group has a usable shape
// and build the typed line:
//
//   * `MULLION <x> <y> <z> <height> <width> <depth> [name...]`
//
// The section's width runs along X and its depth along Y; the vertical member
// grows from `z` toward +Z by `height`. The optional name is trimmed, internal
// whitespace runs collapse to one space (the host parser joins the remaining
// tokens with single spaces) and code-point length is bounded by 64.
//
// No DOM, no React, no I/O, no local file access and no command-parser import.

/** The i18n key shown when the typed mullion group is unusable. */
export const MULLION_TOOLS_INVALID_KEY = 'bim.mullion.invalid';

/** Longest accepted mullion name, in characters (after trimming/collapsing). */
export const MULLION_NAME_MAX_CHARS = 64;

/** Largest absolute coordinate or positive length the host accepts. */
export const MULLION_TOOLS_MAX_EXTENT = 1_000_000;

/** The mullion group's raw field text (name is optional). */
export interface MullionInput {
  readonly x: string;
  readonly y: string;
  readonly z: string;
  readonly height: string;
  readonly width: string;
  readonly depth: string;
  readonly name: string;
}

const SIGNED_DECIMAL = /^[+-]?[0-9]+(\.[0-9]+)?$/;
const CONTROL_CHARACTER = /[\u0000-\u001f\u007f-\u009f]/;

/**
 * Whether `text` is one finite signed decimal (`1`, `-2`, `+3.5`, `0.25`).
 *
 * Mirrors the command grammar's signed-decimal rule: no exponent, no bare
 * `.`/`1.`, no whitespace inside the token and no value that overflows to
 * `Infinity`. Callers trim the raw field first.
 */
export function isMullionSignedDecimal(text: string): boolean {
  return SIGNED_DECIMAL.test(text) && Number.isFinite(Number(text));
}

function signedToken(text: string): string | null {
  const trimmed = text.trim();
  return isMullionSignedDecimal(trimmed) ? trimmed : null;
}

function boundedSignedToken(text: string): string | null {
  const token = signedToken(text);
  if (token === null) return null;
  return Math.abs(Number(token)) <= MULLION_TOOLS_MAX_EXTENT ? token : null;
}

function positiveLengthToken(text: string): string | null {
  const token = boundedSignedToken(text);
  if (token === null) return null;
  return Number(token) > 0 ? token : null;
}

/**
 * Whether `text` is one finite signed decimal within the host's `±1_000_000`
 * architecture extent. The raw field is trimmed first.
 */
export function isMullionCoordinate(text: string): boolean {
  return boundedSignedToken(text) !== null;
}

/** Whether `text` is one finite signed decimal in `(0, 1_000_000]`. */
export function isMullionPositiveLength(text: string): boolean {
  return positiveLengthToken(text) !== null;
}

function anyTyped(values: readonly string[]): boolean {
  return values.some(value => value.trim() !== '');
}

/**
 * Trimmed mullion name, or null when it violates the host's name contract:
 * 1..=64 characters (code points) without control characters. Spaces are
 * allowed inside the name; internal whitespace runs collapse to one space so
 * the panel emits the same `MULLION ... <name>` token join the host parser
 * applies to the remaining tokens.
 */
export function mullionName(raw: string): string | null {
  const name = raw.trim();
  if (name === '') return null;
  if (CONTROL_CHARACTER.test(name)) return null;
  const collapsed = name.split(/\s+/u).join(' ');
  if ([...collapsed].length > MULLION_NAME_MAX_CHARS) return null;
  return collapsed;
}

/**
 * `MULLION <x> <y> <z> <height> <width> <depth> [name]`, or null when any
 * coordinate is not a finite signed decimal within `±1_000_000`, any section
 * size is not in `(0, 1_000_000]`, or a non-blank name violates the name
 * contract. A blank name omits the trailing name and lets the host auto-name
 * the mullion.
 */
export function mullionCommand(input: MullionInput): string | null {
  const x = boundedSignedToken(input.x);
  const y = boundedSignedToken(input.y);
  const z = boundedSignedToken(input.z);
  const height = positiveLengthToken(input.height);
  const width = positiveLengthToken(input.width);
  const depth = positiveLengthToken(input.depth);
  if (x === null || y === null || z === null || height === null
    || width === null || depth === null) {
    return null;
  }
  const base = `MULLION ${x} ${y} ${z} ${height} ${width} ${depth}`;
  if (input.name.trim() === '') return base;
  const name = mullionName(input.name);
  if (name === null) return null;
  return `${base} ${name}`;
}

/**
 * The i18n key for an unusable mullion group: null while all seven fields are
 * empty (quiet before typing) and null when the built command is valid.
 */
export function mullionInputError(input: MullionInput): string | null {
  if (!anyTyped([
    input.x, input.y, input.z, input.height, input.width, input.depth, input.name,
  ])) {
    return null;
  }
  return mullionCommand(input) === null ? MULLION_TOOLS_INVALID_KEY : null;
}
