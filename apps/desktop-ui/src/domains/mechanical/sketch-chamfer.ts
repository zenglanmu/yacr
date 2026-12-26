// The mechanical Sketch Chamfer command line.
//
// `SKETCHCHAMFER <distance> [<distance2>]` cuts the shared corner of two
// selected model-space lines; the host owns the selection, plane, connectivity
// and arm-length rules. This module only builds the typed line and refuses what
// the host grammar cannot carry: a missing, non-finite or non-positive first
// distance and a non-empty, non-finite or non-positive second distance.

function finite(value: string | number): number | null {
  if (typeof value === 'string' && value.trim() === '') return null;
  const number = typeof value === 'number' ? value : Number(value);
  return Number.isFinite(number) ? number : null;
}

/**
 * Build the typed `SKETCHCHAMFER <distance> [<distance2>]` line, or `null` when
 * the first distance is missing/non-finite/non-positive or an entered second
 * distance is non-finite/non-positive. An empty second distance keeps the
 * symmetric one-distance form.
 */
export function sketchChamferCommand(
  distanceText: string | number,
  distance2Text: string | number = '',
): string | null {
  const first = finite(distanceText);
  if (first === null || first <= 0) return null;
  if (typeof distance2Text === 'string' && distance2Text.trim() === '') {
    return `SKETCHCHAMFER ${first}`;
  }
  const second = finite(distance2Text);
  if (second === null || second <= 0) return null;
  return `SKETCHCHAMFER ${first} ${second}`;
}
