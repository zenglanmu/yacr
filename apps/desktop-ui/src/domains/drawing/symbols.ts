// The typed drawing-symbol write lines used by the Symbols panel and its tests.
//
// These are static paper annotations: the host places a balloon, a datum
// feature, a geometric-tolerance frame, a surface-finish marker or a hole
// callout from paper coordinates and text. The builders return `null` for
// anything the host's argument grammar cannot carry, so the panel reports the
// invalid input before any IPC. Coordinates are numbers, never quoted strings;
// the text stays the last (free-form) token. The byte caps mirror the host:
// GEOMTOL and HOLECALLOUT take up to 128 UTF-8 bytes, SURFACEFINISH up to 64.
const CONTROL = /[\u0000-\u001f\u007f-\u009f]/;

function coordinate(value: string | number): number | null {
  const number = typeof value === 'number' ? value : Number(value);
  return Number.isFinite(number) ? number : null;
}

function position(x: string | number, y: string | number): [number, number] | null {
  const px = coordinate(x);
  const py = coordinate(y);
  if (px === null || py === null) return null;
  return [px, py];
}

/** A positive integer item number, normalised from a number or digit string. */
function itemNumber(value: string | number): number | null {
  if (typeof value === 'number') {
    return Number.isSafeInteger(value) && value > 0 ? value : null;
  }
  const trimmed = value.trim();
  if (!/^[0-9]+$/.test(trimmed)) return null;
  const number = Number(trimmed);
  return Number.isSafeInteger(number) && number > 0 ? number : null;
}

/** Trimmed, non-empty, control-free text within the host's UTF-8 byte cap. */
function annotationText(text: string, maxBytes: number): string | null {
  const label = text.trim();
  if (label === '' || CONTROL.test(label)) return null;
  if (new TextEncoder().encode(label).length > maxBytes) return null;
  return label;
}

/** `BALLOON <n> <x> <y>`: one positive integer item at paper x/y. */
export function balloonCommand(
  item: string | number,
  x: string | number,
  y: string | number,
): string | null {
  const number = itemNumber(item);
  const at = position(x, y);
  if (number === null || at === null) return null;
  return `BALLOON ${number} ${at[0]} ${at[1]}`;
}

/** `DATUMFEATURE <letter> <x> <y>`: one 1–2 character ASCII datum label. */
export function datumFeatureCommand(
  letter: string,
  x: string | number,
  y: string | number,
): string | null {
  const label = letter.trim();
  if (!/^[A-Z0-9]{1,2}$/.test(label)) return null;
  const at = position(x, y);
  if (at === null) return null;
  return `DATUMFEATURE ${label} ${at[0]} ${at[1]}`;
}

/** `GEOMTOL <x> <y> <text>`: one non-empty, control-free text of ≤128 bytes. */
export function geomTolCommand(
  x: string | number,
  y: string | number,
  text: string,
): string | null {
  const at = position(x, y);
  if (at === null) return null;
  const label = annotationText(text, 128);
  if (label === null) return null;
  return `GEOMTOL ${at[0]} ${at[1]} ${label}`;
}

/** `SURFACEFINISH <x> <y> <text>`: one non-empty, control-free text of ≤64 bytes. */
export function surfaceFinishCommand(
  x: string | number,
  y: string | number,
  text: string,
): string | null {
  const at = position(x, y);
  if (at === null) return null;
  const label = annotationText(text, 64);
  if (label === null) return null;
  return `SURFACEFINISH ${at[0]} ${at[1]} ${label}`;
}

/** `HOLECALLOUT <x> <y> <text>`: one non-empty, control-free text of ≤128 bytes. */
export function holeCalloutCommand(
  x: string | number,
  y: string | number,
  text: string,
): string | null {
  const at = position(x, y);
  if (at === null) return null;
  const label = annotationText(text, 128);
  if (label === null) return null;
  return `HOLECALLOUT ${at[0]} ${at[1]} ${label}`;
}
