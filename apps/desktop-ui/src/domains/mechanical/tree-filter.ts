// Local, presentation-only filtering for the mechanical design tree.
//
// The filter never talks to the host: it narrows a projection that was already
// read into the UI. Matching is a plain case-insensitive substring over a row's
// kind, token, status and (when the caller supplies it) its displayed label.
// The host order is preserved, duplicate rows are kept, and the input array is
// never mutated.

import type { MechanicalRow } from './tree.ts';

/** Normalise a user-typed query for case-insensitive matching. */
export function normaliseMechanicalQuery(query: string): string {
  return query.trim().toLowerCase();
}

/**
 * Narrow the design-tree rows to those matching `query`.
 *
 * An empty or whitespace-only query returns every row in its original order.
 * `labelOf` supplies the row's translated display name so searches in any
 * locale match what the tree shows; it is optional for callers that only need
 * the machine fields.
 */
export function filterMechanicalRows(
  rows: readonly MechanicalRow[],
  query: string,
  labelOf?: (row: MechanicalRow) => string,
): MechanicalRow[] {
  const needle = normaliseMechanicalQuery(query);
  if (needle === '') return rows.slice();
  return rows.filter(row => {
    const label = labelOf?.(row) ?? '';
    return [row.kind, row.token, row.status, label]
      .some(value => value.toLowerCase().includes(needle));
  });
}
