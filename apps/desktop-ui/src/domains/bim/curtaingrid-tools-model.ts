// The BIM curtain-grid-tools panel's pure model: validation and command
// construction.
//
// The host owns the curtain grid geometry, the frame naming and every refusal.
// These helpers only answer whether the typed field group has a usable shape
// and build the typed line:
//
//   `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>`
//
// The vertical XZ grid sits at fixed `y`, starts at `(x, y, z)`, spans
// `width` along X and `height` along Z, and carries mullions at `spacing`
// with rectangular `mullion` by `depth` sections. There is no name field:
// the host auto-names the frame.
//
// No DOM, no React, no I/O, no local file access and no command-parser import.

/** The i18n key shown when the typed curtain-grid group is unusable. */
export const CURTAIN_GRID_TOOLS_INVALID_KEY = 'bim.curtaingrid.invalid';

/** Largest absolute coordinate or positive length the host accepts. */
export const CURTAIN_GRID_TOOLS_MAX_EXTENT = 1_000_000;

/** One typed curtain-grid field. */
export type CurtainGridFieldKey =
  | 'x'
  | 'y'
  | 'z'
  | 'width'
  | 'height'
  | 'spacing'
  | 'mullion'
  | 'depth';

/** Whether a field is a signed origin coordinate or a positive size. */
export type CurtainGridFieldKind = 'coordinate' | 'positive-length';

/** One field shown in the panel, in command order. */
export interface CurtainGridField {
  readonly key: CurtainGridFieldKey;
  readonly labelKey: string;
  readonly kind: CurtainGridFieldKind;
}

/** The eight fields in command order with their shared catalog labels. */
export const CURTAIN_GRID_FIELDS: readonly CurtainGridField[] = Object.freeze<CurtainGridField[]>([
  { key: 'x', labelKey: 'bim.mullion.x', kind: 'coordinate' },
  { key: 'y', labelKey: 'bim.mullion.y', kind: 'coordinate' },
  { key: 'z', labelKey: 'bim.mullion.z', kind: 'coordinate' },
  { key: 'width', labelKey: 'bim.mullion.width', kind: 'positive-length' },
  { key: 'height', labelKey: 'bim.mullion.height', kind: 'positive-length' },
  { key: 'spacing', labelKey: 'bim.curtaingrid.spacing', kind: 'positive-length' },
  { key: 'mullion', labelKey: 'bim.mullion.title', kind: 'positive-length' },
  { key: 'depth', labelKey: 'bim.mullion.depth', kind: 'positive-length' },
]);

/** The curtain-grid group's raw field text. */
export interface CurtainGridInput {
  readonly x: string;
  readonly y: string;
  readonly z: string;
  readonly width: string;
  readonly height: string;
  readonly spacing: string;
  readonly mullion: string;
  readonly depth: string;
}

const SIGNED_DECIMAL = /^[+-]?[0-9]+(\.[0-9]+)?$/;

/**
 * Whether `text` is one finite signed decimal (`1`, `-2`, `+3.5`, `0.25`).
 *
 * Mirrors the command grammar's signed-decimal rule: no exponent, no bare
 * `.`/`1.`, no whitespace inside the token and no value that overflows to
 * `Infinity`. Callers trim the raw field first.
 */
export function isCurtainGridSignedDecimal(text: string): boolean {
  return typeof text === 'string' && SIGNED_DECIMAL.test(text) && Number.isFinite(Number(text));
}

function signedToken(text: string | undefined): string | null {
  if (typeof text !== 'string') return null;
  const trimmed = text.trim();
  return isCurtainGridSignedDecimal(trimmed) ? trimmed : null;
}

function boundedSignedToken(text: string | undefined): string | null {
  const token = signedToken(text);
  if (token === null) return null;
  return Math.abs(Number(token)) <= CURTAIN_GRID_TOOLS_MAX_EXTENT ? token : null;
}

function positiveLengthToken(text: string | undefined): string | null {
  const token = boundedSignedToken(text);
  if (token === null) return null;
  return Number(token) > 0 ? token : null;
}

/**
 * Whether `text` is one finite signed decimal within the host's `±1_000_000`
 * architecture extent. The raw field is trimmed first.
 */
export function isCurtainGridCoordinate(text: string): boolean {
  return boundedSignedToken(text) !== null;
}

/** Whether `text` is one finite signed decimal in `(0, 1_000_000]`. */
export function isCurtainGridPositiveLength(text: string): boolean {
  return positiveLengthToken(text) !== null;
}

/** Whether one field value satisfies its coordinate or positive-size rule. */
export function curtainGridFieldValid(field: CurtainGridField, value: string): boolean {
  return field.kind === 'coordinate'
    ? isCurtainGridCoordinate(value)
    : isCurtainGridPositiveLength(value);
}

function anyTyped(values: readonly (string | undefined)[]): boolean {
  return values.some(value => typeof value === 'string' && value.trim() !== '');
}

/**
 * `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>`, or
 * null when any origin coordinate is not a finite signed decimal within
 * `±1_000_000`, any of width/height/spacing/mullion/depth is not in
 * `(0, 1_000_000]`, or a field is missing.
 */
export function curtainGridCommand(input: CurtainGridInput): string | null {
  if (input === null || typeof input !== 'object') return null;
  const x = boundedSignedToken(input.x);
  const y = boundedSignedToken(input.y);
  const z = boundedSignedToken(input.z);
  const width = positiveLengthToken(input.width);
  const height = positiveLengthToken(input.height);
  const spacing = positiveLengthToken(input.spacing);
  const mullion = positiveLengthToken(input.mullion);
  const depth = positiveLengthToken(input.depth);
  if (
    x === null || y === null || z === null
    || width === null || height === null || spacing === null
    || mullion === null || depth === null
  ) {
    return null;
  }
  return `CURTAINGRID ${x} ${y} ${z} ${width} ${height} ${spacing} ${mullion} ${depth}`;
}

/**
 * The i18n key for an unusable curtain-grid group: null while every field is
 * empty (quiet before typing) and null when the built command is valid.
 */
export function curtainGridInputError(input: CurtainGridInput): string | null {
  if (input === null || typeof input !== 'object') return null;
  const values = CURTAIN_GRID_FIELDS.map(field => input[field.key]);
  if (!anyTyped(values)) return null;
  return curtainGridCommand(input) === null ? CURTAIN_GRID_TOOLS_INVALID_KEY : null;
}
