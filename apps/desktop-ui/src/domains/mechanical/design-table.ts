// Design Table view helpers: pure, DOM-free and translation-free.
//
// The host's `cad_param_list` answer owns the matrix. Each row carries one
// effective cell per named configuration (same order as `configurations`);
// these helpers only pick the cell for one configuration, format its value
// without inventing precision and name the status marker. A missing cell stays
// `null` so the component shows a placeholder rather than a fabricated value.
import { formatParamNumber, paramStatusKey } from '../../params/params.ts';
import type { ParamConfigCell, ParamConfigRow, ParamRow } from '../../params/params.ts';

/**
 * The cell of `row` belonging to `configuration`, or `null` when the host
 * supplied none (for example an older host that omits `configs`).
 *
 * The cell is matched by exact configuration name, so reordering the display
 * columns never shifts a value to another configuration.
 */
export function designTableCell(
  row: ParamRow,
  configuration: ParamConfigRow,
): ParamConfigCell | null {
  for (const cell of row.configs) {
    if (cell.name === configuration.name) return cell;
  }
  return null;
}

/**
 * The cell's effective value with the row's unit (`6 mm`, `10`), or `—` when
 * the host sent no cell. The number trims binary trailing zeros only.
 */
export function formatDesignTableCell(cell: ParamConfigCell | null, row: ParamRow): string {
  if (cell === null) return '\u2014';
  const value = formatParamNumber(cell.value);
  return row.unit === null ? value : `${value} ${row.unit}`;
}

/**
 * The catalog key for a cell's visible status marker, or `null`.
 *
 * `inherited` has no marker, and an unknown token is not mapped to a claim
 * (its raw token still reaches the DOM through `data-status`).
 */
export function designTableCellStatusKey(cell: ParamConfigCell | null): string | null {
  if (cell === null || cell.status === 'inherited') return null;
  return paramStatusKey(cell.status);
}
