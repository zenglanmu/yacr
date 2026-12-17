// Contextual Hatch Editor ribbon tab contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  CONTEXTUAL_HATCH_TAB,
  CONTEXTUAL_HATCH_TAB_ID,
  HATCH_SELECTION_TYPES,
  contextualHatchTab,
  hatchSelectionType,
} from '../src/ribbon/contextual-hatch.ts';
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

test('only a single-unmixed AcDbHatch selection opens the Hatch Editor tab', () => {
  assert.deepEqual([...HATCH_SELECTION_TYPES], ['AcDbHatch']);
  assert.equal(hatchSelectionType(null), null);
  assert.equal(hatchSelectionType(undefined), null);
  assert.equal(hatchSelectionType(selection('AcDbLine')), null);
  assert.equal(hatchSelectionType(selection('AcDbText')), null);
  assert.equal(hatchSelectionType(selection('AcDbHatch', { count: 0, empty: true })), null);
  assert.equal(hatchSelectionType(selection('AcDbHatch')), 'AcDbHatch');
  assert.equal(hatchSelectionType(selection('acdbhatch')), 'AcDbHatch');
  assert.equal(contextualHatchTab(selection('AcDbHatch')), CONTEXTUAL_HATCH_TAB);
  for (const rows of [
    [],
    [{ key: 'layer', value: '0', group: 'entity', mixed: false, editable: true, kind: 'enum', options: [] }],
    [{ key: 'type', value: 'AcDbHatch', group: 'entity', mixed: true, editable: false, kind: 'text', options: [] }],
    [{ key: 'type', value: '  ', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] }],
  ]) {
    assert.equal(contextualHatchTab({ ...selection('AcDbHatch'), rows }), null);
  }
});

test('the Hatch Editor tab is a real frozen tail tab with only real actions', () => {
  assert.equal(CONTEXTUAL_HATCH_TAB.id, CONTEXTUAL_HATCH_TAB_ID);
  assert.equal(CONTEXTUAL_HATCH_TAB.contextual, true);
  assert.equal(CONTEXTUAL_HATCH_TAB.labelKey, 'ribbon.contextual.hatch');
  assert.equal(RIBBON_TABS.some(tab => tab.id === CONTEXTUAL_HATCH_TAB_ID), false);
  const ids = CONTEXTUAL_HATCH_TAB.panels.flatMap(panel => panel.items.map(item => item.id));
  assert.equal(new Set(ids).size, ids.length, 'item ids are unique');
  for (const id of ['HATCHEDIT', 'HATCHTOBACK', 'HATCHGENERATEBOUNDARY', 'HATCHSETBOUNDARY', 'PROPERTIES']) {
    assert.ok(ids.includes(id), `missing hatch contextual item ${id}`);
  }
  const hatchEdit = CONTEXTUAL_HATCH_TAB.panels[0].items[0];
  assert.equal(hatchEdit.command, 'HATCHEDIT');
  assert.equal(hatchEdit.large, true);
  assert.deepEqual(hatchEdit.variants?.map(item => item.command), ['HATCHEDIT SOLID', 'HATCHEDIT GRADIENT']);
  for (const panel of CONTEXTUAL_HATCH_TAB.panels) {
    for (const item of panel.items) {
      assert.ok(item.command || item.action, `${item.id} must carry a real dispatch token`);
      assert.equal(Boolean(item.pendingKey), false, `${item.id} is not a placeholder`);
    }
  }
  const keys = new Set(['ribbon.contextual.hatch', 'ribbon.panel.hatch_pattern', 'ribbon.panel.hatch_boundary']);
  for (const panel of CONTEXTUAL_HATCH_TAB.panels) {
    keys.add(panel.titleKey);
    for (const item of panel.items) {
      keys.add(item.labelKey);
      for (const variant of item.variants ?? []) keys.add(variant.labelKey);
    }
  }
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
  }
});

test('Ribbon chooses text or hatch contextual tab through one tail slot', async () => {
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes("from '../ribbon/contextual-hatch.ts'"));
  assert.ok(ribbon.includes('const textContextual = contextualTextTab(shell.status?.selection);'));
  assert.ok(ribbon.includes('const hatchContextual = textContextual === null ? contextualHatchTab(shell.status?.selection) : null;'));
  assert.ok(ribbon.includes('const contextualTab = textContextual'));
  assert.ok(ribbon.includes('?? dimensionContextual'));
  assert.ok(ribbon.includes('?? tableContextual'));
  assert.ok(ribbon.includes('?? solidContextual'));
  assert.ok(ribbon.includes('?? mleaderContextual;'));
  assert.ok(ribbon.includes('contextualTab ? [...RIBBON_TABS, contextualTab] : RIBBON_TABS'));
  assert.ok(ribbon.includes('wasContextual.current = contextualId;'));
  assert.ok(ribbon.includes("previous === wasContextual.current || !previous ? 'home' : previous"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(await readModule('ribbon/contextual-hatch.ts')), false);
});
