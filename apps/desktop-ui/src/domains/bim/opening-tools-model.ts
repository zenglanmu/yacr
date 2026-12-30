// The BIM opening-tools panel's pure model: validation and command construction.
//
// The host owns the document semantics, the opening geometry, the psets and
// every refusal. These helpers only answer whether one group of typed fields has
// a usable shape and build the typed line:
//
//   * `OPENINGPROFILE <offset> <width> <height> <sill> <CIRCLE|ELLIPSE|ARCH>`
//   * `OPENINGPROFILESLAB <FLOOR|ROOF> <x> <y> <width> <depth> <CIRCLE|ELLIPSE>`
//   * `OPENINGFREE <x> <y> <z> <width> <depth> <height>`
//
// No DOM, no React, no I/O, no local file access and no command-parser import.

/** The profile wall-opening shapes. */
export const OPENING_PROFILE_SHAPES = Object.freeze(['CIRCLE', 'ELLIPSE', 'ARCH'] as const);

/** The profile slab/roof-opening shapes. */
export const OPENING_SLAB_SHAPES = Object.freeze(['CIRCLE', 'ELLIPSE'] as const);

/** The slab-opening hosts. */
export const OPENING_SLAB_HOSTS = Object.freeze(['FLOOR', 'ROOF'] as const);

/** The i18n key shown when a typed opening group is unusable. */
export const OPENING_TOOLS_INVALID_KEY = 'bim.openingtools.invalid';

/** Largest absolute coordinate or positive length the host accepts. */
export const OPENING_TOOLS_MAX_EXTENT = 1_000_000;

/** The profile wall-opening group's raw field text. */
export interface OpeningProfileInput {
  readonly offset: string;
  readonly width: string;
  readonly height: string;
  readonly sill: string;
  readonly shape: string;
}

/** The profile slab/roof-opening group's raw field text. */
export interface OpeningProfileSlabInput {
  readonly host: string;
  readonly x: string;
  readonly y: string;
  readonly width: string;
  readonly depth: string;
  readonly shape: string;
}

/** The freestanding-opening group's raw field text. */
export interface OpeningFreeInput {
  readonly x: string;
  readonly y: string;
  readonly z: string;
  readonly width: string;
  readonly depth: string;
  readonly height: string;
}

const SIGNED_DECIMAL = /^[+-]?[0-9]+(\.[0-9]+)?$/;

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

function boundedSignedToken(text: string): string | null {
  const token = signedToken(text);
  if (token === null) return null;
  return Math.abs(Number(token)) <= OPENING_TOOLS_MAX_EXTENT ? token : null;
}

function positiveLengthToken(text: string): string | null {
  const token = boundedSignedToken(text);
  if (token === null) return null;
  return Number(token) > 0 ? token : null;
}

/**
 * Whether `text` is one finite signed decimal within the host's
 * `±1_000_000` architecture extent. The raw field is trimmed first.
 */
export function isOpeningCoordinate(text: string): boolean {
  return boundedSignedToken(text) !== null;
}

/** Whether `text` is one finite signed decimal in `(0, 1_000_000]`. */
export function isOpeningPositiveLength(text: string): boolean {
  return positiveLengthToken(text) !== null;
}

/** Whether `text` is one finite signed decimal at or above zero. */
export function isOpeningSill(text: string): boolean {
  const token = signedToken(text);
  return token !== null && Number(token) >= 0;
}

/** Whether `text` is one finite signed decimal (the host owns wall-relative bounds). */
export function isOpeningDecimal(text: string): boolean {
  return signedToken(text) !== null;
}

function keywordToken(value: string, allowed: readonly string[]): string | null {
  const upper = value.trim().toUpperCase();
  return allowed.includes(upper) ? upper : null;
}

function anyTyped(values: readonly string[]): boolean {
  return values.some(value => value.trim() !== '');
}

/**
 * `OPENINGPROFILE <offset> <width> <height> <sill> <shape>`, or null when any
 * field is not a finite signed decimal, the width/height is not in
 * `(0, 1_000_000]`, the sill is negative, the offset is below `width / 2`,
 * the shape is not one of `CIRCLE|ELLIPSE|ARCH`, or the shape's own extent
 * rule is violated (`CIRCLE` needs `width == height`, `ARCH` needs
 * `height > width / 2`).
 */
export function openingProfileCommand(input: OpeningProfileInput): string | null {
  const offset = signedToken(input.offset);
  const width = positiveLengthToken(input.width);
  const height = positiveLengthToken(input.height);
  const sill = signedToken(input.sill);
  const shape = keywordToken(input.shape, OPENING_PROFILE_SHAPES);
  if (offset === null || width === null || height === null || sill === null || shape === null) {
    return null;
  }
  const offsetValue = Number(offset);
  const widthValue = Number(width);
  const heightValue = Number(height);
  const sillValue = Number(sill);
  if (sillValue < 0) return null;
  if (offsetValue < widthValue * 0.5) return null;
  if (shape === 'CIRCLE'
    && Math.abs(widthValue - heightValue) > 1e-9 * Math.max(Math.abs(widthValue), 1)) {
    return null;
  }
  if (shape === 'ARCH' && heightValue <= widthValue * 0.5) return null;
  return `OPENINGPROFILE ${offset} ${width} ${height} ${sill} ${shape}`;
}

/**
 * `OPENINGPROFILESLAB <FLOOR|ROOF> <x> <y> <width> <depth> <shape>`, or null
 * when the host/shape is unknown, any coordinate is not a finite signed
 * decimal, the width/depth is not in `(0, 1_000_000]`, or `CIRCLE` is
 * requested with `width != depth`.
 */
export function openingProfileSlabCommand(input: OpeningProfileSlabInput): string | null {
  const host = keywordToken(input.host, OPENING_SLAB_HOSTS);
  const x = signedToken(input.x);
  const y = signedToken(input.y);
  const width = positiveLengthToken(input.width);
  const depth = positiveLengthToken(input.depth);
  const shape = keywordToken(input.shape, OPENING_SLAB_SHAPES);
  if (host === null || x === null || y === null || width === null || depth === null || shape === null) {
    return null;
  }
  const widthValue = Number(width);
  const depthValue = Number(depth);
  if (shape === 'CIRCLE'
    && Math.abs(widthValue - depthValue) > 1e-9 * Math.max(Math.abs(widthValue), 1)) {
    return null;
  }
  return `OPENINGPROFILESLAB ${host} ${x} ${y} ${width} ${depth} ${shape}`;
}

/**
 * `OPENINGFREE <x> <y> <z> <width> <depth> <height>`, or null when any field
 * coordinate is not a finite signed decimal within `±1_000_000` or a box
 * dimension is not in `(0, 1_000_000]`.
 */
export function openingFreeCommand(input: OpeningFreeInput): string | null {
  const x = boundedSignedToken(input.x);
  const y = boundedSignedToken(input.y);
  const z = boundedSignedToken(input.z);
  const width = positiveLengthToken(input.width);
  const depth = positiveLengthToken(input.depth);
  const height = positiveLengthToken(input.height);
  if (x === null || y === null || z === null || width === null || depth === null || height === null) {
    return null;
  }
  return `OPENINGFREE ${x} ${y} ${z} ${width} ${depth} ${height}`;
}

/**
 * The i18n key for an unusable profile wall-opening group: null while the
 * numeric fields are still all empty (quiet before typing) and null when the
 * built command is valid.
 */
export function openingProfileInputError(input: OpeningProfileInput): string | null {
  if (!anyTyped([input.offset, input.width, input.height, input.sill])) return null;
  return openingProfileCommand(input) === null ? OPENING_TOOLS_INVALID_KEY : null;
}

/** The i18n key for an unusable profile slab/roof-opening group, or null. */
export function openingProfileSlabInputError(input: OpeningProfileSlabInput): string | null {
  if (!anyTyped([input.x, input.y, input.width, input.depth])) return null;
  return openingProfileSlabCommand(input) === null ? OPENING_TOOLS_INVALID_KEY : null;
}

/** The i18n key for an unusable freestanding-opening group, or null. */
export function openingFreeInputError(input: OpeningFreeInput): string | null {
  if (!anyTyped([input.x, input.y, input.z, input.width, input.depth, input.height])) return null;
  return openingFreeCommand(input) === null ? OPENING_TOOLS_INVALID_KEY : null;
}
