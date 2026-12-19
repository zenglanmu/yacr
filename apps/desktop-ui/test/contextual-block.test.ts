// Contextual Block Reference ribbon tab contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  BLOCK_SELECTION_TYPES,
  CONTEXTUAL_BLOCK_TAB,
  CONTEXTUAL_BLOCK_TAB_ID,
  blockSelectionType,
  contextualBlockTab,
} from '../src/ribbon/contextual-block.ts';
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

test('only a single-unmixed AcDbBlockReference selection opens the Block Reference tab', () => {
  assert.deepEqual([...BLOCK_SELECTION_TYPES], ['AcDbBlockReference']);
  assert.equal(blockSelectionType(null), null);
  assert.equal(blockSelectionType(selection('AcDbLine')), null);
  assert.equal(blockSelectionType(selection('AcDbHatch')), null);
  assert.equal(blockSelectionType(selection('AcDbBlockReference', { count: 0, empty: true })), null);
  assert.equal(blockSelectionType(selection('AcDbBlockReference')), 'AcDbBlockReference');
  assert.equal(blockSelectionType(selection('acdbblockreference')), 'AcDbBlockReference');
  assert.equal(contextualBlockTab(selection('AcDbBlockReference')), CONTEXTUAL_BLOCK_TAB);
  for (const rows of [
    [],
    [{ key: 'type', value: 'AcDbBlockReference', group: 'entity', mixed: true, editable: false, kind: 'text', options: [] }],
    [{ key: 'type', value: '   ', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] }],
  ]) {
    assert.equal(contextualBlockTab({ ...selection('AcDbBlockReference'), rows }), null);
  }
});

test('the Block Reference tab is a frozen tail tab with only real actions', () => {
  assert.equal(CONTEXTUAL_BLOCK_TAB.id, CONTEXTUAL_BLOCK_TAB_ID);
  assert.equal(CONTEXTUAL_BLOCK_TAB.contextual, true);
  assert.equal(CONTEXTUAL_BLOCK_TAB.labelKey, 'ribbon.contextual.block');
  assert.equal(RIBBON_TABS.some(tab => tab.id === CONTEXTUAL_BLOCK_TAB_ID), false);
  const ids = CONTEXTUAL_BLOCK_TAB.panels.flatMap(panel => panel.items.map(item => item.id));
  assert.equal(new Set(ids).size, ids.length, 'item ids are unique');
  for (const id of ['EXPLODE', 'ATTSYNC', 'BATTORDER', 'ATTDISP', 'PROPERTIES', 'COPY', 'MOVE', 'ROTATE', 'SCALE', 'MIRROR', 'ERASE', 'SELECTSIMILAR']) {
    assert.ok(ids.includes(id), `missing block contextual item ${id}`);
  }
  for (const panel of CONTEXTUAL_BLOCK_TAB.panels) {
    for (const item of panel.items) {
      assert.ok(item.command || item.action, `${item.id} must carry a real dispatch token`);
      assert.equal(Boolean(item.pendingKey), false, `${item.id} is not a placeholder`);
    }
  }
  for (const catalog of [zh, en]) {
    for (const key of ['ribbon.contextual.block', 'ribbon.panel.block', 'ribbon.panel.modify',
      'draw.kind.explode', 'draw.kind.attsync', 'draw.kind.battorder', 'draw.kind.attdisp',
      'properties.panel', 'draw.kind.copy', 'draw.kind.move', 'draw.kind.rotate',
      'draw.kind.scale', 'draw.kind.mirror', 'draw.kind.erase', 'draw.kind.selectsimilar']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});

test('Ribbon cascades text, hatch and block contextual tabs through one tail slot', async () => {
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes("from '../ribbon/contextual-block.ts'"));
  assert.ok(ribbon.includes('const blockContextual = textContextual === null && hatchContextual === null'));
  assert.ok(ribbon.includes('? contextualBlockTab(shell.status?.selection)'));
  assert.ok(ribbon.includes("from '../ribbon/contextual-hatch-create.ts'"));
  assert.ok(ribbon.includes('const hatchCreationContextual = contextualHatchCreationTab(shell.status?.tool);'));
  assert.ok(ribbon.includes('const contextualTab = hatchCreationContextual'));
  assert.ok(ribbon.includes('?? dimensionContextual'));
  assert.ok(ribbon.includes('?? tableContextual'));
  assert.ok(ribbon.includes('?? solidContextual'));
  assert.ok(ribbon.includes('?? mleaderContextual;'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(await readModule('ribbon/contextual-block.ts')), false);
});
