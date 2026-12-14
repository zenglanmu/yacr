// The mechanical Sketch Slot command line.
//
// `SLOT <x1> <y1> <x2> <y2> <width>` names the two centreline endpoints and the
// slot width; the host owns the geometry (two lines and two semicircular arcs).
// This module only builds the typed line and refuses what the host grammar
// cannot carry: five finite numbers, a positive width and two distinct points.
// Whether a document is open and whether the geometry fits stay host decisions.

function finite(value: string | number): number | null {
  if (typeof value === 'string' && value.trim() === '') return null;
  const number = typeof value === 'number' ? value : Number(value);
  return Number.isFinite(number) ? number : null;
}

/**
 * Build the typed `SLOT <x1> <y1> <x2> <y2> <width>` line, or `null` when any
 * endpoint is not finite, the width is not finite/positive, or both endpoints
 * are the same point.
 */
export function slotCommand(
  x1: string | number,
  y1: string | number,
  x2: string | number,
  y2: string | number,
  width: string | number,
): string | null {
  const ax = finite(x1);
  const ay = finite(y1);
  const bx = finite(x2);
  const by = finite(y2);
  const w = finite(width);
  if (ax === null || ay === null || bx === null || by === null) return null;
  if (w === null || w <= 0) return null;
  if (ax === bx && ay === by) return null;
  return `SLOT ${ax} ${ay} ${bx} ${by} ${w}`;
}
