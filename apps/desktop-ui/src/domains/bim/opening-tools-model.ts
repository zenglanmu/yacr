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

function keywordToken(value: string, allowed: readonly string[]): string | null {
  const upper = value.trim().toUpperCase();
  return allowed.includes(upper) ? upper : null;
}

function anyTyped(values: readonly string[]): boolean {
  return values.some(value => value.trim() !== '');
}

/**
 * `OPENINGPROFILE <offset> <width> <height> <sill> <shape>`, or null when any
 * field is not a finite signed decimal or the shape is not one of
 * `CIRCLE|ELLIPSE|ARCH`.
 */
export function openingProfileCommand(input: OpeningProfileInput): string | null {
  const offset = signedToken(input.offset);
  const width = signedToken(input.width);
  const height = signedToken(input.height);
  const sill = signedToken(input.sill);
  const shape = keywordToken(input.shape, OPENING_PROFILE_SHAPES);
  if (offset === null || width === null || height === null || sill === null || shape === null) {
    return null;
  }
  return `OPENINGPROFILE ${offset} ${width} ${height} ${sill} ${shape}`;
}

/**
 * `OPENINGPROFILESLAB <FLOOR|ROOF> <x> <y> <width> <depth> <shape>`, or null
 * when the host/shape is unknown or any coordinate is not a finite signed
 * decimal.
 */
export function openingProfileSlabCommand(input: OpeningProfileSlabInput): string | null {
  const host = keywordToken(input.host, OPENING_SLAB_HOSTS);
  const x = signedToken(input.x);
  const y = signedToken(input.y);
  const width = signedToken(input.width);
  const depth = signedToken(input.depth);
  const shape = keywordToken(input.shape, OPENING_SLAB_SHAPES);
  if (host === null || x === null || y === null || width === null || depth === null || shape === null) {
    return null;
  }
  return `OPENINGPROFILESLAB ${host} ${x} ${y} ${width} ${depth} ${shape}`;
}

/**
 * `OPENINGFREE <x> <y> <z> <width> <depth> <height>`, or null when any field
 * is not a finite signed decimal.
 */
export function openingFreeCommand(input: OpeningFreeInput): string | null {
  const x = signedToken(input.x);
  const y = signedToken(input.y);
  const z = signedToken(input.z);
  const width = signedToken(input.width);
  const depth = signedToken(input.depth);
  const height = signedToken(input.height);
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
