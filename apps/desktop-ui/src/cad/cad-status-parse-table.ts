// Strict validation for the two additive table blocks: `cad_status.tableStyle`
// (the selected table's style snapshot) and `cad_status.tableCell` (the 1-based
// cell the user is pointing at).
//
// Split out of `cad-status-parse.ts` for the code-size gate, exactly like the
// grip and polar blocks. Both blocks are optional as a whole: a host that
// predates them omits the key and must keep parsing, and the readers then fall
// back to "not reported" (no style dialog row, every cell-addressed ribbon row
// pending) rather than a guessed value.
//
// When present, `tableCell` is the host's own answer: a positive 1-based
// `row`/`col` on a named table, with the table's grid dimensions when the host
// reported them. Zero, a negative or a fraction is out of the address space, and
// an address beyond the reported grid is exactly the "wrong cell" case the block
// exists to prevent — each is a contract violation, never a value to clamp.

function isRecord(value: unknown): value is Record<string, unknown> {
  return Boolean(value) && typeof value === 'object' && !Array.isArray(value);
}

/** Whether `raw` is a positive integer (`1`, `2`, …) — never `0`, a fraction or a string. */
function isPositiveInteger(raw: unknown): boolean {
  return typeof raw === 'number' && Number.isInteger(raw) && raw > 0;
}

/** Whether `value` is one well-formed table-style row value set. */
export function isTableStyleRow(value: unknown): boolean {
  if (!isRecord(value)) return false;
  const row = value;
  return typeof row.textHeight === 'number' && Number.isFinite(row.textHeight) && row.textHeight > 0
    && typeof row.textStyleName === 'string'
    && typeof row.alignment === 'string'
    && ['TL', 'TC', 'TR', 'ML', 'MC', 'MR', 'BL', 'BC', 'BR'].includes(row.alignment);
}

/** Whether `value` is one well-formed `tableStyle` block. */
export function isTableStyleStatus(value: unknown): boolean {
  if (!isRecord(value)) return false;
  const style = value;
  const finite = (raw: unknown): boolean => typeof raw === 'number' && Number.isFinite(raw);
  return typeof style.tableId === 'string' && style.tableId.trim().length > 0
    && typeof style.name === 'string' && style.name.trim().length > 0
    && typeof style.description === 'string'
    && finite(style.horizontalMargin) && (style.horizontalMargin as number) >= 0
    && finite(style.verticalMargin) && (style.verticalMargin as number) >= 0
    && isTableStyleRow(style.dataRow)
    && (style.titleRow === undefined || style.titleRow === null || isTableStyleRow(style.titleRow))
    && (style.headerRow === undefined || style.headerRow === null || isTableStyleRow(style.headerRow))
    && typeof style.titleSuppressed === 'boolean'
    && typeof style.headerSuppressed === 'boolean';
}

/** Whether `value` is one well-formed `tableCell` block. */
export function isTableCellStatus(value: unknown): boolean {
  if (!isRecord(value)) return false;
  const cell = value;
  if (typeof cell.entityId !== 'string' || cell.entityId.trim().length === 0) return false;
  if (!isPositiveInteger(cell.row) || !isPositiveInteger(cell.col)) return false;
  // The grid dimensions are optional, but a reported one must be a real count and
  // must still contain the reported address: an out-of-grid cell is the exact
  // "address a cell the user did not point at" mistake this block prevents.
  const rows = cell.rows;
  const cols = cell.cols;
  if (rows !== undefined) {
    if (!isPositiveInteger(rows) || (cell.row as number) > (rows as number)) return false;
  }
  if (cols !== undefined) {
    if (!isPositiveInteger(cols) || (cell.col as number) > (cols as number)) return false;
  }
  // The lock/state byte is optional; when present it must be one whole byte,
  // never a string, fraction or out-of-range number.
  const state = cell.state;
  if (state !== undefined) {
    if (typeof state !== 'number' || !Number.isInteger(state) || state < 0 || state > 255) return false;
  }
  // The stored data-format triple is optional (an older host omits the key), but
  // when present all three members must be real strings: a missing or non-string
  // token would become a guessed format in the dialog, so it is refused instead.
  if (cell.format !== undefined) {
    const format = cell.format;
    if (!isRecord(format)) return false;
    if (typeof format.dataType !== 'string' || format.dataType.trim().length === 0) return false;
    if (typeof format.unitType !== 'string' || format.unitType.trim().length === 0) return false;
    if (typeof format.formatString !== 'string') return false;
  }
  return true;
}

/**
 * Validate `cad_status.tableStyle` and `cad_status.tableCell` in place.
 *
 * Absent (or `null`, the host's own "no cell is picked") is tolerated: the
 * ribbon then keeps every cell-addressed row pending. A present block must be one
 * well-formed address on a named table; anything else throws the chrome's
 * `CAD_STATUS_INVALID` contract error instead of being coerced into a cell the
 * user never picked.
 */
export function parseTableCellBlock(status: Record<string, unknown>): void {
  if (status.tableStyle !== undefined && status.tableStyle !== null
    && !isTableStyleStatus(status.tableStyle)) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.tableCell === undefined || status.tableCell === null) return;
  if (!isTableCellStatus(status.tableCell)) throw Error('CAD_STATUS_INVALID');
}
