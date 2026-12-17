// Contextual Multileader ribbon tab contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  CONTEXTUAL_MLEADER_TAB,
  CONTEXTUAL_MLEADER_TAB_ID,
  MLEADER_SELECTION_TYPES,
  contextualMLeaderTab,
  mleaderSelectionType,
} from '../src/ribbon/contextual-mleader.ts';
import { contextualTextTab } from '../src/ribbon/contextual-text.ts';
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

test('only a single-unmixed AcDbMultiLeader selection opens the Multileader tab', () => {
  assert.deepEqual([...MLEADER_SELECTION_TYPES], ['AcDbMultiLeader']);
  assert.equal(mleaderSelectionType(null), null);
  assert.equal(mleaderSelectionType(selection('AcDbText')), null);
  assert.equal(mleaderSelectionType(selection('AcDbMText')), null);
  assert.equal(mleaderSelectionType(selection('AcDbMultiLeader', { count: 0, empty: true })), null);
  assert.equal(mleaderSelectionType(selection('AcDbMultiLeader')), 'AcDbMultiLeader');
  assert.equal(mleaderSelectionType(selection('acdbmultileader')), 'AcDbMultiLeader');
  assert.equal(contextualMLeaderTab(selection('AcDbMultiLeader')), CONTEXTUAL_MLEADER_TAB);
  assert.equal(contextualTextTab(selection('AcDbMultiLeader')), null, 'multileaders use their own tab');
  for (const rows of [
    [],
    [{ key: 'type', value: 'AcDbMultiLeader', group: 'entity', mixed: true, editable: false, kind: 'text', options: [] }],
    [{ key: 'type', value: '   ', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] }],
  ]) {
    assert.equal(contextualMLeaderTab({ ...selection('AcDbMultiLeader'), rows }), null);
  }
});

test('the Multileader tab is a frozen tail tab with only real actions', () => {
  assert.equal(CONTEXTUAL_MLEADER_TAB.id, CONTEXTUAL_MLEADER_TAB_ID);
  assert.equal(CONTEXTUAL_MLEADER_TAB.contextual, true);
  assert.equal(CONTEXTUAL_MLEADER_TAB.labelKey, 'ribbon.contextual.mleader');
  assert.equal(RIBBON_TABS.some(tab => tab.id === CONTEXTUAL_MLEADER_TAB_ID), false);
  const ids = CONTEXTUAL_MLEADER_TAB.panels.flatMap(panel => panel.items.map(item => item.id));
  assert.equal(new Set(ids).size, ids.length, 'item ids are unique');
  for (const id of ['MLEADERSTYLE', 'PROPERTIES', 'COPY', 'MOVE', 'ROTATE', 'SCALE', 'MIRROR', 'ERASE']) {
    assert.ok(ids.includes(id), `missing multileader contextual item ${id}`);
  }
  for (const panel of CONTEXTUAL_MLEADER_TAB.panels) {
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
    for (const key of ['ribbon.contextual.mleader', 'ribbon.panel.leader', 'ribbon.panel.modify',
      'draw.kind.mleaderstyle', 'draw.kind.mleaderstyle.hint', 'properties.panel', 'draw.kind.copy',
      'draw.kind.move', 'draw.kind.rotate', 'draw.kind.scale', 'draw.kind.mirror', 'draw.kind.erase']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});

test('Ribbon cascades multileader after solid through one tail slot', async () => {
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes("from '../ribbon/contextual-mleader.ts'"));
  assert.ok(ribbon.includes('const mleaderContextual = textContextual === null'));
  assert.ok(ribbon.includes('? contextualMLeaderTab(shell.status?.selection)'));
  assert.ok(ribbon.includes('?? mleaderContextual;'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(await readModule('ribbon/contextual-mleader.ts')), false);
});
