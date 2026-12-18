// Layer Properties Manager state filter contract: pure rows + toolbar source.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  LAYER_FILTER_KEYS,
  filterLayersByState,
  invertLayerRows,
  layerFilterLabelKey,
  matchesLayerFilter,
} from '../src/layers/layer-filter.ts';
import { parseLayersAnswer } from '../src/layers/layers-model.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

function row(name, overrides = {}) {
  return {
    name,
    visible: true,
    databaseVisible: true,
    overridden: false,
    current: false,
    color: { aci: 7, rgb: '#ffffff' },
    linetype: 'Continuous',
    lineweight: 'ByLayer',
    transparency: '0',
    locked: false,
    frozen: false,
    off: false,
    plottable: true,
    ...overrides,
  };
}

const ROWS = [
  row('0'),
  row('WALLS', { overridden: true }),
  row('OFF_LAYER', { off: true, visible: false, databaseVisible: false }),
  row('FROZEN_LAYER', { frozen: true, visible: false, databaseVisible: false }),
  row('LOCKED_LAYER', { locked: true }),
  row('HIDDEN_BOTH', { off: true, frozen: true, visible: false }),
];

test('each state filter selects exactly the stored state it names', () => {
  assert.deepEqual(LAYER_FILTER_KEYS, ['all', 'used', 'on', 'off', 'frozen', 'locked', 'overridden']);
  assert.deepEqual(filterLayersByState(ROWS, 'all').map(r => r.name), [
    '0', 'WALLS', 'OFF_LAYER', 'FROZEN_LAYER', 'LOCKED_LAYER', 'HIDDEN_BOTH',
  ]);
  assert.deepEqual(filterLayersByState(ROWS, 'on').map(r => r.name), ['0', 'WALLS', 'LOCKED_LAYER']);
  assert.deepEqual(filterLayersByState(ROWS, 'off').map(r => r.name), ['OFF_LAYER', 'HIDDEN_BOTH']);
  assert.deepEqual(filterLayersByState(ROWS, 'frozen').map(r => r.name), ['FROZEN_LAYER', 'HIDDEN_BOTH']);
  assert.deepEqual(filterLayersByState(ROWS, 'locked').map(r => r.name), ['LOCKED_LAYER']);
  assert.deepEqual(filterLayersByState(ROWS, 'overridden').map(r => r.name), ['WALLS']);
  // Direct predicates agree with the list filter.
  for (const filter of LAYER_FILTER_KEYS) {
    for (const r of ROWS) {
      assert.equal(matchesLayerFilter(r, filter), filterLayersByState([r], filter).length === 1, `${filter}:${r.name}`);
    }
  }
});

test('All used layers selects the host usage projection, never visibility', () => {
  const rows = [
    row('EMPTY_ON', { used: false }),
    row('USED_ON', { used: true }),
    row('USED_HIDDEN', { used: true, off: true, visible: false, databaseVisible: false }),
    row('LEGACY', {}),
  ];
  assert.deepEqual(filterLayersByState(rows, 'used').map(r => r.name), ['USED_ON', 'USED_HIDDEN']);
  const parsed = parseLayersAnswer({
    layers: [
      { name: 'A', used: true },
      { name: 'B', used: false },
      { name: 'C' },
    ],
  });
  assert.deepEqual(parsed.layers.map(layer => layer.used), [true, false, false]);
});

test('filtering is non-mutating and an unknown state keeps the whole list', () => {
  const copy = filterLayersByState(ROWS, 'all');
  assert.notEqual(copy, ROWS);
  assert.deepEqual(copy, ROWS);
  const unknown = filterLayersByState(ROWS, 'future_state');
  assert.deepEqual(unknown.map(r => r.name), ROWS.map(r => r.name));
  assert.deepEqual(filterLayersByState([], 'locked'), []);
});

test('AutoCAD Invert filter complements a filtered view against the full host list', async () => {
  const off = filterLayersByState(ROWS, 'off');
  assert.deepEqual(invertLayerRows(ROWS, off).map(r => r.name), [
    '0', 'WALLS', 'FROZEN_LAYER', 'LOCKED_LAYER',
  ]);
  // No match inverts to the whole list; the whole list inverts to none. Order
  // stays the host's order and the inputs are never mutated.
  assert.deepEqual(invertLayerRows(ROWS, []).map(r => r.name), ROWS.map(r => r.name));
  assert.deepEqual(invertLayerRows(ROWS, ROWS), []);
  assert.deepEqual(invertLayerRows([], []), []);
  const copy = invertLayerRows(ROWS, off);
  assert.notEqual(copy, ROWS);
  assert.deepEqual(ROWS, [...ROWS]);
  const pane = await readModule('components/LayersFilterPane.tsx');
  assert.ok(pane.includes('className="layers__invert-box"'));
  assert.ok(pane.includes("t('layers.filter.invert')"));
  assert.ok(pane.includes('data-filter={key}'));
  assert.ok(typeof zh['layers.filter.invert'] === 'string' && zh['layers.filter.invert'].trim());
  assert.ok(typeof en['layers.filter.invert'] === 'string' && en['layers.filter.invert'].trim());
});

test('the filter pane and palette pipeline wire the state filter before sorting', async () => {
  const tools = await readModule('components/LayersPaletteTools.tsx');
  const pane = await readModule('components/LayersFilterPane.tsx');
  const palette = await readModule('components/LayersPalette.tsx');
  assert.ok(tools.includes("t('layers.filters.toggle')"));
  assert.ok(pane.includes("t('layers.filters.title')"));
  assert.ok(pane.includes('LAYER_FILTER_KEYS.map'));
  assert.ok(pane.includes('layerFilterLabelKey(key)'));
  assert.ok(palette.includes('<LayersFilterPane'));
  assert.ok(palette.includes('filter={stateFilter}'));
  assert.ok(palette.includes('invert={invertFilter}'));
  assert.ok(palette.includes('setFiltersOpen(open => !open)'));
  assert.ok(palette.includes('filterLayersByState(filteredRows, stateFilter)'));
  assert.ok(palette.includes('invertLayerRows(state.layers, stateRows)'));
  assert.ok(palette.indexOf('filterLayersByState(filteredRows, stateFilter)') < palette.indexOf('sortLayers(viewRows, sort)'));
  assert.ok(palette.indexOf('invertLayerRows(state.layers, stateRows)') < palette.indexOf('sortLayers(viewRows, sort)'));
  assert.ok(palette.includes("useState<LayerFilterKey>('all')"));
  assert.ok(palette.includes('useState(false)'), 'the Invert filter checkbox starts off');
  for (const key of LAYER_FILTER_KEYS) {
    const labelKey = layerFilterLabelKey(key);
    assert.equal(typeof zh[labelKey], 'string', `zh-CN ${labelKey}`);
    assert.equal(typeof en[labelKey], 'string', `en ${labelKey}`);
    assert.ok(zh[labelKey].trim() && en[labelKey].trim(), labelKey);
  }
  assert.equal(/[\u3400-\u9fff]/.test(await readModule('layers/layer-filter.ts')), false);
});
