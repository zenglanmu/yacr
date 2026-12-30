// The BIM mullion-tools panel's pure model: validation and command
// construction.
//
// The host owns the document semantics, the mullion geometry and every refusal.
// These helpers only answer whether the typed field group has a usable shape
// and build the typed line:
//
//   * vertical:   `MULLION <x> <y> <z> <height> <width> <depth> [name]`
//   * horizontal: `MULLIONH <x> <y> <z> <length> <height> <depth> [name]`
//
// A vertical member's section width runs along X and its depth along Y; it
// grows from `z` toward +Z by `height`. A horizontal member starts at the
// section centre `(x, y, z)` and grows toward +X by `length`; its height runs
// along Z and its depth along Y. The optional name is trimmed, internal
// whitespace runs collapse to one space (the host parser joins the remaining
// tokens with single spaces) and code-point length is bounded by 64.
//
// The orientation is optional: omitting it keeps the historical vertical
// `MULLION` line and tool behaviour for callers that predate the switch.
//
// No DOM, no React, no I/O, no local file access and no command-parser import.

/** The i18n key shown when the typed mullion group is unusable. */
export const MULLION_TOOLS_INVALID_KEY = 'bim.mullion.invalid';

/** Longest accepted mullion name, in characters (after trimming/collapsing). */
export const MULLION_NAME_MAX_CHARS = 64;

/** Largest absolute coordinate or positive length the host accepts. */
export const MULLION_TOOLS_MAX_EXTENT = 1_000_000;

/** The mullion direction: vertical grows along +Z, horizontal along +X. */
export type MullionOrientation = 'vertical' | 'horizontal';

/** The orientation choices in display order; vertical stays the default. */
export const MULLION_ORIENTATIONS: readonly MullionOrientation[] = Object.freeze<MullionOrientation[]>([
  'vertical',
  'horizontal',
]);

/** One typed dimension token contributed to the mullion command. */
export type MullionDimensionKey = 'height' | 'width' | 'length' | 'depth';

/** One dimension field shown for an orientation. */
export interface MullionDimensionField {
  readonly key: MullionDimensionKey;
  readonly labelKey: string;
}

/** The i18n label key for each dimension token. */
export const MULLION_DIMENSION_LABEL_KEYS: Readonly<Record<MullionDimensionKey, string>> = Object.freeze({
  height: 'bim.mullion.height',
  width: 'bim.mullion.width',
  length: 'bim.mullion.length',
  depth: 'bim.mullion.depth',
});

const VERTICAL_DIMENSION_KEYS: readonly MullionDimensionKey[] = ['height', 'width', 'depth'];
const HORIZONTAL_DIMENSION_KEYS: readonly MullionDimensionKey[] = ['length', 'height', 'depth'];

/**
 * The dimension fields for an orientation, in command order:
 * vertical is height/width/depth; horizontal is length/height/depth.
 */
export function mullionDimensionsFor(
  orientation: MullionOrientation,
): readonly MullionDimensionField[] {
  const keys = orientation === 'horizontal'
    ? HORIZONTAL_DIMENSION_KEYS
    : VERTICAL_DIMENSION_KEYS;
  return keys.map(key => ({ key, labelKey: MULLION_DIMENSION_LABEL_KEYS[key] }));
}

/** The mullion group's raw field text (name is optional). */
export interface MullionInput {
  readonly x: string;
  readonly y: string;
  readonly z: string;
  readonly orientation?: MullionOrientation;
  readonly height?: string;
  readonly width?: string;
  readonly length?: string;
  readonly depth?: string;
  readonly name?: string;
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

function dimensionText(input: MullionInput, key: MullionDimensionKey): string {
  if (key === 'height') return input.height ?? '';
  if (key === 'width') return input.width ?? '';
  if (key === 'length') return input.length ?? '';
  return input.depth ?? '';
}

function mullionOrientation(input: MullionInput): MullionOrientation | null {
  const orientation = input.orientation ?? 'vertical';
  return orientation === 'vertical' || orientation === 'horizontal' ? orientation : null;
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
 * `MULLION <x> <y> <z> <height> <width> <depth> [name]` for the default
 * vertical orientation, or `MULLIONH <x> <y> <z> <length> <height> <depth>
 * [name]` for the horizontal orientation. Returns null when any coordinate is
 * not a finite signed decimal within `±1_000_000`, any dimension of the chosen
 * orientation is not in `(0, 1_000_000]`, the orientation is unknown, or a
 * non-blank name violates the name contract. A blank name omits the trailing
 * name and lets the host auto-name the mullion.
 */
export function mullionCommand(input: MullionInput): string | null {
  const orientation = mullionOrientation(input);
  if (orientation === null) return null;
  const x = boundedSignedToken(input.x);
  const y = boundedSignedToken(input.y);
  const z = boundedSignedToken(input.z);
  if (x === null || y === null || z === null) return null;
  const dimensions: string[] = [];
  for (const field of mullionDimensionsFor(orientation)) {
    const token = positiveLengthToken(dimensionText(input, field.key));
    if (token === null) return null;
    dimensions.push(token);
  }
  const command = orientation === 'horizontal' ? 'MULLIONH' : 'MULLION';
  const base = `${command} ${x} ${y} ${z} ${dimensions.join(' ')}`;
  const rawName = input.name ?? '';
  if (rawName.trim() === '') return base;
  const name = mullionName(rawName);
  if (name === null) return null;
  return `${base} ${name}`;
}

/**
 * The i18n key for an unusable mullion group: null while every field of the
 * chosen orientation (coordinates, three dimensions and name) is empty (quiet
 * before typing) and null when the built command is valid.
 */
export function mullionInputError(input: MullionInput): string | null {
  const orientation = mullionOrientation(input) ?? 'vertical';
  const dimensions = mullionDimensionsFor(orientation)
    .map(field => dimensionText(input, field.key));
  if (!anyTyped([
    input.x, input.y, input.z, ...dimensions, input.name ?? '',
  ])) {
    return null;
  }
  return mullionCommand(input) === null ? MULLION_TOOLS_INVALID_KEY : null;
}
