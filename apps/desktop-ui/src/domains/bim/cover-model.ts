// The BIM cover panel's pure model: validation and command construction.
//
// The host owns the document table (`tables/rebar-cover.json`) and every
// refusal; these helpers only answer whether the typed line has a usable shape.
// No DOM, no React, no I/O and no local cover store.

/** The cover panel's two inputs. `distance` may be the raw field text. */
export interface CoverInput {
  readonly distance: number | string;
  readonly name?: string;
}

/** Largest cover thickness the host accepts (drawing units). */
export const COVER_MAX_DISTANCE = 1_000_000;
/** Longest name the host accepts, in characters. */
export const COVER_NAME_MAX_CHARS = 64;
/** The i18n key shown when the thickness is unusable. */
export const COVER_INVALID_KEY = 'bim.cover.invalid';

const DECIMAL = /^[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?$/;

/**
 * Parse one cover thickness input. Empty text, a non-decimal token, a
 * non-finite number, zero/negative and anything above the host bound is null.
 */
export function parseCoverDistance(input: number | string): number | null {
  if (typeof input === 'number') {
    return Number.isFinite(input) && input > 0 && input <= COVER_MAX_DISTANCE
      ? input
      : null;
  }
  const trimmed = input.trim();
  if (trimmed === '' || !DECIMAL.test(trimmed)) return null;
  const value = Number(trimmed);
  return Number.isFinite(value) && value > 0 && value <= COVER_MAX_DISTANCE
    ? value
    : null;
}

function normalizedName(name: string): string | null {
  const trimmed = name.trim();
  if (trimmed.length === 0) return '';
  if ([...trimmed].length > COVER_NAME_MAX_CHARS) return null;
  for (let index = 0; index < trimmed.length; index += 1) {
    const code = trimmed.charCodeAt(index);
    if (code < 0x20 || (code >= 0x7f && code <= 0x9f)) return null;
  }
  return trimmed;
}

/**
 * `COVER <distance> [name]`, or null for an unusable thickness/name.
 *
 * A blank name is omitted so the host stores its default name; the host still
 * owns the authoritative validation and the refusal sentence.
 */
export function coverCommand(input: CoverInput): string | null {
  const distance = parseCoverDistance(input.distance);
  if (distance === null) return null;
  const name = normalizedName(input.name ?? '');
  if (name === null) return null;
  return name === '' ? `COVER ${distance}` : `COVER ${distance} ${name}`;
}

/** The i18n key for the first invalid input, or null when the line is usable. */
export function coverInputError(input: CoverInput): string | null {
  return coverCommand(input) === null ? COVER_INVALID_KEY : null;
}
