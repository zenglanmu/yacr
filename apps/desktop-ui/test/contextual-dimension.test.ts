// Contextual Dimension ribbon tab contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  CONTEXTUAL_DIMENSION_TAB,
  CONTEXTUAL_DIMENSION_TAB_ID,
  DIMENSION_SELECTION_TYPES,
  contextualDimensionTab,
  dimensionSelectionType,
} from '../src/ribbon/contextual-dimension.ts';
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

test('only a single-unmixed AcDbDimension selection opens the Dimension tab', () => {
  assert.deepEqual([...DIMENSION_SELECTION_TYPES], ['AcDbDimension']);
  assert.equal(dimensionSelectionType(null), null);
  assert.equal(dimensionSelectionType(selection('AcDbLine')), null);
  assert.equal(dimensionSelectionType(selection('AcDbBlockReference')), null);
  assert.equal(dimensionSelectionType(selection('AcDbDimension', { count: 0, empty: true })), null);
  assert.equal(dimensionSelectionType(selection('AcDbDimension')), 'AcDbDimension');
  assert.equal(dimensionSelectionType(selection('acdbdimension')), 'AcDbDimension');
  assert.equal(dimensionSelectionType(selection('AcDbDimension', { count: 13 })), 'AcDbDimension');
  assert.equal(contextualDimensionTab(selection('AcDbDimension')), CONTEXTUAL_DIMENSION_TAB);
  for (const rows of [
    [],
    [{ key: 'type', value: 'AcDbDimension', group: 'entity', mixed: true, editable: false, kind: 'text', options: [] }],
    [{ key: 'type', value: '   ', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] }],
  ]) {
    assert.equal(contextualDimensionTab({ ...selection('AcDbDimension'), rows }), null);
  }
});

test('the Dimension tab is a frozen tail tab with only real actions', () => {
  assert.equal(CONTEXTUAL_DIMENSION_TAB.id, CONTEXTUAL_DIMENSION_TAB_ID);
  assert.equal(CONTEXTUAL_DIMENSION_TAB.contextual, true);
  assert.equal(CONTEXTUAL_DIMENSION_TAB.labelKey, 'ribbon.contextual.dimension');
  assert.equal(RIBBON_TABS.some(tab => tab.id === CONTEXTUAL_DIMENSION_TAB_ID), false);
  const ids = CONTEXTUAL_DIMENSION_TAB.panels.flatMap(panel => panel.items.map(item => item.id));
  assert.equal(new Set(ids).size, ids.length, 'item ids are unique');
  for (const id of ['DIMEDIT', 'DIMTEDIT', 'DIMOVERRIDE', 'DIMSPACE', 'DIMSTYLE', 'PROPERTIES']) {
    assert.ok(ids.includes(id), `missing dimension contextual item ${id}`);
  }
  for (const panel of CONTEXTUAL_DIMENSION_TAB.panels) {
    for (const item of panel.items) {
      assert.ok(item.command || item.action, `${item.id} must carry a real dispatch token`);
      assert.equal(Boolean(item.pendingKey), false, `${item.id} is not a placeholder`);
    }
  }
  for (const catalog of [zh, en]) {
    for (const key of ['ribbon.contextual.dimension', 'ribbon.panel.dimension_style',
      'ribbon.panel.dimension', 'draw.kind.dimedit', 'draw.kind.dimtedit',
      'draw.kind.dimoverride', 'draw.kind.dimspace', 'draw.kind.dimstyle', 'properties.panel']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});

test('Ribbon cascades dimension after text, hatch and block through one tail slot', async () => {
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes("from '../ribbon/contextual-dimension.ts'"));
  assert.ok(ribbon.includes('const dimensionContextual = textContextual === null'));
  assert.ok(ribbon.includes('? contextualDimensionTab(shell.status?.selection)'));
  assert.ok(ribbon.includes("from '../ribbon/contextual-hatch-create.ts'"));
  assert.ok(ribbon.includes('const hatchCreationContextual = contextualHatchCreationTab(shell.status?.tool);'));
  assert.ok(ribbon.includes('const contextualTab = hatchCreationContextual'));
  assert.ok(ribbon.includes('?? dimensionContextual'));
  assert.ok(ribbon.includes('?? tableContextual'));
  assert.ok(ribbon.includes('?? solidContextual'));
  assert.ok(ribbon.includes('?? mleaderContextual;'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(await readModule('ribbon/contextual-dimension.ts')), false);
});
