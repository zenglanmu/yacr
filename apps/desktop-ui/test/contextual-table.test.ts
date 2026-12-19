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
  TABLEROWINSERTABOVE: 'TABLE',
  TABLEROWINSERTBELOW: 'TABLE',
  TABLEROWDELETE: 'TABLE',
  TABLECOLUMNINSERTLEFT: 'TABLE',
  TABLECOLUMNINSERTRIGHT: 'TABLE',
  TABLECOLUMNDELETE: 'TABLE',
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
  assert.ok(ribbon.includes('? contextualTableTab(shell.status?.selection)'));
  assert.ok(ribbon.includes('?? tableContextual'));
  assert.ok(ribbon.includes('?? solidContextual'));
  assert.ok(ribbon.includes('?? mleaderContextual;'));
});
