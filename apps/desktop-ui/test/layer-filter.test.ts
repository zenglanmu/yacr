// Layer Properties Manager filter contract: official predefined order, state
// filters, pure rows and pane source.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  LAYER_FILTER_KEYS,
  LAYER_PREDEFINED_FILTERS,
  LAYER_STATE_FILTER_KEYS,
  filterLayersByState,
  invertLayerRows,
  isPredefinedFilterKey,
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
    xrefDependent: false,
    viewportOverridden: false,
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

test('the seven official predefined filters appear in official order with honest enablement', async () => {
  const official = [
    ['all', 'layers.filter.all', 'All', true],
    ['non_xref', 'layers.filter.non_xref', 'All non-Xref Layers', true],
    ['used', 'layers.filter.used', 'All Used Layers', true],
    ['xref', 'layers.filter.xref', 'Xref', true],
    ['xref_overrides', 'layers.filter.xref_overrides', 'Xref Overrides', false],
    ['viewport_overrides', 'layers.filter.viewport_overrides', 'Viewport Overrides', true],
    ['unreconciled_new', 'layers.filter.unreconciled_new', 'Unreconciled New Layers', false],
  ];
  assert.deepEqual(LAYER_PREDEFINED_FILTERS.map(entry => entry.id), official.map(entry => entry[0]));
  assert.deepEqual(LAYER_PREDEFINED_FILTERS.map(entry => entry.labelKey), official.map(entry => entry[1]));
  assert.deepEqual(LAYER_PREDEFINED_FILTERS.map(entry => entry.enabled), official.map(entry => entry[3]));
  assert.deepEqual(
    LAYER_PREDEFINED_FILTERS.map(entry => entry.key),
    ['all', 'non_xref', 'used', 'xref', null, 'viewport_overrides', null],
  );
  for (const [id, labelKey, label, enabled] of official) {
    assert.equal(en[labelKey], label, `official English label for ${id}`);
    assert.equal(typeof zh[labelKey], 'string', `zh-CN ${labelKey}`);
    assert.ok(zh[labelKey].trim().length > 0, `zh-CN ${labelKey} is not blank`);
  }
  // The unmodelled entries are disabled with a resolvable pending sentence;
  // the real entries carry no pending sentence.
  for (const entry of LAYER_PREDEFINED_FILTERS) {
    if (entry.enabled) {
      assert.equal(entry.pendingKey, undefined, `${entry.id} is real`);
    } else {
      assert.equal(entry.key, null, `${entry.id} has no runnable key`);
      assert.equal(typeof entry.pendingKey, 'string', `${entry.id} names a pending reason`);
      assert.equal(typeof en[entry.pendingKey], 'string', `en ${entry.pendingKey}`);
      assert.equal(typeof zh[entry.pendingKey], 'string', `zh-CN ${entry.pendingKey}`);
    }
  }
  // All non-Xref Layers and Xref read the host's stored xref-dependent flag;
  // their hints must name that source, not claim the flag is unmodelled.
  const nonXref = LAYER_PREDEFINED_FILTERS[1];
  assert.equal(typeof nonXref.hintKey, 'string');
  assert.equal(typeof en[nonXref.hintKey], 'string');
  assert.equal(typeof zh[nonXref.hintKey], 'string');
  assert.ok(/xref/i.test(en[nonXref.hintKey]), 'the hint names the xref-dependent flag');
  assert.equal(/not modeled|未建模/.test(en[nonXref.hintKey] + zh[nonXref.hintKey]), false);
  const xref = LAYER_PREDEFINED_FILTERS[3];
  assert.equal(typeof xref.hintKey, 'string');
  assert.ok(/xref/i.test(en[xref.hintKey]), 'the Xref hint names the xref-dependent flag');
  assert.equal(typeof zh[xref.hintKey], 'string');
  const viewportOverrides = LAYER_PREDEFINED_FILTERS[5];
  assert.equal(typeof viewportOverrides.hintKey, 'string');
  assert.ok(/viewport/i.test(en[viewportOverrides.hintKey]), 'the Viewport Overrides hint names viewports');
  assert.equal(typeof zh[viewportOverrides.hintKey], 'string');
  // Only the two entries with no host data remain disabled placeholders.
  assert.deepEqual(
    LAYER_PREDEFINED_FILTERS.filter(entry => !entry.enabled).map(entry => entry.id),
    ['xref_overrides', 'unreconciled_new'],
  );
});

test('the secondary state group keeps the real stored-state filters without duplicating used', () => {
  assert.deepEqual(LAYER_STATE_FILTER_KEYS, ['on', 'off', 'frozen', 'locked', 'overridden']);
  assert.deepEqual(LAYER_FILTER_KEYS, [
    'all', 'non_xref', 'used', 'xref', 'viewport_overrides',
    'on', 'off', 'frozen', 'locked', 'overridden',
  ]);
  assert.equal(LAYER_STATE_FILTER_KEYS.includes('used'), false);
  assert.equal(LAYER_STATE_FILTER_KEYS.includes('all'), false);
});

test('each state filter selects exactly the stored state it names', () => {
  assert.deepEqual(filterLayersByState(ROWS, 'all').map(r => r.name), [
    '0', 'WALLS', 'OFF_LAYER', 'FROZEN_LAYER', 'LOCKED_LAYER', 'HIDDEN_BOTH',
  ]);
  assert.deepEqual(filterLayersByState(ROWS, 'non_xref').map(r => r.name), [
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

test('Xref, All non-Xref Layers and Viewport Overrides read the host flags exactly', () => {
  const rows = [
    row('0'),
    row('XREF_A', { xrefDependent: true }),
    row('XREF_VP', { xrefDependent: true, viewportOverridden: true }),
    row('VP_ONLY', { viewportOverridden: true }),
    row('LEGACY'),
  ];
  assert.deepEqual(filterLayersByState(rows, 'xref').map(r => r.name), ['XREF_A', 'XREF_VP']);
  assert.deepEqual(filterLayersByState(rows, 'non_xref').map(r => r.name), ['0', 'VP_ONLY', 'LEGACY']);
  assert.deepEqual(
    filterLayersByState(rows, 'viewport_overrides').map(r => r.name),
    ['XREF_VP', 'VP_ONLY'],
  );
  // The three predicates stay independent: an xref layer is not a viewport
  // override unless its own flag says so, and vice versa.
  assert.deepEqual(matchesLayerFilter(rows[1], 'viewport_overrides'), false);
  assert.deepEqual(matchesLayerFilter(rows[3], 'xref'), false);
  // An empty match is an honest empty list, not the whole table.
  assert.deepEqual(filterLayersByState([row('0')], 'xref'), []);
  assert.deepEqual(filterLayersByState([row('0')], 'viewport_overrides'), []);
});

test('an older host without the additive flags reads non-xref and no viewport override', () => {
  const parsed = parseLayersAnswer({
    layers: [
      { name: 'OLD_ONLY', used: true },
      { name: 'MALFORMED', xrefDependent: 'yes', viewportOverridden: 1 },
      { name: 'NEW_FLAGS', xrefDependent: true, viewportOverridden: true },
    ],
  });
  assert.deepEqual(
    parsed.layers.map(layer => [layer.name, layer.xrefDependent, layer.viewportOverridden]),
    [
      ['OLD_ONLY', false, false],
      ['MALFORMED', false, false],
      ['NEW_FLAGS', true, true],
    ],
  );
  // On a host that predates the flags, the Xref filter is empty (no row claims
  // the flag) and every row remains a non-xref layer — never inferred.
  assert.deepEqual(filterLayersByState(parsed.layers.slice(0, 2), 'xref'), []);
  assert.deepEqual(
    filterLayersByState(parsed.layers.slice(0, 2), 'non_xref').map(layer => layer.name),
    ['OLD_ONLY', 'MALFORMED'],
  );
  assert.deepEqual(filterLayersByState(parsed.layers.slice(0, 2), 'viewport_overrides'), []);
});

test('filtering is non-mutating and an unknown state keeps the whole list', () => {
  const copy = filterLayersByState(ROWS, 'all');
  assert.notEqual(copy, ROWS);
  assert.deepEqual(copy, ROWS);
  const unknown = filterLayersByState(ROWS, 'future_state');
  assert.deepEqual(unknown.map(r => r.name), ROWS.map(r => r.name));
  assert.deepEqual(filterLayersByState([], 'locked'), []);
  assert.deepEqual(filterLayersByState([], 'non_xref'), []);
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

test('the filter pane, view-filter hook and palette wire the state filter before sorting', async () => {
  const tools = await readModule('components/LayersPaletteTools.tsx');
  const pane = await readModule('components/LayersFilterPane.tsx');
  const palette = await readModule('components/LayersPalette.tsx');
  const hook = await readModule('layers/use-layer-view-filters.ts');
  assert.ok(tools.includes("t('layers.filters.toggle')"));
  assert.ok(pane.includes("t('layers.filters.title')"));
  assert.ok(pane.includes('LAYER_PREDEFINED_FILTERS.map'));
  assert.ok(pane.includes('LAYER_STATE_FILTER_KEYS.map'));
  assert.ok(pane.includes('t(entry.labelKey)'));
  assert.ok(pane.includes('layerFilterLabelKey(key)'));
  assert.ok(palette.includes('<LayersFilterPane'));
  assert.ok(palette.includes('useLayerViewFilters(state.layers, filteredRows)'));
  assert.ok(palette.includes('filter={viewFilters.stateFilter}'));
  assert.ok(palette.includes('invert={viewFilters.invertFilter}'));
  assert.ok(palette.includes('userFilterId={viewFilters.userFilterId}'));
  assert.ok(palette.includes('onUserFilter={viewFilters.selectUserFilter}'));
  assert.ok(palette.includes('setFiltersOpen(open => !open)'));
  assert.ok(palette.includes('const viewRows = viewFilters.viewRows;'));
  assert.ok(palette.includes('sortLayers(viewRows, sort)'));
  assert.ok(hook.includes('filterLayersByState(searched, stateFilter)'));
  assert.ok(hook.includes('filterLayersByUserFilter(searched, activeUserFilter)'));
  assert.ok(hook.includes('invertLayerRows(layers, matchedRows)'));
  assert.ok(hook.includes("useState<LayerFilterKey>('all')"));
  assert.ok(hook.includes('useState(false)'), 'the Invert filter checkbox starts off');
  assert.ok(hook.indexOf('filterLayersByState(searched, stateFilter)') < hook.indexOf('invertLayerRows(layers, matchedRows)'));
  assert.ok(hook.indexOf('filterLayersByUserFilter(searched, activeUserFilter)') < hook.indexOf('invertLayerRows(layers, matchedRows)'));
  assert.ok(hook.includes('setStateFilter(key);'));
  assert.ok(hook.includes('setUserFilterId(null);'), 'choosing a state filter clears the user filter');
  assert.ok(hook.includes("if (id !== null) setStateFilter('all')"), 'choosing a user filter clears the state filter');
  assert.ok(hook.includes('sharedUserFilterStore()'));
  assert.equal(hook.includes('invoke('), false);
  for (const key of LAYER_FILTER_KEYS) {
    const labelKey = layerFilterLabelKey(key);
    assert.equal(typeof zh[labelKey], 'string', `zh-CN ${labelKey}`);
    assert.equal(typeof en[labelKey], 'string', `en ${labelKey}`);
    assert.ok(zh[labelKey].trim() && en[labelKey].trim(), labelKey);
  }
  assert.equal(/[\u3400-\u9fff]/.test(await readModule('layers/layer-filter.ts')), false);
  assert.equal(/[\u3400-\u9fff]/.test(await readModule('layers/layer-user-filter.ts')), false);
  assert.equal(/[\u3400-\u9fff]/.test(hook), false);
});

test('the selected filter classifies as predefined or as this build\'s own state group', () => {
  // Exactly the five real official keys are predefined; the remaining five are
  // the state group this build adds, so the Filter List menu can name the right
  // reason for a disabled Rename/Delete/Properties.
  const predefined = LAYER_FILTER_KEYS.filter(isPredefinedFilterKey);
  assert.deepEqual(predefined, ['all', 'non_xref', 'used', 'xref', 'viewport_overrides']);
  assert.deepEqual(
    LAYER_PREDEFINED_FILTERS.filter(entry => entry.enabled).map(entry => entry.key),
    predefined,
  );
  for (const key of LAYER_STATE_FILTER_KEYS) {
    assert.equal(isPredefinedFilterKey(key), false, `${key} is a state filter, not a predefined one`);
  }
  assert.equal(isPredefinedFilterKey('xref'), true);
  assert.equal(isPredefinedFilterKey('viewport_overrides'), true);
  // `xref_overrides` is a pending predefined entry and has no runnable key.
  assert.equal(isPredefinedFilterKey('xref_overrides'), false);
  assert.equal(isPredefinedFilterKey('future_state'), false);
});
