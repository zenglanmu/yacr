// Contextual Table ribbon tab contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  CONTEXTUAL_TABLE_TAB,
  CONTEXTUAL_TABLE_TAB_ID,
  TABLE_SELECTION_TYPES,
  contextualTableTab,
  tableSelectionType,
} from '../src/ribbon/contextual-table.ts';
import { RIBBON_TABS } from '../src/ribbon/tabs.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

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

test('only a single-unmixed AcDbTable selection opens the Table tab', () => {
  assert.deepEqual([...TABLE_SELECTION_TYPES], ['AcDbTable']);
  assert.equal(tableSelectionType(null), null);
  assert.equal(tableSelectionType(selection('AcDbLine')), null);
  assert.equal(tableSelectionType(selection('AcDbDimension')), null);
  assert.equal(tableSelectionType(selection('AcDbTable', { count: 0, empty: true })), null);
  assert.equal(tableSelectionType(selection('AcDbTable')), 'AcDbTable');
  assert.equal(tableSelectionType(selection('acdbtable')), 'AcDbTable');
  assert.equal(contextualTableTab(selection('AcDbTable')), CONTEXTUAL_TABLE_TAB);
  for (const rows of [
    [],
    [{ key: 'type', value: 'AcDbTable', group: 'entity', mixed: true, editable: false, kind: 'text', options: [] }],
    [{ key: 'type', value: '   ', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] }],
  ]) {
    assert.equal(contextualTableTab({ ...selection('AcDbTable'), rows }), null);
  }
});

test('the Table tab is a frozen tail tab with only real actions', () => {
  assert.equal(CONTEXTUAL_TABLE_TAB.id, CONTEXTUAL_TABLE_TAB_ID);
  assert.equal(CONTEXTUAL_TABLE_TAB.contextual, true);
  assert.equal(CONTEXTUAL_TABLE_TAB.labelKey, 'ribbon.contextual.table');
  assert.equal(RIBBON_TABS.some(tab => tab.id === CONTEXTUAL_TABLE_TAB_ID), false);
  const ids = CONTEXTUAL_TABLE_TAB.panels.flatMap(panel => panel.items.map(item => item.id));
  assert.equal(new Set(ids).size, ids.length, 'item ids are unique');
  for (const id of ['TABLEDIT', 'TABLEEXPORT', 'TABLESTYLE', 'PROPERTIES']) {
    assert.ok(ids.includes(id), `missing table contextual item ${id}`);
  }
  for (const panel of CONTEXTUAL_TABLE_TAB.panels) {
    for (const item of panel.items) {
      assert.ok(item.command || item.action, `${item.id} must carry a real dispatch token`);
      assert.equal(Boolean(item.pendingKey), false, `${item.id} is not a placeholder`);
      if (item.hintKey !== undefined) {
        for (const catalog of [zh, en]) {
          assert.equal(typeof catalog[item.hintKey], 'string', item.hintKey);
          assert.ok(catalog[item.hintKey].trim().length > 0, item.hintKey);
        }
      }
    }
  }
  for (const catalog of [zh, en]) {
    for (const key of ['ribbon.contextual.table', 'ribbon.panel.table',
      'draw.kind.tabledit', 'draw.kind.tableexport', 'draw.kind.tablestyle', 'properties.panel']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});

test('Ribbon cascades table after dimension through one tail slot', async () => {
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes("from '../ribbon/contextual-table.ts'"));
  assert.ok(ribbon.includes('const tableContextual = textContextual === null'));
  assert.ok(ribbon.includes('? contextualTableTab(shell.status?.selection)'));
  assert.ok(ribbon.includes('?? tableContextual'));
  assert.ok(ribbon.includes('?? solidContextual'));
  assert.ok(ribbon.includes('?? mleaderContextual;'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(await readModule('ribbon/contextual-table.ts')), false);
});
