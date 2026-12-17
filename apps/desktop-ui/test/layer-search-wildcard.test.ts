// Layer-name filter wildcard contract (Layer Properties Manager search).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { filterLayers, layerNamePattern } from '../src/layers/layers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

function row(name) {
  return {
    name, visible: true, databaseVisible: true, overridden: false, current: false,
    color: { aci: 7, rgb: '#ffffff' }, linetype: 'Continuous', lineweight: 'ByLayer',
    transparency: '0', locked: false, frozen: false, off: false, plottable: true,
  };
}

const rows = ['0', 'WALLS', 'inner wall', 'WALL-A', 'hatch', 'hatch_border', 'A+B', 'layer[1]'].map(row);

test('plain layer search stays a case-insensitive substring filter', () => {
  assert.equal(layerNamePattern('wall'), null);
  assert.deepEqual(filterLayers(rows, 'wall').map(layer => layer.name), ['WALLS', 'inner wall', 'WALL-A']);
  assert.equal(filterLayers(rows, ''), rows);
  assert.equal(filterLayers(rows, '   '), rows);
});

test('wildcard layer search matches whole names with * and ? and escapes regex characters', () => {
  assert.ok(layerNamePattern('h*') instanceof RegExp);
  assert.deepEqual(filterLayers(rows, 'h*').map(layer => layer.name), ['hatch', 'hatch_border']);
  assert.deepEqual(filterLayers(rows, 'HATCH*').map(layer => layer.name), ['hatch', 'hatch_border']);
  assert.deepEqual(filterLayers(rows, '*wall*').map(layer => layer.name), ['WALLS', 'inner wall', 'WALL-A']);
  assert.deepEqual(filterLayers(rows, 'wall*').map(layer => layer.name), ['WALLS', 'WALL-A']);
  assert.deepEqual(filterLayers(rows, '*wall').map(layer => layer.name), ['inner wall']);
  assert.deepEqual(filterLayers(rows, '?').map(layer => layer.name), ['0']);
  assert.deepEqual(filterLayers(rows, 'a+b').map(layer => layer.name), ['A+B']);
  assert.deepEqual(filterLayers(rows, 'A+*').map(layer => layer.name), ['A+B']);
  // `[1]` is an AutoCAD character set under the official 2024 syntax, so the
  // literal name needs the backquote escape.
  assert.deepEqual(filterLayers(rows, 'layer[1]').map(layer => layer.name), []);
  assert.deepEqual(filterLayers(rows, 'layer`[1]').map(layer => layer.name), ['layer[1]']);
  assert.deepEqual(filterLayers(rows, 'no-*').map(layer => layer.name), []);
  assert.deepEqual(filterLayers(null, 'h*'), []);
});

test('the full AutoCAD 2024 wildcard set works (# @ . ~ [ ] `)', () => {
  const extra = ['A1', 'A2', 'AB', 'A-', 'A.', 'A+B', 'hatch', 'HATCH', 'layer1', 'layer[1]'].map(row);
  // # digit, @ letter, . non-alphanumeric.
  assert.deepEqual(filterLayers(extra, 'A#').map(layer => layer.name), ['A1', 'A2']);
  assert.deepEqual(filterLayers(extra, 'A@').map(layer => layer.name), ['AB']);
  assert.deepEqual(filterLayers(extra, 'A+@').map(layer => layer.name), ['A+B']);
  assert.deepEqual(filterLayers(extra, 'A.').map(layer => layer.name), ['A-', 'A.']);
  // Character sets, negated sets and ranges.
  assert.deepEqual(filterLayers(extra, 'layer[12]').map(layer => layer.name), ['layer1']);
  assert.deepEqual(filterLayers(extra, 'A[~0-9]').map(layer => layer.name), ['AB', 'A-', 'A.']);
  assert.deepEqual(filterLayers(extra, 'A[~1-2]').map(layer => layer.name), ['AB', 'A-', 'A.']);
  assert.deepEqual(filterLayers(extra, 'A[1-2]').map(layer => layer.name), ['A1', 'A2']);
  // Leading ~ inverts the whole pattern.
  assert.deepEqual(filterLayers(extra, '~A*').map(layer => layer.name), ['hatch', 'HATCH', 'layer1', 'layer[1]']);
  assert.deepEqual(filterLayers(extra, '~*ha*').map(layer => layer.name), ['A1', 'A2', 'AB', 'A-', 'A.', 'A+B', 'layer1', 'layer[1]']);
  // A backquote reads the next character literally.
  assert.deepEqual(filterLayers(extra, 'A`+B').map(layer => layer.name), ['A+B']);
  assert.deepEqual(filterLayers(extra, 'layer`[1`]').map(layer => layer.name), ['layer[1]']);
  // A lone ~ falls back to the plain substring rule instead of throwing.
  assert.deepEqual(filterLayers(extra, '~'), []);
});

test('the layers search input advertises the wildcard hint in both locales', async () => {
  const tools = await readModule('components/LayersPaletteTools.tsx');
  assert.ok(tools.includes("title={t('layers.search_hint')}"));
  for (const [locale, key] of [[zh, 'layers.search_hint'], [en, 'layers.search_hint']]) {
    assert.equal(typeof locale[key], 'string', key);
    assert.ok(locale[key].trim().length > 0, key);
  }
  assert.match(en['layers.search_hint'], /wildcard/i);
  assert.match(zh['layers.search_hint'], /通配符/);
  for (const token of ['#', '@', '.', '~', '[A-G]', '`']) {
    assert.ok(en['layers.search_hint'].includes(token), `en hint documents ${token}`);
    assert.ok(zh['layers.search_hint'].includes(token), `zh hint documents ${token}`);
  }
});
