// The pure linear component-pattern command line used by the Assembly panel.
//
// `COMPONENTPATTERN LINEAR <count> <dx> <dy> <dz>` copies the current
// model-space INSERT components. `count` is the total instance count including
// the retained source (`2..=64`); each copy i is placed at
// `source.transform * translation(i * (dx, dy, dz))`. The host owns the
// selection, INSERT-only and transaction rules; this builder only carries the
// typed line and refuses values the grammar cannot carry.

function finite(value: string | number): number | null {
  if (typeof value === 'string' && value.trim() === '') return null;
  const number = typeof value === 'number' ? value : Number(value);
  return Number.isFinite(number) ? number : null;
}

function integerCount(value: string | number): number | null {
  if (typeof value === 'string' && value.trim() === '') return null;
  const number = typeof value === 'number' ? value : Number(value);
  if (!Number.isInteger(number) || number < 2 || number > 64) return null;
  return number;
}

/**
 * Build `COMPONENTPATTERN LINEAR <count> <dx> <dy> <dz>`, or `null` when the
 * count is not an integer in `2..=64`, any offset is not finite, or the offset
 * vector is zero.
 */
export function componentPatternCommand(
  count: string | number,
  dx: string | number,
  dy: string | number,
  dz: string | number,
): string | null {
  const instances = integerCount(count);
  const x = finite(dx);
  const y = finite(dy);
  const z = finite(dz);
  if (instances === null || x === null || y === null || z === null) return null;
  if (x === 0 && y === 0 && z === 0) return null;
  return `COMPONENTPATTERN LINEAR ${instances} ${x} ${y} ${z}`;
}
