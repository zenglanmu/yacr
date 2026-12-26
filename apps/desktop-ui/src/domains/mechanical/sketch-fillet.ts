// The mechanical Sketch Fillet command line.
//
// `SKETCHFILLET <radius>` rounds the shared corner of two selected model-space
// lines; the host owns the selection, plane, connectivity and tangent-length
// rules. This module only builds the typed line and refuses what the host
// grammar cannot carry: one finite positive radius.

function finite(value: string | number): number | null {
  if (typeof value === 'string' && value.trim() === '') return null;
  const number = typeof value === 'number' ? value : Number(value);
  return Number.isFinite(number) ? number : null;
}

/**
 * Build the typed `SKETCHFILLET <radius>` line, or `null` when the input is
 * empty, non-finite or not greater than zero.
 */
export function sketchFilletCommand(radiusText: string | number): string | null {
  const radius = finite(radiusText);
  if (radius === null || radius <= 0) return null;
  return `SKETCHFILLET ${radius}`;
}
