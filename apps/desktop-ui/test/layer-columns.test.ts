// Layer Properties Manager column visibility (AutoCAD 2024 Column Names menu).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  DEFAULT_LAYER_COLUMN_VISIBILITY,
  LAYER_COLUMNS,
  LAYER_COLUMN_MENU_IDS,
  isLayerColumnVisible,
  layerColumnMenu,
  layerColumnsCustomized,
  layerGridTemplate,
  toggleLayerColumn,
} from '../src/layers/layer-columns.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('the default grid template matches the stylesheet and hiding drops one track', async () => {
  const css = await readModule('layers-palette.css');
  const defaultTemplate = '28px minmax(110px, 1fr) 30px 30px 30px 82px 82px 66px 72px 34px 56px';
  assert.ok(css.includes(`--layers-grid: ${defaultTemplate};`), 'CSS default stays the fixture grid');
  assert.equal(layerGridTemplate(DEFAULT_LAYER_COLUMN_VISIBILITY), defaultTemplate);
  assert.equal(layerColumnsCustomized(DEFAULT_LAYER_COLUMN_VISIBILITY), false);
  const noLinetype = toggleLayerColumn(DEFAULT_LAYER_COLUMN_VISIBILITY, 'linetype');
  assert.equal(isLayerColumnVisible(noLinetype, 'linetype'), false);
  assert.equal(isLayerColumnVisible(DEFAULT_LAYER_COLUMN_VISIBILITY, 'linetype'), true, 'inputs are not mutated');
  assert.equal(layerGridTemplate(noLinetype), '28px minmax(110px, 1fr) 30px 30px 30px 82px 66px 72px 34px 56px');
  assert.equal(layerColumnsCustomized(noLinetype), true);
  const hiddenAll = LAYER_COLUMNS.reduce((acc, column) => toggleLayerColumn(acc, column.key), DEFAULT_LAYER_COLUMN_VISIBILITY);
  assert.equal(layerGridTemplate(hiddenAll), '56px', 'the actions column always remains');
});

test('the column-label menu models real checked toggles and reset', () => {
  const menu = layerColumnMenu(DEFAULT_LAYER_COLUMN_VISIBILITY);
  assert.equal(menu.sections.length, 2);
  const visibilityItems = menu.sections[0].items;
  assert.deepEqual(visibilityItems.map(item => item.id), LAYER_COLUMNS.map(column => `${LAYER_COLUMN_MENU_IDS.togglePrefix}${column.key}`));
  assert.ok(visibilityItems.every(item => item.checked === true));
  assert.ok(visibilityItems.every(item => item.enabled));
  assert.equal(menu.sections[1].items[0].id, LAYER_COLUMN_MENU_IDS.reset);
  const hidden = layerColumnMenu(toggleLayerColumn(DEFAULT_LAYER_COLUMN_VISIBILITY, 'color'));
  assert.equal(hidden.sections[0].items.find(item => item.id.endsWith('.color'))?.checked, false);
  for (const column of LAYER_COLUMNS) {
    assert.equal(typeof zh[column.labelKey], 'string', `zh-CN ${column.labelKey}`);
    assert.equal(typeof en[column.labelKey], 'string', `en ${column.labelKey}`);
  }
  assert.ok(zh['layers.columns.reset'].trim() && en['layers.columns.reset'].trim());
});

test('the palette wires the local column menu without touching host writes', async () => {
  const palette = await readModule('components/LayersPalette.tsx');
  const css = await readModule('layers-palette.css');
  assert.ok(palette.includes('onContextMenu={event => {'));
  assert.ok(palette.includes('layerColumnMenu(columnVisibility)'));
  assert.ok(palette.includes('toggleLayerColumn(current, key)'));
  assert.ok(palette.includes('DEFAULT_LAYER_COLUMN_VISIBILITY'));
  assert.ok(palette.includes('hiddenColumnClasses'));
  assert.ok(palette.includes('--layers-grid'));
  assert.ok(palette.includes('restoreColumnFocus'));
  assert.equal(palette.includes('cad_set_layer_column'), false, 'column visibility is a local view, never a host write');
  for (const key of LAYER_COLUMNS.map(column => column.key)) {
    assert.ok(css.includes(`.layers.is-hide-${key}`), `CSS hides ${key}`);
  }
});
