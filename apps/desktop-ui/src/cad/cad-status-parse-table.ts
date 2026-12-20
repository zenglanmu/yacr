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

import { aciHex } from '../color/aci-palette.ts';

function isRecord(value: unknown): value is Record<string, unknown> {
  return Boolean(value) && typeof value === 'object' && !Array.isArray(value);
}

/** Whether `raw` is a positive integer (`1`, `2`, …) — never `0`, a fraction or a string. */
function isPositiveInteger(raw: unknown): boolean {
  return typeof raw === 'number' && Number.isInteger(raw) && raw > 0;
}

/** Whether `raw` is one stored sRGB triple with three byte components. */
function isRgbTriple(raw: unknown): raw is [number, number, number] {
  return Array.isArray(raw)
    && raw.length === 3
    && raw.every(channel => typeof channel === 'number'
      && Number.isInteger(channel) && channel >= 0 && channel <= 255);
}

function rgbHex(rgb: readonly [number, number, number]): string {
  return `#${rgb.map(channel => channel.toString(16).padStart(2, '0')).join('')}`;
}

/** Whether `value` is one well-formed table-style colour override. */
export function isTableStyleColor(value: unknown): boolean {
  if (!isRecord(value)) return false;
  const color = value;
  const rgb = color.rgb;
  if (!isRgbTriple(rgb)) return false;
  // The canonical ACI index is optional (a true colour has none), but when the
  // host reports one it must be a real palette entry: `0`/`256` are symbolic,
  // not colours, an index outside `1..=255` is not a palette entry, and the
  // index must name exactly the stored sRGB triple (the host computes the
  // canonical lowest index from the one palette table).
  if (color.aci !== undefined && color.aci !== null) {
    if (typeof color.aci !== 'number' || !Number.isInteger(color.aci)
      || color.aci < 1 || color.aci > 255) return false;
    if (aciHex(color.aci) !== rgbHex(rgb)) return false;
  }
  return true;
}

/** Whether `value` is one well-formed table-style border edge. */
export function isTableStyleBorder(value: unknown): boolean {
  if (!isRecord(value)) return false;
  const border = value;
  if (typeof border.visible !== 'boolean') return false;
  if (typeof border.doubleSpacing !== 'number' || !Number.isFinite(border.doubleSpacing)
    || border.doubleSpacing < 0) return false;
  if (border.color !== undefined && border.color !== null && !isTableStyleColor(border.color)) {
    return false;
  }
  if (border.lineweightHundredths !== undefined && border.lineweightHundredths !== null) {
    const lineweight = border.lineweightHundredths;
    if (typeof lineweight !== 'number' || !Number.isInteger(lineweight)
      || lineweight < 0 || lineweight > 65535) return false;
  }
  return true;
}

/** Whether `value` is one well-formed four-edge table-style border set. */
export function isTableStyleBorders(value: unknown): boolean {
  if (!isRecord(value)) return false;
  const borders = value;
  return isTableStyleBorder(borders.top)
    && isTableStyleBorder(borders.right)
    && isTableStyleBorder(borders.bottom)
    && isTableStyleBorder(borders.left);
}

/** Whether `value` is one well-formed stored data-format triple. */
export function isTableStyleFormat(value: unknown): boolean {
  if (!isRecord(value)) return false;
  return typeof value.dataType === 'string' && value.dataType.trim().length > 0
    && typeof value.unitType === 'string' && value.unitType.trim().length > 0
    && typeof value.formatString === 'string';
}

/** Whether `value` is one well-formed table-style row value set. */
export function isTableStyleRow(value: unknown): boolean {
  if (!isRecord(value)) return false;
  const row = value;
  return typeof row.textHeight === 'number' && Number.isFinite(row.textHeight) && row.textHeight > 0
    && typeof row.textStyleName === 'string'
    && typeof row.alignment === 'string'
    && ['TL', 'TC', 'TR', 'ML', 'MC', 'MR', 'BL', 'BC', 'BR'].includes(row.alignment)
    && (row.textColor === undefined || row.textColor === null || isTableStyleColor(row.textColor))
    && (row.fillColor === undefined || row.fillColor === null || isTableStyleColor(row.fillColor))
    && (row.borders === undefined || row.borders === null || isTableStyleBorders(row.borders))
    && (row.format === undefined || row.format === null || isTableStyleFormat(row.format));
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
    && typeof style.headerSuppressed === 'boolean'
    && (style.direction === undefined
      || style.direction === 'down' || style.direction === 'up');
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
