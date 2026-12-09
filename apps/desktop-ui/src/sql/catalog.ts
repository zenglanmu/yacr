// Catalog discovery for the SQL console's table browser.
//
// The browser reads the same `yacr-sql/1` catalog the plugin API exposes:
// `sql_tables` for the table list and `sql_columns` for one table's columns
// (`SHOW TABLES` carries the same summary). Queries are parameterized wherever
// a value can vary; only the two identifiers below are quoted into the text,
// and both come from the host catalog, never from free-form user input.

import type { SqlScalar, SqlStatementResult } from './client.ts';

/** One row of `sql_tables` (or `SHOW TABLES`). */
export interface SqlTableSummary {
  readonly name: string;
  readonly domain: string;
  readonly writable: boolean;
  readonly columnCount: number;
}

/** One row of `sql_columns`. */
export interface SqlColumn {
  readonly name: string;
  readonly type: string;
  readonly nullable: boolean;
  readonly update: boolean;
  readonly insert: boolean;
  readonly generated: boolean;
  readonly primaryKey: boolean;
}

/** The fixed statement that lists tables; column names match `sql_tables`. */
export const LIST_TABLES_SQL =
  'SELECT name, domain, writable, columns FROM sql_tables ORDER BY name';

/** The fixed statement that lists one table's columns, bound by `?`. */
export const LIST_COLUMNS_SQL =
  'SELECT "column", type, nullable, update, insert, generated, primary_key ' +
  'FROM sql_columns WHERE table_name = ? ORDER BY "column"';

/** How many rows a double-clicked table previews. */
export const TABLE_PREVIEW_LIMIT = 500;

/** Quote one SQL identifier (`"` doubled), for a catalog name. */
export function quoteIdentifier(name: string): string {
  return `"${name.replaceAll('"', '""')}"`;
}

/** The statement a double-clicked table runs. */
export function tablePreviewSql(table: string, limit = TABLE_PREVIEW_LIMIT): string {
  const bounded = Number.isSafeInteger(limit) && limit > 0 ? limit : TABLE_PREVIEW_LIMIT;
  return `SELECT * FROM ${quoteIdentifier(table)} LIMIT ${bounded};`;
}

/**
 * One-cell update, keyed by the table's primary key.
 *
 * The values are **named** bindings, so the statement cannot become SQL text
 * and is immune to positional-parameter order. The identifiers come from the
 * catalog, not from the editor.
 */
export function updateCellSql(table: string, column: string, primaryKey: string): string {
  return `UPDATE ${quoteIdentifier(table)} SET ${quoteIdentifier(column)} = :value ` +
    `WHERE ${quoteIdentifier(primaryKey)} = :key`;
}

function columnIndex(result: SqlStatementResult, column: string): number {
  const wanted = column.toLowerCase();
  const index = result.columns.findIndex(candidate => candidate.toLowerCase() === wanted);
  if (index < 0) throw new Error(`sql.invalid_answer: ${column}`);
  return index;
}

function stringCell(
  result: SqlStatementResult,
  row: readonly SqlScalar[],
  column: string,
): string {
  const value = row[columnIndex(result, column)];
  if (typeof value !== 'string') throw new Error(`sql.invalid_answer: ${column}`);
  return value;
}

function booleanCell(
  result: SqlStatementResult,
  row: readonly SqlScalar[],
  column: string,
): boolean {
  const value = row[columnIndex(result, column)];
  if (typeof value !== 'boolean') throw new Error(`sql.invalid_answer: ${column}`);
  return value;
}

function integerCell(
  result: SqlStatementResult,
  row: readonly SqlScalar[],
  column: string,
): number {
  const value = row[columnIndex(result, column)];
  if (typeof value !== 'number' || !Number.isSafeInteger(value)) {
    throw new Error(`sql.invalid_answer: ${column}`);
  }
  return value;
}

/** The one in-memory database `SHOW DATABASES` reports. */
export interface SqlDatabaseInfo {
  readonly id: string;
  readonly document: string;
  readonly revision: number;
}

/** Decode `SHOW DATABASES`; `null` when the answer has no row. */
export function databaseFromResult(
  result: SqlStatementResult | undefined | null,
): SqlDatabaseInfo | null {
  if (result === undefined || result === null) return null;
  const row = result.rows[0];
  if (row === undefined) return null;
  return {
    id: stringCell(result, row, 'id'),
    document: stringCell(result, row, 'document'),
    revision: integerCell(result, row, 'revision'),
  };
}

/** Decode `LIST_TABLES_SQL`'s answer; anything else is an invalid answer. */
export function tablesFromResult(result: SqlStatementResult): readonly SqlTableSummary[] {
  return result.rows
    .map(row => ({
      name: stringCell(result, row, 'name'),
      domain: stringCell(result, row, 'domain'),
      writable: booleanCell(result, row, 'writable'),
      columnCount: integerCell(result, row, 'columns'),
    }))
    .sort((left, right) => left.name.localeCompare(right.name));
}

/** Decode `LIST_COLUMNS_SQL`'s answer. */
export function columnsFromResult(result: SqlStatementResult): readonly SqlColumn[] {
  return result.rows.map(row => ({
    name: stringCell(result, row, 'column'),
    type: stringCell(result, row, 'type'),
    nullable: booleanCell(result, row, 'nullable'),
    update: booleanCell(result, row, 'update'),
    insert: booleanCell(result, row, 'insert'),
    generated: booleanCell(result, row, 'generated'),
    primaryKey: booleanCell(result, row, 'primary_key'),
  }));
}

/** The primary key an editable result needs, or `null`. */
export function primaryKeyOf(
  columns: readonly SqlColumn[],
): SqlColumn | null {
  return columns.find(column => column.primaryKey) ?? null;
}

/** Whether one column can be edited through an `UPDATE`. */
export function columnIsEditable(column: SqlColumn): boolean {
  return column.update && !column.generated;
}

/** A value the user typed, or the reason it cannot be sent as that type. */
export type CellInput =
  | { readonly ok: true; readonly value: SqlScalar }
  | { readonly ok: false; readonly problem: CellInputProblem };

/** Stable codes the caller maps to localized messages. */
export type CellInputProblem =
  | 'sql.editInvalidInteger'
  | 'sql.editInvalidReal'
  | 'sql.editInvalidBoolean';

/** Parse a cell input according to the catalog type; text stays verbatim. */
export function parseCellInput(type: string, text: string): CellInput {
  const trimmed = text.trim();
  switch (type) {
    case 'integer': {
      if (!/^[+-]?\d+$/.test(trimmed)) return { ok: false, problem: 'sql.editInvalidInteger' };
      const value = Number(trimmed);
      if (!Number.isSafeInteger(value)) return { ok: false, problem: 'sql.editInvalidInteger' };
      return { ok: true, value };
    }
    case 'real': {
      if (trimmed.length === 0) return { ok: false, problem: 'sql.editInvalidReal' };
      const value = Number(trimmed);
      if (!Number.isFinite(value)) return { ok: false, problem: 'sql.editInvalidReal' };
      return { ok: true, value };
    }
    case 'boolean': {
      const lowered = trimmed.toLowerCase();
      if (lowered === 'true' || lowered === '1') return { ok: true, value: true };
      if (lowered === 'false' || lowered === '0') return { ok: true, value: false };
      return { ok: false, problem: 'sql.editInvalidBoolean' };
    }
    default:
      return { ok: true, value: text };
  }
}
