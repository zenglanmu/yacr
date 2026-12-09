// Contract tests for the SQL table browser's catalog decoding and statements.
//
// No DOM is involved: the panel's table list, identifiers, cell parsing and the
// one-cell UPDATE statement are pure functions in `src/sql/catalog.ts`. The
// final section pins the wiring the TSX files must keep (the console delegates
// to the browser/grid, and the grid uses the clipboard/CSV helpers).
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  LIST_COLUMNS_SQL,
  LIST_TABLES_SQL,
  TABLE_PREVIEW_LIMIT,
  columnIsEditable,
  columnsFromResult,
  databaseFromResult,
  parseCellInput,
  primaryKeyOf,
  quoteIdentifier,
  tablePreviewSql,
  tablesFromResult,
  updateCellSql,
} from '../src/sql/catalog.ts';
import { readCatalog, readCss, readModule } from './helpers.ts';

function answer(columns, rows) {
  return {
    sql: '',
    status: 'read',
    columns,
    rows,
    rowCount: rows.length,
    rowsAffected: 0,
    affectedIds: [],
    revision: null,
    message: '',
  };
}

test('catalog names are quoted, and both identifiers are escaped', () => {
  assert.equal(quoteIdentifier('entities'), '"entities"');
  assert.equal(quoteIdentifier('a"b'), '"a""b"');
  assert.equal(
    tablePreviewSql('entities', 25),
    'SELECT * FROM "entities" LIMIT 25;',
  );
  assert.match(tablePreviewSql('entities'), new RegExp(`LIMIT ${TABLE_PREVIEW_LIMIT};$`));
  assert.equal(
    updateCellSql('entities', 'text', 'id'),
    'UPDATE "entities" SET "text" = :value WHERE "id" = :key',
  );
  assert.ok(!updateCellSql('entities', 'text', 'id').includes('Editable value'));
});

test('table and column answers decode by name, not by position', () => {
  const tables = tablesFromResult(answer(
    ['columns', 'writable', 'domain', 'name'],
    [
      [7, true, 'common', 'entities'],
      [3, false, 'system', 'sql_tables'],
    ],
  ));
  assert.deepEqual(tables, [
    { name: 'entities', domain: 'common', writable: true, columnCount: 7 },
    { name: 'sql_tables', domain: 'system', writable: false, columnCount: 3 },
  ]);
  const columns = columnsFromResult(answer(
    ['primary_key', 'generated', 'insert', 'update', 'nullable', 'type', 'column'],
    [[true, false, true, true, false, 'integer', 'id']],
  ));
  assert.deepEqual(columns, [{
    name: 'id',
    type: 'integer',
    nullable: false,
    update: true,
    insert: true,
    generated: false,
    primaryKey: true,
  }]);
  assert.equal(primaryKeyOf(columns)?.name, 'id');
  assert.equal(columnIsEditable(columns[0]), true);
  assert.equal(columnIsEditable({ ...columns[0], generated: true }), false);
  assert.deepEqual(
    databaseFromResult(answer(['id', 'document', 'revision'], [['7', '12', 4]])),
    { id: '7', document: '12', revision: 4 },
  );
  assert.equal(databaseFromResult(undefined), null);
});

test('a malformed catalog answer is refused instead of decoded into blanks', () => {
  assert.throws(
    () => tablesFromResult(answer(['name', 'domain', 'writable', 'columns'], [['entities', 'common', 'yes', 3]])),
    /sql\.invalid_answer: writable/,
  );
  assert.throws(
    () => columnsFromResult(answer(['column'], [['id']])),
    /sql\.invalid_answer: type/,
  );
});

test('cell input follows the catalog type and never guesses', () => {
  assert.deepEqual(parseCellInput('integer', ' 42 '), { ok: true, value: 42 });
  assert.deepEqual(parseCellInput('integer', '4.2'), { ok: false, problem: 'sql.editInvalidInteger' });
  assert.deepEqual(parseCellInput('real', '1.5e2'), { ok: true, value: 150 });
  assert.deepEqual(parseCellInput('real', ''), { ok: false, problem: 'sql.editInvalidReal' });
  assert.deepEqual(parseCellInput('boolean', 'TRUE'), { ok: true, value: true });
  assert.deepEqual(parseCellInput('boolean', '0'), { ok: true, value: false });
  assert.deepEqual(parseCellInput('boolean', 'maybe'), { ok: false, problem: 'sql.editInvalidBoolean' });
  assert.deepEqual(parseCellInput('text', '  kept  '), { ok: true, value: '  kept  ' });
});

test('the console delegates the browser, grid and edit statements', async () => {
  const source = await readModule('sql/SqlConsole.tsx');
  assert.ok(source.includes("import { ResultGrid } from './ResultGrid.tsx';"));
  assert.ok(source.includes("import { SchemaBrowser } from './SchemaBrowser.tsx';"));
  assert.ok(source.includes('LIST_COLUMNS_SQL'));
  assert.ok(source.includes('tablePreviewSql(table.name)'));
  assert.ok(source.includes('updateCellSql(view.table.name, column.name, primaryKey.name)'));
  assert.ok(source.includes("t('sql.stagedHint')"));
  const browser = await readModule('sql/SchemaBrowser.tsx');
  assert.ok(browser.includes('sql.filterTables'));
  assert.ok(browser.includes('sql.noMatchingTables'));
  const grid = await readModule('sql/ResultGrid.tsx');
  assert.ok(grid.includes("from '../clipboard.ts'"));
  assert.ok(grid.includes('downloadTextFile('));
  assert.ok(grid.includes('csvDownloadText('));
  assert.ok(grid.includes("t('sql.exportCsv')"));
  const css = await readCss();
  for (const selector of [
    '.sql-console__schema',
    '.sql-console__schema-filter',
    '.sql-console__result-actions',
    '.sql-console__cell-input',
    '.sql-console__staged',
  ]) {
    assert.ok(css.includes(selector), `${selector} is styled`);
  }
  assert.equal(LIST_TABLES_SQL.includes('sql_tables'), true);
  assert.equal(LIST_COLUMNS_SQL.includes('WHERE table_name = ?'), true);
  // `cad_api_poll` drains every completed outcome, so the client serializes
  // requests; a schema read in flight must not steal a Run answer.
  const client = await readModule('sql/client.ts');
  assert.ok(client.includes('let lane: Promise<unknown> = Promise.resolve();'));
  assert.ok(client.includes('lane.then(() => runSqlNow(sql, params))'));
});

test('the new SQL copy is present in both catalogs', async () => {
  for (const locale of ['en', 'zh-CN']) {
    const catalog = await readCatalog(locale);
    for (const key of [
      'sql.tables',
      'sql.copy',
      'sql.exportCsv',
      'sql.edit',
      'sql.stagedHint',
      'sql.editInvalidInteger',
    ]) {
      assert.equal(typeof catalog[key], 'string', `${locale}: ${key}`);
    }
  }
});
