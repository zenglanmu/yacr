// Strict validation for the optional style-usage pair on `cad_status` style
// rows (`dimStyles[]`, `mleaderStyles[]`, `textStyles[]`).
//
// Split out of `cad-status-parse.ts` for the code-size gate. An older host
// omits both `inUse` and `usageCount` (the chrome keeps the Styles in use
// filter pending). A newer host carries both, and they must agree: `inUse` is
// exactly `usageCount > 0`. A half-present or contradictory pair is a malformed
// row, never a defaulted zero.

/** Whether one row's optional `inUse`/`usageCount` pair is well formed. */
export function isValidStyleUsage(style: Record<string, unknown>): boolean {
  const hasInUse = style.inUse !== undefined;
  const hasCount = style.usageCount !== undefined;
  if (!hasInUse && !hasCount) return true;
  if (hasInUse !== hasCount) return false;
  return typeof style.inUse === 'boolean'
    && typeof style.usageCount === 'number'
    && Number.isSafeInteger(style.usageCount)
    && style.usageCount >= 0
    && style.inUse === (style.usageCount > 0);
}
