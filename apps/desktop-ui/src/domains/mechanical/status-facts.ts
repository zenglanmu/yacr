// Mechanical status-bar facts: the short label of the document's stored length
// unit.
//
// Only a named length unit has a label. The untyped `drawing` token, a missing
// value or a token this build does not name yields no label at all, so the bar
// never assumes a unit system in their place. The selected-object count is not
// duplicated here: the bar calls the shared `selectionCount` rule directly.
const NAMED_LENGTH_UNIT_LABELS: ReadonlyMap<string, string> = new Map([
  ['mm', 'MM'],
  ['cm', 'CM'],
  ['m', 'M'],
  ['in', 'IN'],
  ['ft', 'FT'],
]);

/**
 * The short label (`MM`, `CM`, `M`, `IN`, `FT`) of a stored length-unit token,
 * or `null` when the value is untyped, absent, malformed or unknown.
 */
export function namedLengthUnitLabel(unit: unknown): string | null {
  if (typeof unit !== 'string') return null;
  return NAMED_LENGTH_UNIT_LABELS.get(unit) ?? null;
}
