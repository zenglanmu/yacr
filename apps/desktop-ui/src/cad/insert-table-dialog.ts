// Insert Table dialog model (pure data, no React/DOM).
//
// The dialog is the reference layout for the insert-table form: `Table style`,
// `Insert options`, `Insertion behavior`, `Column & row settings` and
// `Set cell styles`, with `OK` / `Cancel` / `Help` in the footer. This build has
// exactly one real writer for that form — the typed
// `TABLE <rows> <cols> <col_width> <row_height> <x> <y>` host command — so the
// dialog projects precisely the five values that command takes and nothing else:
//
//   * rows (the reference form calls this `Data rows`),
//   * columns,
//   * column width and row height,
//   * the insert origin (X/Y).
//
// Everything else in the reference form is a disabled placeholder with a pending
// note, because the host has no named table-style table, no data link manager,
// no data extraction and no per-row (title/header/data) cell styles on creation.
// The origin is this build's documented extension: the command takes it as its
// last two arguments, so it is typed here instead of picked in the drawing; its
// seed is the real reported cursor position, or `0,0` when none is reported.
//
// The numbers are assembled and validated here so the dialog never sends a line
// the host would refuse for a reason the chrome could have caught: the same
// integer/positive/decimal shapes the frontend grammar (`argument-commands.ts`)
// admits, plus the host's own caps (`1000` rows, `1000` columns, `100000`
// cells). Every semantic refusal stays the host's.
import { tableStyleOf } from './cad-status.ts';
import type { CadStatus } from './cad-status.ts';

/** The five editable values, in the reference form's reading order. */
export type InsertTableField =
  | 'columns'
  | 'columnWidth'
  | 'rows'
  | 'rowHeight'
  | 'originX'
  | 'originY';

/** Every editable field, in the order the dialog shows (and reports) them. */
export const INSERT_TABLE_FIELDS: readonly InsertTableField[] = Object.freeze([
  'columns',
  'columnWidth',
  'rows',
  'rowHeight',
  'originX',
  'originY',
]);

/** The host's `TABLE` creation caps (`table.create_too_large`). */
export const INSERT_TABLE_MAX_ROWS = 1000;
export const INSERT_TABLE_MAX_COLS = 1000;
export const INSERT_TABLE_MAX_CELLS = 100_000;

/** The draft: every field is the exact text the command line will carry. */
export interface InsertTableDraft {
  readonly columns: string;
  readonly columnWidth: string;
  readonly rows: string;
  readonly rowHeight: string;
  readonly originX: string;
  readonly originY: string;
}

/** The reference form's default values for one empty table. */
export const INSERT_TABLE_DEFAULTS: InsertTableDraft = Object.freeze({
  columns: '5',
  columnWidth: '2.5',
  rows: '1',
  rowHeight: '1',
  originX: '0',
  originY: '0',
});

/** What the dialog reads from the live status; nothing here is invented. */
export interface InsertTableModel {
  readonly hasDocument: boolean;
  readonly loading: boolean;
  /** The selected table's own style name, or `null` when none is reported. */
  readonly tableStyleName: string | null;
  /** The seed draft: reference defaults plus the real reported cursor point. */
  readonly defaults: InsertTableDraft;
}

/** Whether typed text is the bare `TABLE` dialog selector. */
export function isInsertTableDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'TABLE';
}

/**
 * Format one number as a plain decimal the typed grammar accepts.
 *
 * `toFixed` never produces an exponent and the trailing zeros are trimmed, so a
 * cursor at `123.456` seeds `123.456` and one at exactly `12` seeds `12`. A
 * value that is not finite, or that would need exponent notation (|x| ≥ 1e21),
 * is reported as the empty string instead of a token the host cannot parse.
 */
export function formatInsertTableNumber(value: unknown): string {
  if (typeof value !== 'number' || !Number.isFinite(value)) return '';
  if (Math.abs(value) < 1e-9) return '0';
  const fixed = value.toFixed(6);
  const trimmed = fixed.includes('.') ? fixed.replace(/0+$/, '').replace(/\.$/, '') : fixed;
  return /^[+-]?[0-9]+(?:\.[0-9]+)?$/.test(trimmed) ? trimmed : '';
}

/**
 * The seed origin: the real `cad_status.cursorWorld` X/Y when the host reported
 * one, else `0,0`. Never a guessed drawing-space point.
 */
export function insertTableOrigin(
  status: Partial<CadStatus> | null | undefined,
): { readonly x: string; readonly y: string } {
  const point = status?.cursorWorld;
  if (!Array.isArray(point) || point.length < 2) return { x: '0', y: '0' };
  const x = formatInsertTableNumber(point[0]);
  const y = formatInsertTableNumber(point[1]);
  return { x: x === '' ? '0' : x, y: y === '' ? '0' : y };
}

/** Whether a document owns the table command right now (not loading). */
export function insertTableHasDocument(
  status: Partial<CadStatus> | null | undefined,
): boolean {
  const label = status?.documentLabel;
  if (typeof label !== 'string' || label.trim() === '') return false;
  return status?.loading !== true;
}

/** Project the status into the dialog's seed values. */
export function insertTableModel(
  status: Partial<CadStatus> | null | undefined,
): InsertTableModel {
  const style = tableStyleOf(status);
  const name = typeof style?.name === 'string' ? style.name.trim() : '';
  const origin = insertTableOrigin(status);
  return {
    hasDocument: insertTableHasDocument(status),
    loading: status?.loading === true,
    tableStyleName: name === '' ? null : name,
    defaults: { ...INSERT_TABLE_DEFAULTS, originX: origin.x, originY: origin.y },
  };
}

/** The seed draft on its own (what the dialog's first render uses). */
export function insertTableDefaults(
  status: Partial<CadStatus> | null | undefined,
): InsertTableDraft {
  return insertTableModel(status).defaults;
}

const INTEGER_TOKEN = /^[0-9]+$/;
const SIGNED_DECIMAL = /^[+-]?[0-9]+(?:\.[0-9]+)?$/;
const POSITIVE_DECIMAL = /^[0-9]+(?:\.[0-9]+)?$/;

/** The cap one count field is judged against, and its message placeholders. */
export function insertTableFieldLimit(field: InsertTableField): number | null {
  if (field === 'columns') return INSERT_TABLE_MAX_COLS;
  if (field === 'rows') return INSERT_TABLE_MAX_ROWS;
  return null;
}

/**
 * The message key for one field's first problem, or `null` when it is usable.
 *
 * The shapes mirror the frontend's typed grammar exactly (`3`, `2.5`, `-10.5`;
 * never `1e3`, `.5`, `5.` or an empty token), and the counts are additionally
 * held to the host's own caps so OK never sends a line the host refuses for a
 * dimension it already documents.
 */
export function insertTableFieldError(
  field: InsertTableField,
  draft: InsertTableDraft,
): string | null {
  const text = draft[field].trim();
  switch (field) {
    case 'columns':
    case 'rows': {
      const key = field === 'columns'
        ? 'insert_table_dialog.error.columns'
        : 'insert_table_dialog.error.rows';
      if (!INTEGER_TOKEN.test(text)) return key;
      const count = Number(text);
      const limit = insertTableFieldLimit(field) ?? 0;
      if (count < 1 || count > limit) return key;
      return null;
    }
    case 'columnWidth':
      return POSITIVE_DECIMAL.test(text) && Number(text) > 0
        ? null
        : 'insert_table_dialog.error.column_width';
    case 'rowHeight':
      return POSITIVE_DECIMAL.test(text) && Number(text) > 0
        ? null
        : 'insert_table_dialog.error.row_height';
    default:
      return SIGNED_DECIMAL.test(text) && Number.isFinite(Number(text))
        ? null
        : 'insert_table_dialog.error.origin';
  }
}

/** Every field's message key (`null` = usable), for the per-input invalid state. */
export function insertTableFieldErrors(
  draft: InsertTableDraft,
): Readonly<Record<InsertTableField, string | null>> {
  const errors: Record<InsertTableField, string | null> = {
    columns: null,
    columnWidth: null,
    rows: null,
    rowHeight: null,
    originX: null,
    originY: null,
  };
  for (const field of INSERT_TABLE_FIELDS) errors[field] = insertTableFieldError(field, draft);
  return errors;
}

/** What OK would send: the exact line, or the first reason it cannot. */
export interface InsertTablePlan {
  readonly command: string | null;
  readonly errorKey: string | null;
  /** The field the error belongs to (`null` for the whole-table cell cap). */
  readonly errorField: InsertTableField | null;
  readonly errorParams: Readonly<Record<string, string>>;
}

const NO_PLAN_ERRORS: Readonly<Record<string, string>> = Object.freeze({});

/**
 * Assemble `TABLE <rows> <cols> <col_width> <row_height> <x> <y>`.
 *
 * The order is the host grammar's (rows first, then columns); the six tokens are
 * the trimmed field texts, so the line is exactly what the user typed where the
 * value is legal and nothing is rounded or re-formatted behind their back.
 */
export function insertTablePlan(draft: InsertTableDraft): InsertTablePlan {
  for (const field of INSERT_TABLE_FIELDS) {
    const error = insertTableFieldError(field, draft);
    if (error === null) continue;
    const limit = insertTableFieldLimit(field);
    return {
      command: null,
      errorKey: error,
      errorField: field,
      errorParams: limit === null ? NO_PLAN_ERRORS : { max: String(limit) },
    };
  }
  const rows = draft.rows.trim();
  const columns = draft.columns.trim();
  const cells = Number(rows) * Number(columns);
  if (cells > INSERT_TABLE_MAX_CELLS) {
    return {
      command: null,
      errorKey: 'insert_table_dialog.error.cells',
      errorField: null,
      errorParams: { cells: String(cells), max: String(INSERT_TABLE_MAX_CELLS) },
    };
  }
  return {
    command: `TABLE ${rows} ${columns} ${draft.columnWidth.trim()} `
      + `${draft.rowHeight.trim()} ${draft.originX.trim()} ${draft.originY.trim()}`,
    errorKey: null,
    errorField: null,
    errorParams: NO_PLAN_ERRORS,
  };
}

/** Whether OK may send: a valid line, a ready document and no command in flight. */
export function insertTableOkAllowed(
  status: Partial<CadStatus> | null | undefined,
  busy: boolean,
  command: string | null,
): boolean {
  if (busy || command === null) return false;
  return insertTableHasDocument(status);
}

/**
 * The `Set cell styles` rows, in the reference form's order.
 *
 * All three are placeholders: `TABLE` creates every cell with the host's
 * `Standard` style and has no title/header/data row styles, so the values are
 * the reference defaults shown disabled, never a writable choice this build
 * would silently drop.
 */
export const INSERT_TABLE_CELL_STYLE_ROWS: readonly {
  readonly id: string;
  readonly labelKey: string;
  readonly valueKey: string;
}[] = Object.freeze([
  {
    id: 'first_row',
    labelKey: 'insert_table_dialog.field.first_row_style',
    valueKey: 'insert_table_dialog.style.title',
  },
  {
    id: 'second_row',
    labelKey: 'insert_table_dialog.field.second_row_style',
    valueKey: 'insert_table_dialog.style.header',
  },
  {
    id: 'other_rows',
    labelKey: 'insert_table_dialog.field.other_row_styles',
    valueKey: 'insert_table_dialog.style.data',
  },
]);

/** How many preview cells the dialog draws at most (a bounded, real grid). */
export const INSERT_TABLE_PREVIEW_MAX_COLUMNS = 8;
export const INSERT_TABLE_PREVIEW_MAX_ROWS = 6;

/** The preview grid derived from the draft, or `null` when the counts are not usable. */
export function insertTableCellPreview(
  draft: InsertTableDraft,
): { readonly columns: number; readonly rows: number; readonly clipped: boolean } | null {
  if (insertTableFieldError('columns', draft) !== null) return null;
  if (insertTableFieldError('rows', draft) !== null) return null;
  const columns = Number(draft.columns.trim());
  const rows = Number(draft.rows.trim());
  return {
    columns: Math.min(columns, INSERT_TABLE_PREVIEW_MAX_COLUMNS),
    rows: Math.min(rows, INSERT_TABLE_PREVIEW_MAX_ROWS),
    clipped: columns > INSERT_TABLE_PREVIEW_MAX_COLUMNS || rows > INSERT_TABLE_PREVIEW_MAX_ROWS,
  };
}
