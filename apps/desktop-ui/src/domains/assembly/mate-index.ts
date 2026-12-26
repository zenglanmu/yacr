// The assembly mate list's session index resolution.
//
// `cad_mechanical_tree` projects one `kind: "mate"` row per session mate, in
// `session.assembly_mates` order, and gives each row the 0-based session index
// as its numeric `id` (`crates/cad-host/src/mechanical.rs`:
// `for (index, mate) in mates.iter().enumerate()` -> `id: index as u64`).
// The panel lists the filtered projection, so a row's position in that list is
// not a reliable session index when the tree page is bounded or rows are
// dropped. `MATEFLIP <n>` takes a 1-based session index; resolve it from the
// host row id first and fall back to the list position only when the row has
// no usable id.

/** The minimum row shape needed to resolve the mate session index. */
export interface MateIndexRow {
  readonly id?: unknown;
}

function sessionIdOf(value: unknown): number | null {
  if (typeof value === 'number') {
    return Number.isSafeInteger(value) && value >= 0 && value < Number.MAX_SAFE_INTEGER
      ? value
      : null;
  }
  // The tree wire currently projects a number; an all-digit string is accepted
  // as the same session index so a string-shaped id never silently shifts the
  // command to a different mate.
  if (typeof value === 'string' && /^[0-9]+$/.test(value)) {
    const parsed = Number(value);
    return Number.isSafeInteger(parsed) && parsed >= 0 && parsed < Number.MAX_SAFE_INTEGER
      ? parsed
      : null;
  }
  return null;
}

/**
 * Resolve the 1-based session mate index (`MATEFLIP <n>`) for one projected
 * mate row.
 *
 * A usable non-negative integer `id` (number, or all-digit string) is the
 * host's 0-based session index, so the result is `id + 1`. Missing, negative,
 * fractional, non-finite, non-numeric or otherwise unusable ids fall back to
 * the 0-based list `position` (`position + 1`). The returned value is still
 * only the index the panel sends; the host owns the range check, the kind and
 * reference refusals, and every placement update.
 */
export function mateSessionIndex(row: MateIndexRow, position: number): number {
  const id = sessionIdOf(row.id);
  return id === null ? position + 1 : id + 1;
}
