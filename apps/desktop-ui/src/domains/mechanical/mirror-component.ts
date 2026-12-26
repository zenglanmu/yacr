// The pure mirrored-component command line used by the Assembly panel.
//
// `MIRRORCOMPONENT <X|Y|Z> [<offset>]` copies the current top-level model-space
// INSERT components across the world plane `axis = offset` (offset default 0),
// keeping every source. The host owns the selection, INSERT-only and
// transaction rules; this builder only carries the typed line and refuses what
// the grammar cannot carry: a plane other than X/Y/Z or a non-finite/non-decimal
// offset.

const DECIMAL = /^[+-]?[0-9]+(?:\.[0-9]+)?$/;

function finite(value: string | number): number | null {
  if (typeof value === 'number') return Number.isFinite(value) ? value : null;
  const trimmed = value.trim();
  if (!DECIMAL.test(trimmed)) return null;
  const number = Number(trimmed);
  return Number.isFinite(number) ? number : null;
}

/**
 * Build `MIRRORCOMPONENT <X|Y|Z> [<offset>]`, or `null` when the plane is not
 * one of X/Y/Z or the entered offset is not a finite decimal. An empty offset
 * keeps the origin plane form and emits no number.
 */
export function mirrorComponentCommand(
  plane: string,
  offsetText: string | number = '',
): string | null {
  const axis = plane.trim().toUpperCase();
  if (axis !== 'X' && axis !== 'Y' && axis !== 'Z') return null;
  if (typeof offsetText === 'string' && offsetText.trim() === '') {
    return `MIRRORCOMPONENT ${axis}`;
  }
  const offset = finite(offsetText);
  if (offset === null) return null;
  return `MIRRORCOMPONENT ${axis} ${offset}`;
}
