// The mechanical simple vertical Hole command line.
//
// `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth>]` is the
// already-typed host command: it cuts one vertical cylinder from the selected
// body's top display bound along world -Z, preceded by an optional wider,
// shallower counterbore cylinder. This module only builds that line and refuses
// what the host grammar cannot carry: a finite centre, a positive diameter,
// either a positive blind depth or the THROUGH word, and positive finite
// counterbore values when one is requested. Whether a document is open, whether
// a body is selected, whether the centre is inside the body and the cross-value
// counterbore rules (wider than the main hole, shallower than a blind hole)
// stay host decisions. This is the simple vertical hole feature, not a Hole
// Wizard.

function finite(value: string | number): number | null {
  if (typeof value === 'string' && value.trim() === '') return null;
  const number = typeof value === 'number' ? value : Number(value);
  return Number.isFinite(number) ? number : null;
}

/**
 * Build the typed `HOLE <x> <y> <diameter> <depth|THROUGH>` line, or `null`
 * when the centre is not finite, the diameter is not finite/positive, or a
 * blind depth is missing/not finite/not positive. A non-null `counterbore`
 * appends ` CBORE <diameter> <depth>` after the base line and requires both
 * values to be finite and positive; `null`/`undefined` leaves the old line
 * untouched.
 */
export function holeCommand(
  x: string | number,
  y: string | number,
  diameter: string | number,
  depth: string | number,
  through: boolean,
  counterbore?: { diameter: string | number; depth: string | number } | null,
): string | null {
  const cx = finite(x);
  const cy = finite(y);
  const d = finite(diameter);
  if (cx === null || cy === null) return null;
  if (d === null || d <= 0) return null;
  let line: string;
  if (through) {
    line = `HOLE ${cx} ${cy} ${d} THROUGH`;
  } else {
    const z = finite(depth);
    if (z === null || z <= 0) return null;
    line = `HOLE ${cx} ${cy} ${d} ${z}`;
  }
  if (counterbore === undefined || counterbore === null) return line;
  const cboreDiameter = finite(counterbore.diameter);
  const cboreDepth = finite(counterbore.depth);
  if (cboreDiameter === null || cboreDiameter <= 0) return null;
  if (cboreDepth === null || cboreDepth <= 0) return null;
  return `${line} CBORE ${cboreDiameter} ${cboreDepth}`;
}
