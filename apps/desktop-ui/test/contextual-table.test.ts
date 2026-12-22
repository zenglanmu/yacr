// Contextual Table ribbon tab contract (the table-cell editing tab).
//
// The tab groups the cell controls into seven documented panels (`Rows`,
// `Columns`, `Merge`, `Cell Styles`, `Cell Format`, `Insert`, `Data`), each with
// its documented rows in documented order. Every live row must be a command the
// router already admits; every documented row this build cannot address (it
// needs a typed cell address, or the model does not exist) stays a labelled,
// disabled placeholder carrying the shared short status. Real controls with no
// documented row sit in an `Additional` subgroup at the end of their panel.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import {
  CONTEXTUAL_TABLE_PANEL_IDS,
  CONTEXTUAL_TABLE_TAB,
  CONTEXTUAL_TABLE_TAB_ID,
  TABLE_CELL_DATA_FORMAT_UNREPORTED_KEY,
  TABLE_SELECTION_TYPES,
  contextualTableTab,
  tableSelectionType,
} from '../src/ribbon/contextual-table.ts';
import { panelItems } from '../src/ribbon/ribbon-model.ts';
import { RIBBON_TABS } from '../src/ribbon/tabs.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { ARGUMENT_COMMANDS, DOCUMENT_SCOPED_COMMANDS } from '../src/commands/gating.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const UNAVAILABLE = 'ribbon.pending.unavailable';

/** The documented panel order of the table-cell tab. */
const PANEL_ORDER = [
  'contextual_table_rows',
  'contextual_table_columns',
  'contextual_table_merge',
  'contextual_table_cell_styles',
  'contextual_table_cell_format',
  'contextual_table_insert',
  'contextual_table_data',
];

/** The documented English labels of each panel's own rows, in order. */
const PANEL_ROWS = {
  contextual_table_rows: ['Insert Above', 'Insert Below', 'Delete Row(s)'],
  contextual_table_columns: ['Insert Left', 'Insert Right', 'Delete Column(s)'],
  contextual_table_merge: ['Merge Cells', 'Unmerge Cells'],
  contextual_table_cell_styles: [
    'Match Cell', 'Alignment', 'Table Cell Styles', 'Table Cell Background Color', 'Cell Borders',
  ],
  contextual_table_cell_format: [
    'Cell Locking', 'Data Format', 'Preview', 'Format', 'Precision', 'List Separator',
    'Symbol', 'Append Symbol', 'Negative Numbers', 'X, Y, and Z', 'Additional Format', 'Examples',
  ],
  contextual_table_insert: ['Block', 'Field', 'Formula', 'Manage Cell Contents'],
  contextual_table_data: ['Link Cell', 'Download from Source'],
};

/** The real controls with no documented row: panel -> additional subgroup items. */
const EXTENSIONS = {
  contextual_table_cell_styles: ['TABLESTYLE', 'TABLEDITSTYLE', 'TABLEDITMARGIN'],
  contextual_table_cell_format: [
    'TABLEDIT', 'TABLEDITFORMATROTATION', 'TABLEDITFORMATTEXTSTYLE', 'TABLEDITFORMATHEIGHT',
    'TABLEDITFORMATCOLOR', 'TABLEDITFORMATBORDERCOLOR', 'TABLEDITFORMATLINEWEIGHT', 'PROPERTIES',
  ],
  contextual_table_data: ['TABLEEXPORT', 'TABLEDATAEXTRACTION'],
};

/** The rows this build really dispatches without a cell address. */
const LIVE_ITEM_IDS = ['TABLEDIT', 'TABLESTYLE', 'TABLEEXPORT', 'PROPERTIES'];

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

function allItems(tab = CONTEXTUAL_TABLE_TAB) {
  return tab.panels.flatMap(panel => panelItems(panel));
}

function liveItems(tab = CONTEXTUAL_TABLE_TAB) {
  return allItems(tab).filter(item => item.pendingKey === undefined);
}

function pendingItems(tab = CONTEXTUAL_TABLE_TAB) {
  return allItems(tab).filter(item => item.pendingKey !== undefined);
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

test('the Table tab keeps the seven documented panels in order with their documented rows', () => {
  assert.equal(CONTEXTUAL_TABLE_TAB.id, CONTEXTUAL_TABLE_TAB_ID);
  assert.equal(CONTEXTUAL_TABLE_TAB.contextual, true);
  assert.equal(CONTEXTUAL_TABLE_TAB.labelKey, 'ribbon.contextual.table');
  assert.equal(RIBBON_TABS.some(tab => tab.id === CONTEXTUAL_TABLE_TAB_ID), false);
  assert.deepEqual([...CONTEXTUAL_TABLE_PANEL_IDS], PANEL_ORDER);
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
    assert.deepEqual(panel.items.map(item => en[item.labelKey]), PANEL_ROWS[panel.id], panel.id);
  }
});

test('real commands with no documented row sit in each panel Additional subgroup', () => {
  for (const [panelId, ids] of Object.entries(EXTENSIONS)) {
    const panel = CONTEXTUAL_TABLE_TAB.panels.find(candidate => candidate.id === panelId);
    assert.equal(panel.subgroups?.length, 1, `${panelId} has one additional subgroup`);
    assert.equal(en[panel.subgroups[0].titleKey], 'Additional');
    assert.equal(zh[panel.subgroups[0].titleKey], '附加');
    assert.deepEqual(panel.subgroups[0].items.map(item => item.id), ids, panelId);
    const official = panel.items.map(item => item.id);
    for (const id of ids) assert.equal(official.includes(id), false, `${id} is not a documented row`);
  }
  for (const panel of CONTEXTUAL_TABLE_TAB.panels) {
    if (EXTENSIONS[panel.id]) continue;
    assert.equal(panel.subgroups, undefined, `${panel.id} has no additional subgroup`);
  }
  // The documented rows landed in the documented panels.
  const byId = new Map();
  for (const panel of CONTEXTUAL_TABLE_TAB.panels) {
    for (const item of panelItems(panel)) byId.set(item.id, panel.id);
  }
  for (const [id, panelId] of [
    ['TABLEDITFORMATALIGN', 'contextual_table_cell_styles'],
    ['TABLEDITFORMATFILL', 'contextual_table_cell_styles'],
    ['MATCHCELL', 'contextual_table_cell_styles'],
    ['TABLEDITBORDER', 'contextual_table_cell_styles'],
    ['TABLEDITLOCK', 'contextual_table_cell_format'],
    ['TABLEDITFORMATDATA', 'contextual_table_cell_format'],
    ['TABLECELLSYMBOL', 'contextual_table_cell_format'],
    ['TABLECELLFORMULA', 'contextual_table_insert'],
    ['TABLECELLMANAGECONTENTS', 'contextual_table_insert'],
    ['TABLEDATALINK', 'contextual_table_data'],
    ['TABLEDATADOWNLOAD', 'contextual_table_data'],
    ['TABLEEXPORT', 'contextual_table_data'],
    ['TABLEDATAEXTRACTION', 'contextual_table_data'],
  ]) {
    assert.equal(byId.get(id), panelId, `${id} lives in ${panelId}`);
  }
  // Symbol is no longer an Insert row.
  const insert = CONTEXTUAL_TABLE_TAB.panels.find(panel => panel.id === 'contextual_table_insert');
  assert.equal(panelItems(insert).some(item => item.id === 'TABLECELLSYMBOL'), false);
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
      // Data Extraction keeps its own short status (also pinned by the
      // data-extraction contract); every other placeholder uses the shared one.
      assert.ok(
        [UNAVAILABLE, 'ribbon.table.pending.data_extraction'].includes(item.pendingKey),
        `${item.id} carries a short neutral status`,
      );
    }
  }
  const liveIds = new Set(liveItems().map(item => item.id));
  for (const id of LIVE_ITEM_IDS) assert.ok(liveIds.has(id), `missing live table row ${id}`);
  assert.deepEqual([...liveIds].sort(), [...LIVE_ITEM_IDS].sort(), 'no new row pretends to be live');
  // Every documented row in the no-cell variant is a disabled placeholder.
  for (const panel of CONTEXTUAL_TABLE_TAB.panels) {
    for (const item of panel.items) {
      assert.equal(item.pendingKey, UNAVAILABLE, `${panel.id}: ${item.id} is pending without a cell`);
    }
  }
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
  const action = liveItems().find(item => item.id === 'PROPERTIES');
  assert.equal(action.action, 'properties');
  assert.equal(action.command, undefined);
});

test('every table catalog key exists in both languages and carries no development wording', () => {
  const keys = new Set(['ribbon.contextual.table']);
  for (const panel of CONTEXTUAL_TABLE_TAB.panels) {
    keys.add(panel.titleKey);
    for (const group of panel.subgroups ?? []) keys.add(group.titleKey);
    for (const item of panelItems(panel)) {
      keys.add(item.labelKey);
      if (item.hintKey) keys.add(item.hintKey);
      if (item.pendingKey) keys.add(item.pendingKey);
      for (const variant of item.variants ?? []) keys.add(variant.labelKey);
    }
  }
  assert.ok(keys.size >= 40, 'the seven panels carry their own labels and statuses');
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    for (const text of [zh[key], en[key]]) {
      assert.equal(/AutoCAD|2024/.test(text), false, `${key} must not name the reference product`);
      assert.equal(/type `TABLEDIT|this build|older-host|not model|not modelled|本构建|未建模|旧宿主/i.test(text), false,
        `${key} carries no development wording: ${text}`);
    }
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(en[key]), false, `${key}: en has no CJK`);
  }
  // The old long pending keys are gone; the shared short status exists.
  assert.equal(en['ribbon.table.pending.rows'], undefined);
  assert.equal(en['ribbon.table.pending.cell_style'], undefined);
  assert.equal(en['ribbon.table.pending.data_format'], undefined);
  assert.equal(en[UNAVAILABLE], 'Unavailable');
  assert.equal(zh[UNAVAILABLE], '当前不可用');
  // The two remaining specific statuses are short and product-neutral.
  for (const key of ['ribbon.table.pending.data_extraction', 'ribbon.table.pending.data_format_unreported']) {
    assert.ok(en[key].length < 60, `${key} stays short`);
    assert.ok(zh[key].length < 30, `${key} stays short`);
  }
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
  return tab.panels.flatMap(panel => panelItems(panel));
}

function itemById(tab, id) {
  const item = itemsOf(tab).find(candidate => candidate.id === id);
  assert.ok(item, `missing row ${id}`);
  return item;
}

function panelOf(tab, id) {
  const panel = tab.panels.find(candidate => candidate.items.some(item => item.id === id));
  return panel?.id;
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
  'TABLEDITFORMATALIGN', 'TABLEDITFORMATROTATION', 'TABLEDITFORMATFILL',
  'TABLEDITFORMATCOLOR', 'TABLEDITFORMATBORDERCOLOR', 'TABLEDITFORMATLINEWEIGHT',
];

/** The documented placeholders that stay pending even with a cell. */
const CELL_PENDING_IDS = [
  'TABLEDITSTYLE', 'TABLEDITMARGIN',
  'TABLEDITFORMATTEXTSTYLE', 'TABLEDITFORMATHEIGHT',
  'TABLECELLSTYLES', 'TABLECELLPREVIEW', 'TABLECELLFORMAT', 'TABLECELLPRECISION',
  'TABLECELLLISTSEPARATOR', 'TABLECELLSYMBOL', 'TABLECELLAPPENDSYMBOL',
  'TABLECELLNEGATIVENUMBERS', 'TABLECELLXYZ', 'TABLECELLADDITIONALFORMAT', 'TABLECELLEXAMPLES',
  'TINSERT', 'FIELD', 'TABLECELLFORMULA', 'TABLECELLMANAGECONTENTS',
  'TABLEDATALINK', 'TABLEDATADOWNLOAD', 'TABLEDATAEXTRACTION',
];

test('a reported cell turns its own rows real and keeps the rest pending', () => {
  const tab = cellTab(cell());
  assert.equal(tab.id, CONTEXTUAL_TABLE_TAB_ID);
  assert.equal(tab.contextual, true);
  assert.notEqual(tab, CONTEXTUAL_TABLE_TAB, 'a cell tab is its own frozen tab');
  assert.deepEqual(tab.panels.map(panel => panel.id), PANEL_ORDER,
    'the cell variant keeps the documented panel order');
  // The documented row labels and order survive in the cell variant.
  for (const panel of tab.panels) {
    assert.deepEqual(panel.items.map(item => en[item.labelKey]), PANEL_ROWS[panel.id], panel.id);
  }

  for (const id of CELL_LIVE_IDS) {
    const item = itemById(tab, id);
    assert.equal(item.pendingKey, undefined, `${id} is real with a cell`);
    if (id === 'PROPERTIES') {
      assert.equal(item.action, 'properties');
      assert.equal(item.command, undefined);
      continue;
    }
    if (id === 'TABLEDITFORMATDATA') {
      assert.equal(item.action, 'tableCellFormat');
      assert.equal(item.command, undefined);
      assert.equal(item.hintKey, 'ribbon.table.data_format.hint');
      assert.equal(typeof en[item.hintKey], 'string');
      assert.equal(typeof zh[item.hintKey], 'string');
      continue;
    }
    assert.equal(typeof item.command, 'string', `${id} carries a dispatch line`);
  }
  // The moved rows live in the documented panels.
  assert.equal(panelOf(tab, 'TABLEDITFORMATALIGN'), 'contextual_table_cell_styles');
  assert.equal(panelOf(tab, 'TABLEDITFORMATFILL'), 'contextual_table_cell_styles');
  assert.equal(panelOf(tab, 'TABLEDITLOCK'), 'contextual_table_cell_format');
  assert.equal(panelOf(tab, 'TABLEDITFORMATDATA'), 'contextual_table_cell_format');
  assert.equal(
    tab.panels.find(panel => (panel.subgroups ?? [])
      .some(group => group.items.some(item => item.id === 'TABLEEXPORT')))?.id,
    'contextual_table_data',
    'the export sits in the Data panel additional subgroup',
  );
  // The address rows splice the picked cell in verbatim (1-based).
  assert.equal(itemById(tab, 'TABLEDITUNMERGE').command, 'TABLEDIT UNMERGE 2 1');
  assert.ok(itemById(tab, 'TABLEDITMERGE').command.startsWith('TABLEDIT MERGE 2 1 '));
  assert.ok(itemById(tab, 'MATCHCELL').command.startsWith('MATCHCELL 2 1 '));
  // The six row/column edits are real commands anchored on the reported cell.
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
    ['TABLEDITFORMATFILL', 'FILL'],
    ['TABLEDITFORMATCOLOR', 'COLOR'],
    ['TABLEDITFORMATBORDERCOLOR', 'BORDERCOLOR'],
    ['TABLEDITFORMATLINEWEIGHT', 'LINEWEIGHT'],
  ]) {
    const command = itemById(tab, id).command;
    assert.ok(command.startsWith(`TABLEDIT FORMAT 2 1 ${word} `),
      `${id}: the picked cell leads the line, got ${command}`);
  }
  // The cell lock row is a real `TABLEDIT LOCK|UNLOCK` split button.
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
  const dataFormat = itemById(tab, 'TABLEDITFORMATDATA');
  assert.equal(dataFormat.action, 'tableCellFormat');
  assert.equal(dataFormat.command, undefined);
  assert.equal(dataFormat.variants, undefined);
  // A value row offers its alternatives as split-button variants.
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
  assert.deepEqual(
    [...new Set(lines.map(line => line.split(/\s+/)[0]))].sort(),
    ['MATCHCELL', 'TABLEDIT', 'TABLEEXPORT', 'TABLESTYLE'],
    'no new selector is invented by the cell rows',
  );
});

test('a neighbour or span outside the reported grid keeps its row pending', () => {
  const edge = cellTab(cell({ row: 3, col: 2 }));
  assert.equal(typeof itemById(edge, 'TABLEDITMERGE').pendingKey, 'string',
    'no merge span fits at the last cell');
  assert.equal(typeof itemById(edge, 'MATCHCELL').pendingKey, 'string',
    'no neighbour fits at the last cell');
  assert.equal(itemById(edge, 'TABLEDITUNMERGE').command, 'TABLEDIT UNMERGE 3 2');

  const interior = cellTab(cell({ row: 1, col: 2 }));
  assert.ok(itemById(interior, 'TABLEDITMERGE').command.startsWith('TABLEDIT MERGE 1 2 2 1'));
  assert.equal(itemById(interior, 'TABLEDITMERGE').variants.length, 1);
  assert.ok(itemById(interior, 'MATCHCELL').command.startsWith('MATCHCELL 1 2 2 2'));
  assert.equal(itemById(interior, 'MATCHCELL').variants.length, 1);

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
    cell({ row: 4, rows: 3 }),
    cell({ col: 3, cols: 2 }),
  ]) {
    assert.equal(contextualTableTab(selection('AcDbTable'), block), CONTEXTUAL_TABLE_TAB,
      `${JSON.stringify(block)} must keep the no-cell tab`);
  }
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
    assert.equal(/AutoCAD|2024|this build|older-host|本构建|旧宿主/i.test(catalog[dataFormat.pendingKey]), false);
  }
  assert.equal(itemById(old, 'TABLEDITFORMATALIGN').command, 'TABLEDIT FORMAT 2 1 ALIGN TL');
  assert.equal(itemById(old, 'TABLEDITFORMATROTATION').command, 'TABLEDIT FORMAT 2 1 ROTATION 0');
});

test('the cell variant adds no new catalog key outside the two languages', () => {
  const keys = new Set();
  for (const panel of cellTab(cell()).panels) {
    keys.add(panel.titleKey);
    for (const group of panel.subgroups ?? []) keys.add(group.titleKey);
    for (const item of panelItems(panel)) {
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
});
