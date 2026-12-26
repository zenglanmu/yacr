// Design Table view helpers: pure, DOM-free and translation-free.
//
// The host's `cad_param_list` answer owns the matrix. Each row carries one
// effective cell per named configuration (same order as `configurations`);
// these helpers only pick the cell for one configuration, format its value
// without inventing precision and name the status marker. A missing cell stays
// `null` so the component shows a placeholder rather than a fabricated value.
import { formatParamNumber, paramStatusKey } from '../../params/params.ts';
import type { ParamConfigCell, ParamConfigRow, ParamRow } from '../../params/params.ts';

/** One matrix column in display order: parameter name, base value, configurations. */
export type DesignTableColumn =
  | { readonly kind: 'param' }
  | { readonly kind: 'base' }
  | { readonly kind: 'config'; readonly config: ParamConfigRow };

/**
 * The matrix columns in display order: the parameter label, the read-only base
 * value, then every named configuration in host order. With no named
 * configurations the matrix still has the parameter and base columns.
 */
export function designTableColumns(
  configurations: readonly ParamConfigRow[],
): readonly DesignTableColumn[] {
  return [
    { kind: 'param' },
    { kind: 'base' },
    ...configurations.map(config => ({ kind: 'config' as const, config })),
  ];
}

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
 * A number with the row's unit (`6 mm`, `10`), or `—` for a non-finite value
 * (the same placeholder `formatParamNumber` yields). No precision is invented:
 * integer values drop their `.0` through `formatParamNumber`.
 */
export function formatDesignTableNumber(value: number, row: ParamRow): string {
  const number = formatParamNumber(value);
  if (number === '\u2014') return number;
  return row.unit === null ? number : `${number} ${row.unit}`;
}

/**
 * The cell's effective value with the row's unit (`6 mm`, `10`), or `—` when
 * the host sent no cell. The number trims binary trailing zeros only.
 */
export function formatDesignTableCell(cell: ParamConfigCell | null, row: ParamRow): string {
  if (cell === null) return '\u2014';
  return formatDesignTableNumber(cell.value, row);
}

/**
 * The row's read-only base value with its unit (`6 mm`, `10`), independent of
 * the active configuration. A non-finite base renders as `—`; the parsed row's
 * `base` is already finite (a non-finite wire value falls back to `0`).
 */
export function formatDesignTableBase(row: ParamRow): string {
  return formatDesignTableNumber(row.base, row);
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

/**
 * Whether the matrix offers inline editing for `cell`.
 *
 * A suppressed cell is not editable (the user unsuppresses it first); a
 * missing cell has no value to seed an edit with. Both inherited and
 * overridden cells can be edited, which writes an override through CONFIGSET.
 */
export function designTableCellEditable(cell: ParamConfigCell | null): boolean {
  return cell !== null && cell.status !== 'suppressed';
}

/**
 * The initial text of the inline edit input for `cell`: the effective number
 * without the row's unit (so the expression can be edited as-is), or the empty
 * string when the host sent no cell.
 */
export function designTableCellEditSeed(cell: ParamConfigCell | null): string {
  if (cell === null) return '';
  return formatParamNumber(cell.value);
}

/**
 * `DESIGNTABLEEXPORT <path.csv>`: export the design table to a CSV file.
 *
 * The host's argument parser admits one non-empty path token with no
 * whitespace, so an empty path, a path with internal whitespace or any control
 * character is refused locally and becomes `null`. The trimmed tail keeps its
 * typed spelling and case; every semantic refusal (no configurations, no
 * document, unwritable destination) stays the host's.
 */
export function designTableExportCommand(path: string): string | null {
  const destination = path.trim();
  if (destination === '') return null;
  if (/[\s\u0000-\u001f\u007f-\u009f]/.test(destination)) return null;
  return `DESIGNTABLEEXPORT ${destination}`;
}

/**
 * `DESIGNTABLEIMPORT <path.csv>`: import a design table from a CSV file.
 *
 * The same single-token rule as the export path: an empty path, a path with
 * internal whitespace or any control character is refused locally and becomes
 * `null`. The trimmed tail keeps its typed spelling and case (no `.csv` suffix
 * is enforced here); every semantic refusal (unreadable file, malformed CSV,
 * no document) stays the host's.
 */
export function designTableImportCommand(path: string): string | null {
  const source = path.trim();
  if (source === '') return null;
  if (/[\s\u0000-\u001f\u007f-\u009f]/.test(source)) return null;
  return `DESIGNTABLEIMPORT ${source}`;
}
