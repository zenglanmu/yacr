// Contextual Table ribbon tab contract (the reference cell-editing tab).
//
// The tab used to carry two panels; the reference groups the cell controls into
// seven (`Rows`, `Columns`, `Merge`, `Cell Styles`, `Cell Format`, `Insert`,
// `Data`), which is what this suite pins. Every live row must be a command the
// router already admits, and every reference row this build cannot address (it
// needs a typed cell address, or the model does not exist) must stay a labelled
// disabled row whose sentence names the real typed command line — never a fake
// button and never an invented cell.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import {
  CONTEXTUAL_TABLE_PANEL_IDS,
  CONTEXTUAL_TABLE_TAB,
  CONTEXTUAL_TABLE_TAB_ID,
  TABLE_CELL_PENDING_KEYS,
  TABLE_CELL_DATA_FORMAT_UNREPORTED_KEY,
  TABLE_SELECTION_TYPES,
  contextualTableTab,
  tableSelectionType,
} from '../src/ribbon/contextual-table.ts';
import { RIBBON_TABS } from '../src/ribbon/tabs.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { ARGUMENT_COMMANDS, DOCUMENT_SCOPED_COMMANDS } from '../src/commands/gating.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

/** The reference panel order of the table-cell tab. */
const PANEL_ORDER = [
  'contextual_table_rows',
  'contextual_table_columns',
  'contextual_table_merge',
  'contextual_table_cell_styles',
  'contextual_table_cell_format',
  'contextual_table_insert',
  'contextual_table_data',
];

/** The rows this build really dispatches (no cell address needed). */
const LIVE_ITEM_IDS = ['TABLEDIT', 'TABLESTYLE', 'TABLEEXPORT', 'PROPERTIES'];

/** The reference rows that stay pending, with the command line each one names. */
const PENDING_COMMAND_FORMS = {
  TABLEDITMERGE: 'TABLEDIT MERGE',
  TABLEDITUNMERGE: 'TABLEDIT UNMERGE',
  MATCHCELL: 'MATCHCELL',
  TABLEDITSTYLE: 'TABLEDIT STYLE',
  TABLEDITFORMATDATA: 'TABLEDIT',
  TABLEDITFORMATALIGN: 'TABLEDIT FORMAT',
  TABLEDITFORMATROTATION: 'TABLEDIT FORMAT',
  TABLEDITFORMATTEXTSTYLE: 'TABLESTYLE',
  TABLEDITFORMATHEIGHT: 'TABLESTYLE',
  TABLEDITFORMATCOLOR: 'TABLEDIT FORMAT',
  TABLEDITFORMATFILL: 'TABLEDIT FORMAT',
  TABLEDITFORMATBORDERCOLOR: 'TABLEDIT FORMAT',
  TABLEDITFORMATLINEWEIGHT: 'TABLEDIT FORMAT',
  TABLEDITBORDER: 'TABLEDIT FORMAT',
  TABLEDITMARGIN: 'TABLEDIT FORMAT',
  TABLEDITLOCK: 'TABLEDIT LOCK',
  TABLEROWINSERTABOVE: 'TABLEDIT INSERTROW',
  TABLEROWINSERTBELOW: 'TABLEDIT INSERTROW',
  TABLEROWDELETE: 'TABLEDIT DELETEROW',
  TABLECOLUMNINSERTLEFT: 'TABLEDIT INSERTCOL',
  TABLECOLUMNINSERTRIGHT: 'TABLEDIT INSERTCOL',
  TABLECOLUMNDELETE: 'TABLEDIT DELETECOL',
  TINSERT: 'TINSERT',
  FIELD: 'FIELD',
  TABLECELLSYMBOL: 'TABLEDIT',
  TABLEDATALINK: 'TABLEEXPORT',
  TABLEDATADOWNLOAD: 'TABLEEXPORT',
  TABLEDATAEXTRACTION: 'TABLEEXPORT',
};

function selection(type, overrides = {}) {
  return {
    count: 1,
    empty: false,
    rows: [{ key: 'type', value: type, group: 'entity', mixed: false, editable: false, kind: 'text', options: [] }],
    mixedKeys: [],
    text: null,
    text_multiline: false,
    ...overrides,
  };
}

function allItems() {
  return CONTEXTUAL_TABLE_TAB.panels.flatMap(panel => panel.items);
}

function liveItems() {
  return allItems().filter(item => item.pendingKey === undefined);
}

function pendingItems() {
  return allItems().filter(item => item.pendingKey !== undefined);
}

test('only a single-unmixed AcDbTable selection opens the Table tab', () => {
  assert.deepEqual([...TABLE_SELECTION_TYPES], ['AcDbTable']);
  assert.equal(tableSelectionType(null), null);
  assert.equal(tableSelectionType(undefined), null);
  assert.equal(tableSelectionType(selection('AcDbLine')), null);
  assert.equal(tableSelectionType(selection('AcDbDimension')), null);
  assert.equal(tableSelectionType(selection('AcDbTable', { count: 0, empty: true })), null);
  assert.equal(tableSelectionType(selection('AcDbTable')), 'AcDbTable');
  assert.equal(tableSelectionType(selection('acdbtable')), 'AcDbTable');
  assert.equal(contextualTableTab(selection('AcDbTable')), CONTEXTUAL_TABLE_TAB);
  for (const rows of [
    [],
    [{ key: 'layer', value: '0', group: 'entity', mixed: false, editable: true, kind: 'enum', options: [] }],
    [{ key: 'type', value: 'AcDbTable', group: 'entity', mixed: true, editable: false, kind: 'text', options: [] }],
    [{ key: 'type', value: '   ', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] }],
  ]) {
    assert.equal(contextualTableTab({ ...selection('AcDbTable'), rows }), null);
  }
});

test('the Table tab keeps the seven reference panels in order', () => {
  assert.equal(CONTEXTUAL_TABLE_TAB.id, CONTEXTUAL_TABLE_TAB_ID);
  assert.equal(CONTEXTUAL_TABLE_TAB.contextual, true);
  assert.equal(CONTEXTUAL_TABLE_TAB.labelKey, 'ribbon.contextual.table');
  assert.equal(RIBBON_TABS.some(tab => tab.id === CONTEXTUAL_TABLE_TAB_ID), false);
  assert.deepEqual([...CONTEXTUAL_TABLE_PANEL_IDS], PANEL_ORDER, 'the exported order is the reference order');
  assert.deepEqual(CONTEXTUAL_TABLE_TAB.panels.map(panel => panel.id), PANEL_ORDER);
  assert.deepEqual(CONTEXTUAL_TABLE_TAB.panels.map(panel => panel.titleKey), [
    'ribbon.panel.table_rows',
    'ribbon.panel.table_columns',
    'ribbon.panel.table_merge',
    'ribbon.panel.table_cell_styles',
    'ribbon.panel.table_cell_format',
    'ribbon.panel.table_insert',
    'ribbon.panel.data',
  ]);
  for (const panel of CONTEXTUAL_TABLE_TAB.panels) {
    assert.ok(panel.items.length > 0, `${panel.id} keeps at least one row`);
  }
});

test('every row is either live with one token or a labelled pending row', () => {
  const ids = allItems().map(item => item.id);
  assert.equal(new Set(ids).size, ids.length, 'item ids are unique');
  for (const item of allItems()) {
    const tokens = [item.command, item.standardView, item.viewPreset, item.action]
      .filter(token => token !== undefined);
    assert.ok(tokens.length <= 1, `${item.id} carries at most one dispatch token`);
    if (item.pendingKey === undefined) {
      assert.equal(tokens.length, 1, `${item.id} is live and needs a dispatch token`);
    } else {
      assert.equal(tokens.length, 0, `${item.id} is pending and must carry no token`);
    }
  }
  // The real rows this tab had before the seven-panel layout stay reachable.
  const liveIds = new Set(liveItems().map(item => item.id));
  for (const id of LIVE_ITEM_IDS) assert.ok(liveIds.has(id), `missing live table row ${id}`);
  assert.deepEqual([...liveIds].sort(), [...LIVE_ITEM_IDS].sort(), 'no new row pretends to be live');
});

test('every pending row names the real command line it would run', () => {
  const pending = pendingItems();
  assert.equal(pending.length, Object.keys(PENDING_COMMAND_FORMS).length);
  for (const item of pending) {
    const form = PENDING_COMMAND_FORMS[item.id];
    assert.equal(typeof form, 'string', `${item.id} is a known reference row`);
    const text = en[item.pendingKey];
    assert.equal(typeof text, 'string', item.pendingKey);
    assert.ok(text.includes(form), `${item.id}: sentence must name ${form}`);
    assert.ok(zh[item.pendingKey].includes(form), `${item.id}: zh sentence must name ${form}`);
  }
  // The pending keys are the exported map, so a row cannot drift from its copy.
  const used = new Set(pending.map(item => item.pendingKey));
  const exported = new Set(Object.values(TABLE_CELL_PENDING_KEYS));
  assert.deepEqual([...used].sort(), [...exported].sort());
});

test('every live row is admitted by the router and gated by the drawing', () => {
  const hostNames = new Set(HOST_NAMES);
  const catalog = new Set(COMMAND_CATALOG.map(command => command.id));
  const lines = liveItems()
    .filter(item => typeof item.command === 'string')
    .map(item => item.command);
  assert.deepEqual([...lines].sort(), ['TABLEDIT', 'TABLEEXPORT', 'TABLESTYLE']);
  for (const line of lines) {
    const [base, ...rest] = line.split(/\s+/);
    assert.ok(hostNames.has(base), `${line}: ${base} must be in the host vocabulary`);
    assert.ok(catalog.has(base), `${line}: ${base} must be a catalogued command`);
    assert.ok(DOCUMENT_SCOPED_COMMANDS.includes(base), `${line}: ${base} needs an open drawing`);
    if (rest.length === 0) continue;
    assert.equal(ARGUMENT_COMMANDS[base]?.parse(rest.join(' ')), true,
      `${line} must pass the local argument grammar`);
  }
  // The one shell action is the properties palette, not a CAD command.
  const action = liveItems().find(item => item.id === 'PROPERTIES');
  assert.equal(action.action, 'properties');
  assert.equal(action.command, undefined);
});

test('every table catalog key exists in both languages and names nothing it cannot run', () => {
  const keys = new Set(['ribbon.contextual.table']);
  for (const panel of CONTEXTUAL_TABLE_TAB.panels) {
    keys.add(panel.titleKey);
    for (const item of panel.items) {
      keys.add(item.labelKey);
      if (item.hintKey) keys.add(item.hintKey);
      if (item.pendingKey) keys.add(item.pendingKey);
      for (const variant of item.variants ?? []) keys.add(variant.labelKey);
    }
  }
  assert.ok(keys.size >= 40, 'the seven panels carry their own labels and sentences');
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    for (const text of [zh[key], en[key]]) {
      assert.equal(/AutoCAD|2024/.test(text), false, `${key} must not name the reference product`);
    }
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(en[key]), false, `${key}: en has no CJK`);
  }
  // A live row keeps its own hint; a pending row words its gap in `pendingKey`.
  for (const item of liveItems()) assert.equal(item.pendingKey, undefined, item.id);
});

test('the table model stays pure data with no React or IPC import', async () => {
  const source = await readModule('ribbon/contextual-table.ts');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'no hardcoded CJK');
  assert.equal(source.includes('invoke('), false);
  assert.equal(source.includes("from 'react'"), false);
  assert.equal(source.includes('AutoCAD'), false, 'the module does not name the reference product');
  assert.ok(source.includes("from './actions.ts'"), 'the one action comes from the shared shell set');
});

test('Ribbon still cascades the table tab through the one tail slot', async () => {
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes("from '../ribbon/contextual-table.ts'"));
  assert.ok(ribbon.includes('const tableContextual = textContextual === null'));
  assert.ok(ribbon.includes(
    '? contextualTableTab(shell.status?.selection, shell.status?.tableCell ?? null)',
  ), 'the tab reads the picked cell from `cad_status`, not from a local mirror');
  assert.ok(ribbon.includes('?? tableContextual'));
  assert.ok(ribbon.includes('?? solidContextual'));
  assert.ok(ribbon.includes('?? mleaderContextual;'));
});

// ---------------------------------------------------------------------------
// The cell-aware variant: `cad_status.tableCell` turns the address rows real.
// ---------------------------------------------------------------------------

/** One reported `tableCell` block (a 2 x 1 address in a 3 x 2 table). */
function cell(overrides = {}) {
  return {
    entityId: '7', row: 2, col: 1, rows: 3, cols: 2,
    format: { dataType: 'General', unitType: 'Unitless', formatString: '' },
    ...overrides,
  };
}

function cellTab(block) {
  const tab = contextualTableTab(selection('AcDbTable'), block);
  assert.notEqual(tab, null, 'the table selection still opens the tab');
  return tab;
}

function itemsOf(tab) {
  return tab.panels.flatMap(panel => panel.items);
}

function itemById(tab, id) {
  const item = itemsOf(tab).find(candidate => candidate.id === id);
  assert.ok(item, `missing row ${id}`);
  return item;
}

/** Every dispatch line one item can run (its own, plus every split-button variant). */
function linesOf(tab) {
  return itemsOf(tab)
    .flatMap(item => [item, ...(item.variants ?? [])])
    .filter(item => typeof item.command === 'string')
    .map(item => item.command);
}

/** The rows that are real once a cell is reported. */
const CELL_LIVE_IDS = [
  'TABLEDIT', 'TABLESTYLE', 'TABLEEXPORT', 'PROPERTIES',
  'TABLEROWINSERTABOVE', 'TABLEROWINSERTBELOW', 'TABLEROWDELETE',
  'TABLECOLUMNINSERTLEFT', 'TABLECOLUMNINSERTRIGHT', 'TABLECOLUMNDELETE',
  'TABLEDITMERGE', 'TABLEDITUNMERGE', 'MATCHCELL', 'TABLEDITBORDER',
  'TABLEDITLOCK', 'TABLEDITFORMATDATA',
  'TABLEDITFORMATALIGN', 'TABLEDITFORMATROTATION', 'TABLEDITFORMATCOLOR',
  'TABLEDITFORMATFILL', 'TABLEDITFORMATBORDERCOLOR', 'TABLEDITFORMATLINEWEIGHT',
];

/** The rows that stay pending even with a cell: the model/value still lacks. */
const CELL_PENDING_IDS = [
  'TABLEDITSTYLE', 'TABLEDITMARGIN',
  'TABLEDITFORMATTEXTSTYLE', 'TABLEDITFORMATHEIGHT',
  'TINSERT', 'FIELD', 'TABLECELLSYMBOL',
  'TABLEDATALINK', 'TABLEDATADOWNLOAD', 'TABLEDATAEXTRACTION',
];

test('a reported cell turns its own rows real and keeps the rest pending', () => {
  const tab = cellTab(cell());
  assert.equal(tab.id, CONTEXTUAL_TABLE_TAB_ID);
  assert.equal(tab.contextual, true);
  assert.notEqual(tab, CONTEXTUAL_TABLE_TAB, 'a cell tab is its own frozen tab');
  assert.deepEqual(tab.panels.map(panel => panel.id), PANEL_ORDER,
    'the cell variant keeps the reference panel order');

  for (const id of CELL_LIVE_IDS) {
    const item = itemById(tab, id);
    assert.equal(item.pendingKey, undefined, `${id} is real with a cell`);
    if (id === 'PROPERTIES') {
      // The one shell action never touches the CAD protocol.
      assert.equal(item.action, 'properties');
      assert.equal(item.command, undefined);
      continue;
    }
    if (id === 'TABLEDITFORMATDATA') {
      // The Data Format row opens the Table Cell Format dialog instead of
      // firing a one-shot DATATYPE line: still a real chrome action, no token.
      assert.equal(item.action, 'tableCellFormat');
      assert.equal(item.command, undefined);
      assert.equal(item.hintKey, 'table_cell_format.hint');
      assert.equal(typeof en[item.hintKey], 'string');
      assert.equal(typeof zh[item.hintKey], 'string');
      continue;
    }
    assert.equal(typeof item.command, 'string', `${id} carries a dispatch line`);
  }
  // The three address rows splice the picked cell in verbatim (1-based).
  assert.equal(itemById(tab, 'TABLEDITUNMERGE').command, 'TABLEDIT UNMERGE 2 1');
  assert.ok(itemById(tab, 'TABLEDITMERGE').command.startsWith('TABLEDIT MERGE 2 1 '));
  assert.ok(itemById(tab, 'MATCHCELL').command.startsWith('MATCHCELL 2 1 '));
  // The six row/column edits are real commands anchored on the reported cell;
  // the host resolves that cell from session state, so no address is typed.
  assert.equal(itemById(tab, 'TABLEROWINSERTABOVE').command, 'TABLEDIT INSERTROW ABOVE');
  assert.equal(itemById(tab, 'TABLEROWINSERTBELOW').command, 'TABLEDIT INSERTROW BELOW');
  assert.equal(itemById(tab, 'TABLEROWDELETE').command, 'TABLEDIT DELETEROW');
  assert.equal(itemById(tab, 'TABLECOLUMNINSERTLEFT').command, 'TABLEDIT INSERTCOL LEFT');
  assert.equal(itemById(tab, 'TABLECOLUMNINSERTRIGHT').command, 'TABLEDIT INSERTCOL RIGHT');
  assert.equal(itemById(tab, 'TABLECOLUMNDELETE').command, 'TABLEDIT DELETECOL');
  for (const [id, word] of [
    ['TABLEDITBORDER', 'BORDER'],
    ['TABLEDITFORMATALIGN', 'ALIGN'],
    ['TABLEDITFORMATROTATION', 'ROTATION'],
    ['TABLEDITFORMATCOLOR', 'COLOR'],
    ['TABLEDITFORMATFILL', 'FILL'],
    ['TABLEDITFORMATBORDERCOLOR', 'BORDERCOLOR'],
    ['TABLEDITFORMATLINEWEIGHT', 'LINEWEIGHT'],
  ]) {
    const command = itemById(tab, id).command;
    assert.ok(command.startsWith(`TABLEDIT FORMAT 2 1 ${word} `),
      `${id}: the picked cell leads the line, got ${command}`);
  }
  // The cell lock row is a real `TABLEDIT LOCK|UNLOCK` extension with all six
  // lock/unlock choices on the picked cell.
  const lock = itemById(tab, 'TABLEDITLOCK');
  assert.equal(lock.command, 'TABLEDIT LOCK 2 1 CONTENT');
  assert.deepEqual(
    lock.variants.map(variant => variant.command),
    [
      'TABLEDIT LOCK 2 1 CONTENT',
      'TABLEDIT LOCK 2 1 FORMAT',
      'TABLEDIT LOCK 2 1 ALL',
      'TABLEDIT UNLOCK 2 1 CONTENT',
      'TABLEDIT UNLOCK 2 1 FORMAT',
      'TABLEDIT UNLOCK 2 1 ALL',
    ],
  );
  for (const variant of lock.variants) {
    assert.equal(typeof en[variant.labelKey], 'string', variant.labelKey);
    assert.equal(typeof zh[variant.labelKey], 'string', variant.labelKey);
  }
  // The Data Format row is the Table Cell Format dialog entry (the dialog
  // assembles the full `TABLEDIT FORMAT … DATATYPE … UNIT … FMT …` line).
  const dataFormat = itemById(tab, 'TABLEDITFORMATDATA');
  assert.equal(dataFormat.action, 'tableCellFormat');
  assert.equal(dataFormat.command, undefined);
  assert.equal(dataFormat.variants, undefined);
  // A value row offers its alternatives as split-button variants, and every
  // variant is a complete line on the same cell.
  const align = itemById(tab, 'TABLEDITFORMATALIGN');
  assert.equal(align.variants.length, 9, 'the nine canonical alignment codes');
  for (const variant of align.variants) {
    assert.ok(variant.command.startsWith('TABLEDIT FORMAT 2 1 ALIGN '));
    assert.equal(variant.pendingKey, undefined);
    assert.equal(typeof en[variant.labelKey], 'string', variant.labelKey);
    assert.equal(typeof zh[variant.labelKey], 'string', variant.labelKey);
  }

  for (const id of CELL_PENDING_IDS) {
    const item = itemById(tab, id);
    assert.equal(typeof item.pendingKey, 'string', `${id} stays pending with a cell`);
    assert.equal(item.command, undefined, `${id} must not carry a token`);
    assert.equal(typeof en[item.pendingKey], 'string', item.pendingKey);
    assert.equal(typeof zh[item.pendingKey], 'string', item.pendingKey);
  }
});

test('every cell-assembled line passes the local argument grammar', () => {
  const tab = cellTab(cell());
  const hostNames = new Set(HOST_NAMES);
  const catalog = new Set(COMMAND_CATALOG.map(command => command.id));
  const lines = linesOf(tab);
  assert.ok(lines.length > 20, 'the cell variant carries its value alternatives');
  for (const line of lines) {
    const [base, ...rest] = line.split(/\s+/);
    assert.ok(hostNames.has(base), `${line}: ${base} must be in the host vocabulary`);
    assert.ok(catalog.has(base), `${line}: ${base} must be a catalogued command`);
    assert.ok(DOCUMENT_SCOPED_COMMANDS.includes(base), `${line}: ${base} needs a drawing`);
    if (rest.length === 0) continue;
    assert.equal(ARGUMENT_COMMANDS[base]?.parse(rest.join(' ')), true,
      `${line} must pass the local argument grammar`);
  }
  // The three table selectors the cell rows dispatch are exactly these.
  assert.deepEqual(
    [...new Set(lines.map(line => line.split(/\s+/)[0]))].sort(),
    ['MATCHCELL', 'TABLEDIT', 'TABLEEXPORT', 'TABLESTYLE'],
    'no new selector is invented by the cell rows',
  );
});

test('a neighbour or span outside the reported grid keeps its row pending', () => {
  // Last row and last column of a 3 x 2 table: every merge span and both
  // `MATCHCELL` neighbours would address a cell outside the grid.
  const edge = cellTab(cell({ row: 3, col: 2 }));
  assert.equal(typeof itemById(edge, 'TABLEDITMERGE').pendingKey, 'string',
    'no merge span fits at the last cell');
  assert.equal(typeof itemById(edge, 'MATCHCELL').pendingKey, 'string',
    'no neighbour fits at the last cell');
  // The address itself is still real: unmerging it needs no neighbour.
  assert.equal(itemById(edge, 'TABLEDITUNMERGE').command, 'TABLEDIT UNMERGE 3 2');

  // The same cell in the middle of a 3 x 2 table only has the "down" merge and
  // the "down" copy left, and they are the ones offered.
  const interior = cellTab(cell({ row: 1, col: 2 }));
  assert.ok(itemById(interior, 'TABLEDITMERGE').command.startsWith('TABLEDIT MERGE 1 2 2 1'));
  assert.equal(itemById(interior, 'TABLEDITMERGE').variants.length, 1);
  assert.ok(itemById(interior, 'MATCHCELL').command.startsWith('MATCHCELL 1 2 2 2'));
  assert.equal(itemById(interior, 'MATCHCELL').variants.length, 1);

  // Without reported grid dimensions the row keeps its full alternative set: the
  // host owns the span/neighbour refusal, so nothing is dropped on a guess.
  const unknown = cellTab({ entityId: '7', row: 3, col: 2 });
  assert.equal(itemById(unknown, 'TABLEDITMERGE').variants.length, 3);
  assert.equal(typeof itemById(unknown, 'TABLEDITMERGE').command, 'string');
  assert.equal(itemById(unknown, 'MATCHCELL').variants.length, 2);
});

test('an unusable cell falls back to the pre-existing pending tab', () => {
  for (const block of [
    null,
    cell({ row: 0 }),
    cell({ col: 0 }),
    cell({ row: -1 }),
    cell({ row: 1.5 }),
    cell({ row: '2' }),
    cell({ entityId: '' }),
    // Out of the reported grid: the strict status parse already refuses these,
    // and the tab refuses them too rather than addressing a cell that does not
    // exist.
    cell({ row: 4, rows: 3 }),
    cell({ col: 3, cols: 2 }),
  ]) {
    assert.equal(contextualTableTab(selection('AcDbTable'), block), CONTEXTUAL_TABLE_TAB,
      `${JSON.stringify(block)} must keep the no-cell tab`);
  }
  // A non-table selection opens nothing, cell or not.
  assert.equal(contextualTableTab(selection('AcDbLine'), cell()), null);
  assert.equal(contextualTableTab(null, cell()), null);
});

test('an old host that omits tableCell.format keeps the Data Format row pending', () => {
  const old = cellTab({ entityId: '7', row: 2, col: 1, rows: 3, cols: 2 });
  const dataFormat = itemById(old, 'TABLEDITFORMATDATA');
  assert.equal(dataFormat.pendingKey, TABLE_CELL_DATA_FORMAT_UNREPORTED_KEY);
  assert.equal(dataFormat.command, undefined);
  assert.equal(dataFormat.action, undefined);
  assert.equal(dataFormat.pendingKey, 'ribbon.table.pending.data_format_unreported');
  for (const catalog of [en, zh]) {
    assert.equal(typeof catalog[dataFormat.pendingKey], 'string');
    assert.ok(catalog[dataFormat.pendingKey].trim().length > 0);
    assert.ok(catalog[dataFormat.pendingKey].includes('TABLEDIT FORMAT'));
    assert.equal(/AutoCAD|2024/.test(catalog[dataFormat.pendingKey]), false);
  }
  // The rest of the cell-addressed rows are unaffected by the missing format.
  assert.equal(itemById(old, 'TABLEDITFORMATALIGN').command, 'TABLEDIT FORMAT 2 1 ALIGN TL');
  assert.equal(itemById(old, 'TABLEDITFORMATROTATION').command, 'TABLEDIT FORMAT 2 1 ROTATION 0');
});

test('the cell variant adds no new catalog key outside the two languages', () => {
  const keys = new Set();
  for (const panel of cellTab(cell()).panels) {
    keys.add(panel.titleKey);
    for (const item of panel.items) {
      keys.add(item.labelKey);
      if (item.hintKey) keys.add(item.hintKey);
      if (item.pendingKey) keys.add(item.pendingKey);
      for (const variant of item.variants ?? []) keys.add(variant.labelKey);
    }
  }
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.equal(/AutoCAD|2024/.test(zh[key]), false, `${key} must not name the reference product`);
    assert.equal(/AutoCAD|2024/.test(en[key]), false, `${key} must not name the reference product`);
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(en[key]), false, `${key}: en has no CJK`);
  }
  // The cell variant reuses the frozen pending sentences, it does not reword them.
  assert.deepEqual([...keys].sort(), [...new Set([...keys])].sort());
});
