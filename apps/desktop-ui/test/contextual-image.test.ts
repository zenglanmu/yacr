// Contextual Image ribbon tab contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  CONTEXTUAL_IMAGE_TAB,
  CONTEXTUAL_IMAGE_TAB_ID,
  IMAGE_SELECTION_TYPES,
  contextualImageTab,
  imageSelectionType,
} from '../src/ribbon/contextual-image.ts';
import { contextualTextTab } from '../src/ribbon/contextual-text.ts';
import { contextualMLeaderTab } from '../src/ribbon/contextual-mleader.ts';
import { RIBBON_TABS } from '../src/ribbon/tabs.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

function selection(type: string, overrides = {}) {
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

test('only a single-unmixed AcDbRasterImage selection opens the Image tab', () => {
  assert.deepEqual([...IMAGE_SELECTION_TYPES], ['AcDbRasterImage']);
  assert.equal(imageSelectionType(null), null);
  assert.equal(imageSelectionType(selection('AcDbMultiLeader')), null);
  assert.equal(imageSelectionType(selection('AcDbRasterImage', { count: 0, empty: true })), null);
  assert.equal(imageSelectionType(selection('AcDbRasterImage')), 'AcDbRasterImage');
  assert.equal(imageSelectionType(selection('acdbrasterimage')), 'AcDbRasterImage');
  assert.equal(contextualImageTab(selection('AcDbRasterImage')), CONTEXTUAL_IMAGE_TAB);
  assert.equal(contextualTextTab(selection('AcDbRasterImage')), null, 'images use their own tab');
  assert.equal(contextualMLeaderTab(selection('AcDbRasterImage')), null);
  for (const rows of [
    [],
    [{ key: 'type', value: 'AcDbRasterImage', group: 'entity', mixed: true, editable: false, kind: 'text', options: [] }],
    [{ key: 'type', value: '   ', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] }],
  ]) {
    assert.equal(contextualImageTab({ ...selection('AcDbRasterImage'), rows }), null);
  }
});

test('the Image tab is a frozen tail tab with only real actions', () => {
  assert.equal(CONTEXTUAL_IMAGE_TAB.id, CONTEXTUAL_IMAGE_TAB_ID);
  assert.equal(CONTEXTUAL_IMAGE_TAB.contextual, true);
  assert.equal(CONTEXTUAL_IMAGE_TAB.labelKey, 'ribbon.contextual.image');
  assert.equal(RIBBON_TABS.some(tab => tab.id === CONTEXTUAL_IMAGE_TAB_ID), false);
  const ids = CONTEXTUAL_IMAGE_TAB.panels.flatMap(panel => panel.items.map(item => item.id));
  assert.equal(new Set(ids).size, ids.length, 'item ids are unique');
  for (const id of ['IMAGEADJUST', 'IMAGECLIP', 'CLIP', 'PROPERTIES', 'COPY', 'MOVE', 'ROTATE', 'SCALE', 'MIRROR', 'ERASE']) {
    assert.ok(ids.includes(id), `missing image contextual item ${id}`);
  }
  for (const panel of CONTEXTUAL_IMAGE_TAB.panels) {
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
    for (const key of ['ribbon.contextual.image', 'ribbon.panel.adjust', 'ribbon.panel.clipping',
      'ribbon.panel.modify', 'draw.kind.imageadjust', 'draw.kind.imageclip', 'draw.kind.clip',
      'properties.panel', 'draw.kind.copy', 'draw.kind.move', 'draw.kind.rotate', 'draw.kind.scale',
      'draw.kind.mirror', 'draw.kind.erase']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});

test('Ribbon cascades image after solid through one tail slot', async () => {
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes("from '../ribbon/contextual-image.ts'"));
  assert.ok(ribbon.includes('const imageContextual = textContextual === null'));
  assert.ok(ribbon.includes('? contextualImageTab(shell.status?.selection)'));
  assert.ok(ribbon.includes('?? imageContextual'));
  assert.ok(ribbon.includes('?? mleaderContextual;'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(await readModule('ribbon/contextual-image.ts')), false);
});
