// Insert Table dialog contract (bare `TABLE`): the selector route, the pure
// model (seed values from real status, field validation, the exact command
// string, OK availability), the reference-layout groups/order, the chrome
// surface wiring, the funnel submit path and the bilingual catalog.
//
// The Rust `TABLE` command stays the authority for creation and every refusal;
// this suite pins the frontend dialog and its catalog rows.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS, LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import {
  INSERT_TABLE_CELL_STYLE_ROWS,
  INSERT_TABLE_DEFAULTS,
  INSERT_TABLE_FIELDS,
  INSERT_TABLE_MAX_CELLS,
  INSERT_TABLE_MAX_COLS,
  INSERT_TABLE_MAX_ROWS,
  INSERT_TABLE_PREVIEW_MAX_COLUMNS,
  INSERT_TABLE_PREVIEW_MAX_ROWS,
  formatInsertTableNumber,
  insertTableCellPreview,
  insertTableDefaults,
  insertTableFieldError,
  insertTableFieldErrors,
  insertTableFieldLimit,
  insertTableHasDocument,
  insertTableModel,
  insertTableOkAllowed,
  insertTableOrigin,
  insertTablePlan,
  isInsertTableDialogCommand,
} from '../src/cad/insert-table-dialog.ts';
import {
  chromeSurfaceSnapshot,
  closeInsertTable,
  openInsertTable,
  openTableStyleDialog,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /autocad|2024/i;

const DRAFT = { ...INSERT_TABLE_DEFAULTS };

function status(overrides = {}) {
  return { documentLabel: 'fixture.dwg', loading: false, ...overrides };
}

test('bare TABLE opens the dialog while every argument and sibling form stays a router line', () => {
  for (const text of ['TABLE', 'table', ' Table ', '\ttAbLe\n']) {
    assert.equal(isInsertTableDialogCommand(text), true, JSON.stringify(text));
  }
  for (const text of [
    '-TABLE',
    'TABLE 1 5 2.5 1 0 0',
    '-TABLE 1 5 2.5 1 0 0',
    'TABLEDIT 1 1 hello',
    'TABLEEXPORT out.csv',
    'TABLESTYLE',
    'TABLES',
    'TABLE2',
    '',
    null,
  ]) {
    assert.equal(isInsertTableDialogCommand(text), false, JSON.stringify(text));
  }

  assert.deepEqual(localSelectorFor('TABLE', 'desktop'), { kind: 'insertTable' });
  assert.deepEqual(localSelectorFor(' table ', 'mobile'), { kind: 'insertTable' });
  for (const text of [
    'TABLE 1 5 2.5 1 0 0',
    '-TABLE 1 5 2.5 1 0 0',
    'TABLEDIT 1 1 x',
    'TABLEEXPORT out.csv',
  ]) {
    assert.equal(localSelectorFor(text, 'desktop'), null, text);
  }
  // The neighbouring style dialog keeps its own selector.
  assert.deepEqual(localSelectorFor('TABLESTYLE', 'desktop'), { kind: 'tableStyle' });
  // The bare word is chrome-local only: the host vocabulary and admission keep
  // `TABLE` as a real command, and the argument form is still admitted.
  assert.equal(LOCAL_CHROME_COMMANDS.includes('TABLE'), false);
  setCommandCatalog(['OPEN', 'NEW', 'SAVE', 'TABLE', '-TABLE', 'TABLEDIT', 'TABLEEXPORT', 'FIT']);
  assert.deepEqual(admitCommandText('TABLE 1 5 2.5 1 0 0', { status: status() }), {
    kind: 'admitted', command: 'TABLE 1 5 2.5 1 0 0', reasonKey: null,
  });
  assert.equal(ARGUMENT_COMMANDS.TABLE.parse('1 5 2.5 1 0 0'), true);
});

test('the seed draft is the reference default plus the real reported cursor point', () => {
  assert.deepEqual(INSERT_TABLE_DEFAULTS, {
    columns: '5', columnWidth: '2.5', rows: '1', rowHeight: '1', originX: '0', originY: '0',
  });
  assert.deepEqual(INSERT_TABLE_FIELDS, [
    'columns', 'columnWidth', 'rows', 'rowHeight', 'originX', 'originY',
  ]);

  // No status and no cursor: 0,0 and no table style name, never a guessed value.
  const empty = insertTableModel(null);
  assert.equal(empty.hasDocument, false);
  assert.equal(empty.loading, false);
  assert.equal(empty.tableStyleName, null);
  assert.deepEqual(empty.defaults, INSERT_TABLE_DEFAULTS);
  assert.deepEqual(insertTableOrigin(undefined), { x: '0', y: '0' });
  assert.deepEqual(insertTableOrigin({ cursorWorld: null }), { x: '0', y: '0' });
  assert.deepEqual(insertTableOrigin({ cursorWorld: [1, 2] }), { x: '1', y: '2' });
  assert.deepEqual(insertTableOrigin({ cursorWorld: [Number.NaN, 2] }), { x: '0', y: '2' });

  // A real cursor seeds the origin, never the drawing's stored point.
  const seeded = insertTableModel(status({
    cursorWorld: [123.456, -10.5, 0],
    tableStyle: { tableId: 't1', name: 'Standard' },
  }));
  assert.equal(seeded.hasDocument, true);
  assert.equal(seeded.tableStyleName, 'Standard');
  assert.deepEqual(seeded.defaults, {
    ...INSERT_TABLE_DEFAULTS, originX: '123.456', originY: '-10.5',
  });
  assert.deepEqual(insertTableDefaults({ cursorWorld: [0.1 + 0.2, -0, 0] }), {
    ...INSERT_TABLE_DEFAULTS, originX: '0.3', originY: '0',
  });
  // A non-finite coordinate is not a point this dialog may claim.
  assert.deepEqual(insertTableOrigin({ cursorWorld: [Number.NaN, 4, 0] }), { x: '0', y: '4' });
  assert.equal(insertTableModel(status({ tableStyle: { name: '  ' } })).tableStyleName, null);

  // Number formatting: plain decimals only, no exponent, no -0, no noise.
  assert.equal(formatInsertTableNumber(12), '12');
  assert.equal(formatInsertTableNumber(2.5), '2.5');
  assert.equal(formatInsertTableNumber(-0), '0');
  assert.equal(formatInsertTableNumber(1e-12), '0');
  assert.equal(formatInsertTableNumber(0.1 + 0.2), '0.3');
  assert.equal(formatInsertTableNumber(Number.NaN), '');
  assert.equal(formatInsertTableNumber(Number.POSITIVE_INFINITY), '');
  assert.equal(formatInsertTableNumber('3'), '');
  assert.equal(formatInsertTableNumber(1e21), '');
});

test('document readiness follows the reported label and the loading flag', () => {
  assert.equal(insertTableHasDocument(status()), true);
  assert.equal(insertTableHasDocument({ documentLabel: 'fixture.dwg' }), true);
  assert.equal(insertTableHasDocument(status({ loading: true })), false);
  assert.equal(insertTableHasDocument(status({ documentLabel: null })), false);
  assert.equal(insertTableHasDocument(status({ documentLabel: '   ' })), false);
  assert.equal(insertTableHasDocument(null), false);
});

test('field validation mirrors the typed grammar and the host caps', () => {
  for (const field of ['columns', 'rows']) {
    for (const good of ['1', '5', '1000']) {
      assert.equal(insertTableFieldError(field, { ...DRAFT, [field]: good }), null, good);
    }
    const key = field === 'columns'
      ? 'insert_table_dialog.error.columns'
      : 'insert_table_dialog.error.rows';
    for (const bad of ['', '0', '1001', '-1', '1.5', '1e3', ' 5.0', 'a', '+2', '  ']) {
      assert.equal(insertTableFieldError(field, { ...DRAFT, [field]: bad }), key, bad);
    }
    assert.equal(insertTableFieldLimit(field), field === 'columns'
      ? INSERT_TABLE_MAX_COLS
      : INSERT_TABLE_MAX_ROWS);
  }
  assert.equal(insertTableFieldLimit('columnWidth'), null);

  for (const good of ['0.5', '1', '2.5', '1000']) {
    assert.equal(insertTableFieldError('columnWidth', { ...DRAFT, columnWidth: good }), null, good);
    assert.equal(insertTableFieldError('rowHeight', { ...DRAFT, rowHeight: good }), null, good);
  }
  for (const bad of ['', '0', '-1', '1e-3', '.5', '5.', 'abc']) {
    assert.equal(
      insertTableFieldError('columnWidth', { ...DRAFT, columnWidth: bad }),
      'insert_table_dialog.error.column_width', bad,
    );
    assert.equal(
      insertTableFieldError('rowHeight', { ...DRAFT, rowHeight: bad }),
      'insert_table_dialog.error.row_height', bad,
    );
  }

  for (const good of ['0', '-12.5', '+3', '123.456']) {
    assert.equal(insertTableFieldError('originX', { ...DRAFT, originX: good }), null, good);
    assert.equal(insertTableFieldError('originY', { ...DRAFT, originY: good }), null, good);
  }
  for (const bad of ['', 'NaN', 'inf', '1e3', '1,2', '.5']) {
    assert.equal(
      insertTableFieldError('originX', { ...DRAFT, originX: bad }),
      'insert_table_dialog.error.origin', bad,
    );
    assert.equal(
      insertTableFieldError('originY', { ...DRAFT, originY: bad }),
      'insert_table_dialog.error.origin', bad,
    );
  }

  assert.deepEqual(insertTableFieldErrors(DRAFT), {
    columns: null, columnWidth: null, rows: null, rowHeight: null, originX: null, originY: null,
  });
  assert.equal(insertTableFieldErrors({ ...DRAFT, columns: 'x' }).columns,
    'insert_table_dialog.error.columns');
});

test('the plan assembles the exact six-token TABLE line and names every block', () => {
  assert.deepEqual(insertTablePlan(DRAFT), {
    command: 'TABLE 1 5 2.5 1 0 0',
    errorKey: null,
    errorField: null,
    errorParams: {},
  });
  // The generated line is admitted by the typed grammar itself.
  assert.equal(ARGUMENT_COMMANDS.TABLE.parse('1 5 2.5 1 0 0'), true);
  const shaped = insertTablePlan({
    columns: '3', columnWidth: '20', rows: '4', rowHeight: '2.5', originX: '10', originY: '-4.5',
  });
  assert.equal(shaped.command, 'TABLE 4 3 20 2.5 10 -4.5');
  assert.equal(ARGUMENT_COMMANDS.TABLE.parse('4 3 20 2.5 10 -4.5'), true);

  const columns = insertTablePlan({ ...DRAFT, columns: '0' });
  assert.equal(columns.command, null);
  assert.equal(columns.errorKey, 'insert_table_dialog.error.columns');
  assert.equal(columns.errorField, 'columns');
  assert.deepEqual(columns.errorParams, { max: String(INSERT_TABLE_MAX_COLS) });

  const rows = insertTablePlan({ ...DRAFT, rows: '1001' });
  assert.equal(rows.errorKey, 'insert_table_dialog.error.rows');
  assert.deepEqual(rows.errorParams, { max: String(INSERT_TABLE_MAX_ROWS) });

  const width = insertTablePlan({ ...DRAFT, columnWidth: '0' });
  assert.equal(width.errorKey, 'insert_table_dialog.error.column_width');
  assert.equal(width.errorField, 'columnWidth');

  const origin = insertTablePlan({ ...DRAFT, originY: 'east' });
  assert.equal(origin.errorKey, 'insert_table_dialog.error.origin');
  assert.equal(origin.errorField, 'originY');

  // The host's cell cap is a whole-table refusal, not a single field's.
  const cells = insertTablePlan({ ...DRAFT, columns: '1000', rows: '1000' });
  assert.equal(cells.command, null);
  assert.equal(cells.errorKey, 'insert_table_dialog.error.cells');
  assert.equal(cells.errorField, null);
  assert.deepEqual(cells.errorParams, { cells: '1000000', max: String(INSERT_TABLE_MAX_CELLS) });
  // Exactly at the cap is allowed (the host refuses only above it).
  assert.equal(insertTablePlan({ ...DRAFT, columns: '1000', rows: '100' }).command,
    'TABLE 100 1000 2.5 1 0 0');
});

test('OK needs a valid line, a ready document and an idle shell', () => {
  assert.equal(insertTableOkAllowed(status(), false, 'TABLE 1 5 2.5 1 0 0'), true);
  assert.equal(insertTableOkAllowed(status(), true, 'TABLE 1 5 2.5 1 0 0'), false, 'busy blocks');
  assert.equal(insertTableOkAllowed(status({ loading: true }), false, 'TABLE 1 5 2.5 1 0 0'), false);
  assert.equal(insertTableOkAllowed({ documentLabel: null }, false, 'TABLE 1 5 2.5 1 0 0'), false);
  assert.equal(insertTableOkAllowed(null, false, 'TABLE 1 5 2.5 1 0 0'), false);
  assert.equal(insertTableOkAllowed(status(), false, null), false, 'an invalid draft never sends');
});

test('the preview grid is bounded and derived from the real counts', () => {
  assert.deepEqual(insertTableCellPreview(DRAFT), { columns: 5, rows: 1, clipped: false });
  assert.deepEqual(insertTableCellPreview({ ...DRAFT, columns: '20', rows: '9' }), {
    columns: INSERT_TABLE_PREVIEW_MAX_COLUMNS,
    rows: INSERT_TABLE_PREVIEW_MAX_ROWS,
    clipped: true,
  });
  assert.equal(insertTableCellPreview({ ...DRAFT, columns: '0' }), null);
  assert.equal(insertTableCellPreview({ ...DRAFT, rows: 'x' }), null);
  assert.deepEqual(
    INSERT_TABLE_CELL_STYLE_ROWS.map(row => [row.id, row.labelKey, row.valueKey]),
    [
      ['first_row', 'insert_table_dialog.field.first_row_style', 'insert_table_dialog.style.title'],
      ['second_row', 'insert_table_dialog.field.second_row_style', 'insert_table_dialog.style.header'],
      ['other_rows', 'insert_table_dialog.field.other_row_styles', 'insert_table_dialog.style.data'],
    ],
  );
});

test('the chrome surface store opens and closes insert-table idempotently', () => {
  resetChromeSurfaces();
  assert.equal(chromeSurfaceSnapshot().insertTable, false);
  openInsertTable();
  assert.equal(chromeSurfaceSnapshot().insertTable, true);
  // One chrome float at a time: opening another surface closes this dialog.
  openTableStyleDialog();
  assert.equal(chromeSurfaceSnapshot().insertTable, false);
  assert.equal(chromeSurfaceSnapshot().tableStyle, true);
  openInsertTable();
  closeInsertTable();
  assert.equal(chromeSurfaceSnapshot().insertTable, false);
  closeInsertTable();
  assert.equal(chromeSurfaceSnapshot().insertTable, false, 'a repeat close is a success');
  resetChromeSurfaces();
});

test('the dialog renders the reference layout with real values and pending placeholders', async () => {
  const dialog = await readModule('components/InsertTableDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="insert-table-dialog-heading"'));
  assert.ok(dialog.includes('useConfirmDialogFocus('));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  assert.ok(dialog.includes("import './insert-table-dialog.css'"));
  assert.equal(CJK.test(dialog), false, 'no hardcoded CJK');
  assert.equal(PRODUCT.test(dialog), false, 'no reference product name in the dialog');

  // The visible group order is the reference form's order.
  const groups = [
    'insert_table_dialog.group.table_style',
    'insert_table_dialog.group.insert_options',
    'insert_table_dialog.group.insertion_behavior',
    'insert_table_dialog.group.column_row_settings',
    'insert_table_dialog.group.set_cell_styles',
  ];
  const positions = groups.map(key => dialog.indexOf(key));
  assert.equal(positions.every(position => position >= 0), true, 'every group is rendered');
  assert.deepEqual([...positions].sort((a, b) => a - b), positions, 'groups keep the reference order');

  // Real fields: the six values the TABLE command takes, each editable.
  const fields = [
    'insert_table_dialog.field.columns',
    'insert_table_dialog.field.column_width',
    'insert_table_dialog.field.rows',
    'insert_table_dialog.field.row_height',
    'insert_table_dialog.field.insertion_x',
    'insert_table_dialog.field.insertion_y',
  ];
  for (const key of fields) assert.ok(dialog.includes(`t('${key}')`), key);
  assert.equal(dialog.split('data-real="true"').length - 1, 6, 'six real inputs');

  // The model is the only source of those values.
  assert.ok(dialog.includes('insertTableModel(shell.status)'));
  assert.ok(dialog.includes('insertTablePlan(draft)'));
  assert.ok(dialog.includes('insertTableFieldErrors(draft)'));
  assert.ok(dialog.includes('insertTableCellPreview(draft)'));
  assert.ok(dialog.includes('insertTableOkAllowed(shell.status, shellBusy, plan.command)'));
  assert.ok(dialog.includes('model.tableStyleName'));
  assert.ok(dialog.includes('t(row.labelKey)'));
  assert.ok(dialog.includes('INSERT_TABLE_CELL_STYLE_ROWS.map(row =>'));
  assert.equal(dialog.includes('defaultChecked'), false, 'no fake checked default');

  // OK goes through the one funnel with the generated line and closes on success.
  assert.ok(dialog.includes('shell.submitCommand(line)'));
  assert.equal(dialog.includes("invoke('cad_command'"), false, 'never a second command lane');
  assert.equal(dialog.includes('host/invoke.ts'), false);
  assert.ok(dialog.includes('shell.canCommand(plan.command)'));
  assert.ok(dialog.includes("t('insert_table_dialog.error.failed'"));
  assert.ok(dialog.includes('role="alert"'));
  assert.ok(dialog.includes('onClose()'));

  // Every unmodelled control is disabled, titled pending, and wired to nothing.
  const pendingBlocks = [
    ['data-testid="insert-table-dialog-table-style"', 'data-testid="insert-table-dialog-insert-options"'],
    ['data-testid="insert-table-dialog-insert-options"', 'data-testid="insert-table-dialog-preview"'],
    ['data-testid="insert-table-dialog-cell-styles"', 'insert-table-dialog__messages'],
  ];
  for (const [start, end] of pendingBlocks) {
    const block = dialog.slice(dialog.indexOf(start), dialog.indexOf(end));
    assert.ok(block.length > 0, start);
    assert.ok(block.includes('disabled'), `${start} has disabled controls`);
    assert.ok(block.includes('title={pendingTitle}'), `${start} carries the pending title`);
  }
  assert.match(dialog, /disabled\s+title=\{pendingTitle\}[\s\S]{0,120}\{t\('insert_table_dialog\.help'\)\}/);
  assert.ok(dialog.includes('t(row.valueKey)'));
  // The official groups stay free of visible "unavailable" tags and long hint
  // paragraphs; disabled controls carry only the short neutral title.
  assert.equal(dialog.includes('insert-table-dialog__tag'), false);
  assert.equal(dialog.includes('insert_table_dialog.pending.tag'), false);
  assert.equal(dialog.includes('insert_table_dialog.hint.'), false);
  assert.equal(dialog.includes('insert_table_dialog.real.hint'), false);
  assert.equal(dialog.includes('insert_table_dialog.preview.note'), false);
  // The preview switch, grid and two-column settings keep the official shape.
  assert.ok(dialog.includes('insert-table-dialog__preview-toggle'));
  assert.ok(dialog.includes('insert-table-dialog__settings-grid'));
  assert.ok(dialog.includes('insert-table-dialog__row-height'));

  const css = await readModule('components/insert-table-dialog.css');
  for (const rule of [
    '.insert-table-dialog__backdrop', '.insert-table-dialog__columns',
    '.insert-table-dialog__footer', '.insert-table-dialog__control[disabled]',
    '.insert-table-dialog__grid', '.insert-table-dialog__cell',
  ]) {
    assert.ok(css.includes(rule), rule);
  }
  assert.match(css, /width:\s*min\(695px,/);
  assert.equal(CJK.test(css), false, 'no hardcoded CJK in the stylesheet');
});

test('the surface, App, ChromeSurfaces and selector table wire bare TABLE to the dialog', async () => {
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly insertTable: boolean'));
  assert.ok(surfaces.includes('insertTable: false,'));
  assert.ok(surfaces.includes('export function openInsertTable()'));
  assert.ok(surfaces.includes('export function closeInsertTable()'));

  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes("import { InsertTableDialog } from './InsertTableDialog.tsx'"));
  assert.ok(chrome.includes('{state.insertTable ? <InsertTableDialog onClose={closeInsertTable} /> : null}'));

  const app = await readModule('App.tsx');
  assert.equal(app.split('openInsertTable').length - 1, 2, 'App imports and hosts the opener');

  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("import { isInsertTableDialogCommand } from '../cad/insert-table-dialog.ts'"));
  assert.ok(selectors.includes('readonly openInsertTable: () => void;'));
  assert.ok(selectors.includes("if (isInsertTableDialogCommand(text)) return { kind: 'insertTable' };"));
  assert.ok(selectors.includes("case 'insertTable': openInsertTable(); break;"));
});

test('the Insert Table catalog keys exist in both languages without a product name', () => {
  const keys = [
    'insert_table_dialog.title', 'insert_table_dialog.close', 'insert_table_dialog.ok',
    'insert_table_dialog.cancel', 'insert_table_dialog.help',
    'insert_table_dialog.group.table_style', 'insert_table_dialog.group.insert_options',
    'insert_table_dialog.group.insertion_behavior',
    'insert_table_dialog.group.column_row_settings',
    'insert_table_dialog.group.set_cell_styles',
    'insert_table_dialog.field.table_style', 'insert_table_dialog.field.style_new',
    'insert_table_dialog.field.data_link_new',
    'insert_table_dialog.field.columns', 'insert_table_dialog.field.column_width',
    'insert_table_dialog.field.rows', 'insert_table_dialog.field.row_height',
    'insert_table_dialog.field.unit_lines',
    'insert_table_dialog.field.first_row_style',
    'insert_table_dialog.field.second_row_style',
    'insert_table_dialog.field.other_row_styles',
    'insert_table_dialog.field.insertion_x', 'insert_table_dialog.field.insertion_y',
    'insert_table_dialog.option.empty_table', 'insert_table_dialog.option.data_link',
    'insert_table_dialog.option.data_extraction', 'insert_table_dialog.option.preview',
    'insert_table_dialog.option.insertion_point', 'insert_table_dialog.option.insertion_window',
    'insert_table_dialog.value.no_style', 'insert_table_dialog.value.no_data_links',
    'insert_table_dialog.style.title', 'insert_table_dialog.style.header',
    'insert_table_dialog.style.data',
    'insert_table_dialog.pending.tag', 'insert_table_dialog.pending.hint',
    'insert_table_dialog.real.hint',
    'insert_table_dialog.hint.table_style', 'insert_table_dialog.hint.rows',
    'insert_table_dialog.hint.insertion_point', 'insert_table_dialog.preview.note',
    'insert_table_dialog.preview.clipped', 'insert_table_dialog.no_document',
    'insert_table_dialog.loading', 'insert_table_dialog.error.columns',
    'insert_table_dialog.error.rows', 'insert_table_dialog.error.cells',
    'insert_table_dialog.error.column_width', 'insert_table_dialog.error.row_height',
    'insert_table_dialog.error.origin', 'insert_table_dialog.error.not_admitted',
    'insert_table_dialog.error.failed',
  ];
  assert.equal(keys.length, 52);
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.equal(PRODUCT.test(en[key]), false, `en product name ${key}`);
    assert.equal(PRODUCT.test(zh[key]), false, `zh-CN product name ${key}`);
    const zhPlaceholders = [...zh[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    const enPlaceholders = [...en[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    assert.deepEqual(zhPlaceholders, enPlaceholders, key);
  }
  // The English labels are the reference form's own words.
  assert.equal(en['insert_table_dialog.title'], 'Insert Table');
  assert.equal(en['insert_table_dialog.group.table_style'], 'Table style');
  assert.equal(en['insert_table_dialog.group.insert_options'], 'Insert options');
  assert.equal(en['insert_table_dialog.group.insertion_behavior'], 'Insertion behavior');
  assert.equal(en['insert_table_dialog.group.column_row_settings'], 'Column & row settings');
  assert.equal(en['insert_table_dialog.group.set_cell_styles'], 'Set cell styles');
  assert.equal(en['insert_table_dialog.option.empty_table'], 'Start from empty table');
  assert.equal(en['insert_table_dialog.option.data_link'], 'From a data link');
  assert.equal(en['insert_table_dialog.option.data_extraction'],
    'From object data in the drawing (Data Extraction)');
  assert.equal(en['insert_table_dialog.option.insertion_point'], 'Specify insertion point');
  assert.equal(en['insert_table_dialog.option.insertion_window'], 'Specify window');
  assert.equal(en['insert_table_dialog.field.columns'], 'Columns:');
  assert.equal(en['insert_table_dialog.field.column_width'], 'Column width:');
  assert.equal(en['insert_table_dialog.field.rows'], 'Data rows:');
  assert.equal(en['insert_table_dialog.field.row_height'], 'Row height:');
  assert.equal(en['insert_table_dialog.field.unit_lines'], 'Line(s)');
  assert.equal(en['insert_table_dialog.field.first_row_style'], 'First row cell style:');
  assert.equal(en['insert_table_dialog.field.second_row_style'], 'Second row cell style:');
  assert.equal(en['insert_table_dialog.field.other_row_styles'], 'All other row cell styles:');
  assert.equal(en['insert_table_dialog.style.title'], 'Title');
  assert.equal(en['insert_table_dialog.style.header'], 'Header');
  assert.equal(en['insert_table_dialog.style.data'], 'Data');
  assert.equal(en['insert_table_dialog.value.no_data_links'], 'No data links found');
  assert.equal(en['insert_table_dialog.ok'], 'OK');
  assert.equal(en['insert_table_dialog.cancel'], 'Cancel');
  assert.equal(en['insert_table_dialog.help'], 'Help');
});

test('the Insert Table copy carries no development wording or long notes', () => {
  const DEV = /not modelled|not modeled|this build|reference implementation|\bhost\b|pending|本构建|未建模|参考实现|宿主|尚未/i;
  for (const [locale, catalog] of [['en', en], ['zh-CN', zh]]) {
    for (const [key, value] of Object.entries(catalog)) {
      if (!key.startsWith('insert_table_dialog.')) continue;
      assert.equal(DEV.test(value), false, `${locale} ${key}: ${value}`);
      assert.ok(value.length <= 180, `${locale} ${key} is too long: ${value}`);
    }
  }
  assert.equal(en['insert_table_dialog.pending.note'], undefined, 'long pending note removed');
  assert.equal(zh['insert_table_dialog.pending.note'], undefined, 'long pending note removed');
  assert.equal(en['insert_table_dialog.pending.tag'], 'Unavailable');
  assert.equal(zh['insert_table_dialog.pending.tag'], '当前不可用');
  assert.equal(en['insert_table_dialog.pending.hint'], 'Unavailable');
  assert.equal(zh['insert_table_dialog.pending.hint'], '当前不可用');
});
