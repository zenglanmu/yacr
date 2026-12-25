// The mechanical simple vertical Hole command line.
//
// `HOLE <x> <y> <diameter> <depth|THROUGH>` is the already-typed host command:
// it cuts one vertical cylinder from the selected body's top display bound
// along world -Z. This module only builds that line and refuses what the host
// grammar cannot carry: a finite centre, a positive diameter and either a
// positive blind depth or the THROUGH word. Whether a document is open, whether
// a body is selected and whether the centre is inside the body stay host
// decisions. This is the simple vertical hole feature, not a Hole Wizard.

function finite(value: string | number): number | null {
  if (typeof value === 'string' && value.trim() === '') return null;
  const number = typeof value === 'number' ? value : Number(value);
  return Number.isFinite(number) ? number : null;
}

/**
 * Build the typed `HOLE <x> <y> <diameter> <depth|THROUGH>` line, or `null`
 * when the centre is not finite, the diameter is not finite/positive, or a
 * blind depth is missing/not finite/not positive.
 */
export function holeCommand(
  x: string | number,
  y: string | number,
  diameter: string | number,
  depth: string | number,
  through: boolean,
): string | null {
  const cx = finite(x);
  const cy = finite(y);
  const d = finite(diameter);
  if (cx === null || cy === null) return null;
  if (d === null || d <= 0) return null;
  if (through) return `HOLE ${cx} ${cy} ${d} THROUGH`;
  const z = finite(depth);
  if (z === null || z <= 0) return null;
  return `HOLE ${cx} ${cy} ${d} ${z}`;
}
