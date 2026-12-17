// Contextual 3D Solid ribbon tab contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  CONTEXTUAL_SOLID_TAB,
  CONTEXTUAL_SOLID_TAB_ID,
  SOLID_SELECTION_TYPES,
  contextualSolidTab,
  solidSelectionType,
} from '../src/ribbon/contextual-solid.ts';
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

test('only a single-unmixed AcDb3dSolid selection opens the 3D Solid tab', () => {
  assert.deepEqual([...SOLID_SELECTION_TYPES], ['AcDb3dSolid']);
  assert.equal(solidSelectionType(null), null);
  assert.equal(solidSelectionType(selection('AcDbLine')), null);
  assert.equal(solidSelectionType(selection('AcDbTable')), null);
  assert.equal(solidSelectionType(selection('AcDb3dSolid', { count: 0, empty: true })), null);
  assert.equal(solidSelectionType(selection('AcDb3dSolid')), 'AcDb3dSolid');
  assert.equal(solidSelectionType(selection('acdb3dsolid')), 'AcDb3dSolid');
  assert.equal(contextualSolidTab(selection('AcDb3dSolid')), CONTEXTUAL_SOLID_TAB);
  for (const rows of [
    [],
    [{ key: 'type', value: 'AcDb3dSolid', group: 'entity', mixed: true, editable: false, kind: 'text', options: [] }],
    [{ key: 'type', value: '   ', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] }],
  ]) {
    assert.equal(contextualSolidTab({ ...selection('AcDb3dSolid'), rows }), null);
  }
});

test('the 3D Solid tab is a frozen tail tab with only real actions', () => {
  assert.equal(CONTEXTUAL_SOLID_TAB.id, CONTEXTUAL_SOLID_TAB_ID);
  assert.equal(CONTEXTUAL_SOLID_TAB.contextual, true);
  assert.equal(CONTEXTUAL_SOLID_TAB.labelKey, 'ribbon.contextual.solid');
  assert.equal(RIBBON_TABS.some(tab => tab.id === CONTEXTUAL_SOLID_TAB_ID), false);
  const ids = CONTEXTUAL_SOLID_TAB.panels.flatMap(panel => panel.items.map(item => item.id));
  assert.equal(new Set(ids).size, ids.length, 'item ids are unique');
  for (const id of ['UNION', 'SUBTRACT', 'INTERSECT', 'CHAMFEREDGE', 'FILLETEDGE', 'SHELLBOX', 'PROPERTIES', 'COPY', 'MOVE', 'ROTATE', 'SCALE', 'MIRROR', 'ERASE']) {
    assert.ok(ids.includes(id), `missing solid contextual item ${id}`);
  }
  for (const panel of CONTEXTUAL_SOLID_TAB.panels) {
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
    for (const key of ['ribbon.contextual.solid', 'ribbon.panel.solid', 'ribbon.panel.modify',
      'draw.kind.union', 'draw.kind.subtract', 'draw.kind.intersect', 'draw.kind.chamferedge',
      'draw.kind.filletedge', 'draw.kind.shell', 'properties.panel', 'draw.kind.copy', 'draw.kind.move',
      'draw.kind.rotate', 'draw.kind.scale', 'draw.kind.mirror', 'draw.kind.erase']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});

test('Ribbon cascades solid after table through one tail slot', async () => {
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes("from '../ribbon/contextual-solid.ts'"));
  assert.ok(ribbon.includes('const solidContextual = textContextual === null'));
  assert.ok(ribbon.includes('? contextualSolidTab(shell.status?.selection)'));
  assert.ok(ribbon.includes('?? solidContextual'));
  assert.ok(ribbon.includes('?? mleaderContextual;'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(await readModule('ribbon/contextual-solid.ts')), false);
});
