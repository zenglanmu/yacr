// Layer Properties Manager interactions: column sorting and the row right-click
// menu. Pure model tests for `layer-sort.ts` and `layer-menu.ts`, plus source/CSS
// contracts for the palette markup (portalled `ContextMenu`, header buttons,
// `onContextMenu` plumbing) and the bilingual catalog keys. No jsdom, no window.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  compareLayers,
  isLayerSortKey,
  LAYER_SORT_KEYS,
  nextSort,
  sortActionKey,
  sortLayers,
  sortStateKey,
} from '../src/layers/layer-sort.ts';
import {
  LAYER_MENU_IDS,
  LAYER_MENU_ORDER,
  LAYER_MENU_PENDING_IDS,
  LAYER_MENU_SECTIONS,
  layerContextMenu,
  layerSelectCommand,
} from '../src/layers/layer-menu.ts';
import { readCatalog, readCss, readModule } from './helpers.ts';

/** One layer row exactly as the Rust `CadLayer` serializes it. */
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

const names = rows => rows.map(layer => layer.name);

// --- sorting -------------------------------------------------------------

test('sortLayers returns a new array, preserves host order without a sort, and never mutates', () => {
  const rows = [row('0', { current: true }), row('WALLS'), row('DIMS')];
  const copy = sortLayers(rows, null);
  assert.notEqual(copy, rows, 'a fresh array is returned');
  assert.deepEqual(names(copy), ['0', 'WALLS', 'DIMS']);
  assert.deepEqual(sortLayers(rows, undefined), rows);
  assert.deepEqual(sortLayers(null, { key: 'name', direction: 'asc' }), []);
  assert.deepEqual(sortLayers(undefined, null), []);
  // An unknown key/direction is ignored instead of throwing or inventing an order.
  assert.deepEqual(names(sortLayers(rows, { key: 'bogus', direction: 'asc' })), ['0', 'WALLS', 'DIMS']);
  assert.deepEqual(names(sortLayers(rows, { key: 'name', direction: 'sideways' })), ['0', 'WALLS', 'DIMS']);

  sortLayers(rows, { key: 'name', direction: 'desc' });
  assert.deepEqual(names(rows), ['0', 'WALLS', 'DIMS'], 'the input array is untouched');
  assert.equal(isLayerSortKey('name'), true);
  assert.equal(isLayerSortKey('plot'), true);
  assert.equal(isLayerSortKey('actions'), false);
  assert.equal(LAYER_SORT_KEYS.length, 10);
});

test('click-stepping: unsorted -> ascending -> descending -> unsorted, per column', () => {
  assert.deepEqual(nextSort(null, 'name'), { key: 'name', direction: 'asc' });
  assert.deepEqual(nextSort(undefined, 'name'), { key: 'name', direction: 'asc' });
  assert.deepEqual(nextSort({ key: 'name', direction: 'asc' }, 'name'), { key: 'name', direction: 'desc' });
  assert.equal(nextSort({ key: 'name', direction: 'desc' }, 'name'), null);
  // Pressing a different column starts that column ascending.
  assert.deepEqual(nextSort({ key: 'name', direction: 'desc' }, 'color'), { key: 'color', direction: 'asc' });

  assert.equal(sortStateKey(null, 'name'), 'layers.sort.none');
  assert.equal(sortStateKey({ key: 'name', direction: 'asc' }, 'name'), 'layers.sort.ascending');
  assert.equal(sortStateKey({ key: 'name', direction: 'desc' }, 'name'), 'layers.sort.descending');
  assert.equal(sortStateKey({ key: 'name', direction: 'asc' }, 'color'), 'layers.sort.none');
  assert.equal(sortActionKey(null, 'name'), 'layers.sort.to_ascending');
  assert.equal(sortActionKey({ key: 'name', direction: 'asc' }, 'name'), 'layers.sort.to_descending');
  assert.equal(sortActionKey({ key: 'name', direction: 'desc' }, 'name'), 'layers.sort.to_none');
  assert.equal(sortActionKey({ key: 'name', direction: 'desc' }, 'color'), 'layers.sort.to_ascending');
});

test('name sorts case-insensitively and ties keep the host order', () => {
  const rows = [row('walls'), row('DIMS'), row('alpha'), row('WALLS')];
  assert.deepEqual(names(sortLayers(rows, { key: 'name', direction: 'asc' })), ['alpha', 'DIMS', 'walls', 'WALLS']);
  const desc = sortLayers(rows, { key: 'name', direction: 'desc' });
  // `walls` and `WALLS` tie case-insensitively, so their host order is retained.
  assert.deepEqual(names(desc), ['walls', 'WALLS', 'DIMS', 'alpha']);
  assert.ok(compareLayers(row('Alpha'), row('alpha'), 'name') === 0);
  assert.ok(compareLayers(row('alpha'), row('beta'), 'name') < 0);
  assert.ok(compareLayers(row('beta'), row('alpha'), 'name', 'desc') < 0);
});

test('current/status sorts the current layer first ascending and last descending', () => {
  const rows = [row('A'), row('B', { current: true }), row('C')];
  assert.deepEqual(names(sortLayers(rows, { key: 'current', direction: 'asc' })), ['B', 'A', 'C']);
  assert.deepEqual(names(sortLayers(rows, { key: 'current', direction: 'desc' })), ['A', 'C', 'B']);
});

test('boolean columns have a sensible ascending order and reverse on descending', () => {
  // On before off.
  const visibility = [row('off', { visible: false }), row('on1'), row('on2')];
  assert.deepEqual(names(sortLayers(visibility, { key: 'visible', direction: 'asc' })), ['on1', 'on2', 'off']);
  assert.deepEqual(names(sortLayers(visibility, { key: 'visible', direction: 'desc' })), ['off', 'on1', 'on2']);
  // Thawed before frozen.
  const frozen = [row('frozen', { frozen: true }), row('thawed1'), row('thawed2')];
  assert.deepEqual(names(sortLayers(frozen, { key: 'frozen', direction: 'asc' })), ['thawed1', 'thawed2', 'frozen']);
  assert.deepEqual(names(sortLayers(frozen, { key: 'frozen', direction: 'desc' })), ['frozen', 'thawed1', 'thawed2']);
  // Unlocked before locked.
  const locked = [row('locked', { locked: true }), row('open1'), row('open2')];
  assert.deepEqual(names(sortLayers(locked, { key: 'locked', direction: 'asc' })), ['open1', 'open2', 'locked']);
  assert.deepEqual(names(sortLayers(locked, { key: 'locked', direction: 'desc' })), ['locked', 'open1', 'open2']);
  // Plottable before no-plot.
  const plot = [row('noplot', { plottable: false }), row('plot1'), row('plot2')];
  assert.deepEqual(names(sortLayers(plot, { key: 'plot', direction: 'asc' })), ['plot1', 'plot2', 'noplot']);
  assert.deepEqual(names(sortLayers(plot, { key: 'plot', direction: 'desc' })), ['noplot', 'plot1', 'plot2']);
});

test('color sorts by ACI index, then rgb, with a missing color last ascending', () => {
  const rows = [
    row('true-red', { color: { aci: null, rgb: '#ff0000' } }),
    row('aci7', { color: { aci: 7, rgb: '#ffffff' } }),
    row('aci1', { color: { aci: 1, rgb: '#ff0000' } }),
    row('missing', { color: { aci: null, rgb: '' } }),
    row('true-blue', { color: { aci: null, rgb: '#0000ff' } }),
  ];
  assert.deepEqual(names(sortLayers(rows, { key: 'color', direction: 'asc' })), [
    'aci1', 'aci7', 'true-blue', 'true-red', 'missing',
  ]);
  assert.deepEqual(names(sortLayers(rows, { key: 'color', direction: 'desc' })), [
    'missing', 'true-red', 'true-blue', 'aci7', 'aci1',
  ]);
});

test('string attributes sort case-insensitively with empty values always last', () => {
  const rows = [
    row('empty', { linetype: '', lineweight: '', transparency: '' }),
    row('dashed', { linetype: 'DASHED', lineweight: '50', transparency: '40' }),
    row('continuous', { linetype: 'continuous', lineweight: '35', transparency: '0' }),
  ];
  assert.deepEqual(names(sortLayers(rows, { key: 'linetype', direction: 'asc' })), ['continuous', 'dashed', 'empty']);
  assert.deepEqual(names(sortLayers(rows, { key: 'linetype', direction: 'desc' })), ['dashed', 'continuous', 'empty']);
  assert.deepEqual(names(sortLayers(rows, { key: 'lineweight', direction: 'asc' })), ['continuous', 'dashed', 'empty']);
  assert.deepEqual(names(sortLayers(rows, { key: 'lineweight', direction: 'desc' })), ['dashed', 'continuous', 'empty']);
  assert.deepEqual(names(sortLayers(rows, { key: 'transparency', direction: 'asc' })), ['continuous', 'dashed', 'empty']);
  assert.deepEqual(names(sortLayers(rows, { key: 'transparency', direction: 'desc' })), ['dashed', 'continuous', 'empty']);
});

// --- context menu model --------------------------------------------------

test('layerContextMenu: official 24 items, stable sections and local-only commands', () => {
  const model = layerContextMenu(row('WALLS'));
  assert.deepEqual(model.sections.map(section => section.id), [...LAYER_MENU_SECTIONS]);
  const items = model.sections.flatMap(section => section.items);
  assert.equal(items.length, 24);
  assert.deepEqual(items.map(item => item.id), [...LAYER_MENU_ORDER]);
  assert.ok(items.every(item => item.command === null), 'layer items are local, not routed commands');
  // A plain row enables the real actions and disables every pending one. The
  // three per-viewport actions are real but unavailable without a live paper
  // viewport, so they carry the exact no-document reason instead of a pending id.
  const pendingIds = new Set([...LAYER_MENU_PENDING_IDS]);
  const vpIds = new Set([
    'layer.remove_viewport_overrides', 'layer.vp_freeze_layer', 'layer.vp_thaw_layer_in_all_viewports',
  ]);
  for (const item of items) {
    if (pendingIds.has(item.id)) {
      assert.equal(item.enabled, false, `${item.id} is pending`);
      assert.equal(typeof item.pendingKey, 'string', `${item.id} names its refusal`);
    } else if (vpIds.has(item.id)) {
      assert.equal(item.enabled, false, `${item.id} needs a paper viewport`);
      assert.equal(item.pendingKey, 'layers.menu.vp_unavailable.no_document');
    } else {
      assert.equal(item.pendingKey, undefined, `${item.id} carries no pending refusal`);
    }
  }
  assert.deepEqual([...pendingIds], [
    'layer.show_filters_in_layer_list', 'layer.change_description', 'layer.remove_from_group_filter',
    'layer.reset_xref_layer_properties', 'layer.reconcile_layer',
    'layer.new_layer_frozen_in_all_viewports', 'layer.isolate_selected_layers',
    'layer.merge_selected_layers_to',
  ]);
  assert.equal(LAYER_MENU_IDS.showFilterTree, 'layer.show_filter_tree');
  assert.equal(LAYER_MENU_IDS.restoreLayerState, 'layer.restore_layer_state');
});

test('layerContextMenu: state checks, layer 0, busy writes and local actions', () => {
  const currentRow = row('DIMS', { current: true });
  const byId = Object.fromEntries(
    layerContextMenu(currentRow).sections.flatMap(section => section.items).map(item => [item.id, item]),
  );
  assert.equal(byId['layer.set_current'].enabled, false, 'the current layer cannot be set current again');
  assert.equal(byId['layer.delete_layer'].enabled, true, 'a non-default layer may be deleted');
  assert.equal(byId['layer.show_filter_tree'].checked, false);
  assert.equal(byId['layer.invert_layer_filter'].checked, false);

  const defaultLayer = layerContextMenu(row('0')).sections.flatMap(section => section.items);
  assert.equal(defaultLayer.find(item => item.id === 'layer.delete_layer').enabled, false, 'layer 0 is never offered for deletion');

  const idleItems = Object.fromEntries(
    layerContextMenu(row('WALLS')).sections.flatMap(section => section.items).map(item => [item.id, item]),
  );
  const busyItems = layerContextMenu(row('WALLS'), { busy: true }).sections.flatMap(section => section.items);
  for (const item of busyItems) {
    if (item.id === 'layer.set_current' || item.id === 'layer.new_layer'
      || item.id === 'layer.rename_layer' || item.id === 'layer.delete_layer') {
      assert.equal(item.enabled, false, `${item.id} writes and is disabled while busy`);
    } else if (item.pendingKey === undefined) {
      assert.equal(item.enabled, idleItems[item.id].enabled, `${item.id} is a local view action: busy does not disable it`);
    }
  }
  const toggled = Object.fromEntries(
    layerContextMenu(row('WALLS'), { filtersOpen: true, invertFilter: true })
      .sections.flatMap(section => section.items).map(item => [item.id, item]),
  );
  assert.equal(toggled['layer.show_filter_tree'].checked, true);
  assert.equal(toggled['layer.invert_layer_filter'].checked, true);
});

// --- markup / CSS / catalog contracts ------------------------------------

test('the palette portals the shared ContextMenu and wires the row context-menu events', async () => {
  const palette = await readModule('components/LayersPalette.tsx');
  const rowItem = await readModule('components/LayerRowItem.tsx');
  assert.ok(palette.includes("import { createPortal } from 'react-dom';"));
  assert.ok(palette.includes("import { ContextMenu } from './ContextMenu.tsx';"));
  assert.ok(palette.includes('createPortal('), 'the menu is portalled');
  assert.ok(palette.includes('document.body'), 'out of the clipping palette window');
  assert.ok(palette.includes('layerContextMenu(menuLayer, {'), 'the pure model builds the menu from the palette state');
  assert.ok(palette.includes('filtersOpen,'));
  assert.ok(palette.includes('invertFilter: viewFilters.invertFilter,'));
  assert.ok(palette.includes('selected: rowSelection.selected,'));
  assert.ok(palette.includes('onRun={item => runLayerMenu(item, menuLayer)}'));
  assert.ok(palette.includes('runLayerMenuAction(item.id, layer, {'));
  assert.ok(palette.includes('vp: vpActions.context,'));
  assert.ok(palette.includes('...vpActions.actions,'));
  assert.ok(palette.includes('{vpActions.dialog}'));
  assert.ok(palette.includes('onDismiss={options => dismissLayerMenu(options.restoreFocus === true)}'));
  // Real actions map to the existing handlers; pending ids dispatch nothing.
  for (const handler of [
    'setCurrent: makeCurrent', 'newLayer: openCreate', 'rename: openRename', 'delete: openDelete',
    'toggleFilters: () => setFiltersOpen(open => !open)',
    'toggleInvertFilter: () => viewFilters.setInvertFilter(value => !value)',
    'openLayerStates: () => setStatesOpen(true)',
    'selectAll: rowSelection.selectAllRows', 'clearAll: rowSelection.clearSelection',
  ]) {
    assert.ok(palette.includes(handler), `the menu runs ${handler}`);
  }
  assert.ok(palette.includes('setLayerMenu(null)'), 'running an item closes the menu first');
  assert.ok(palette.includes('eyeRefs.current[index]'), 'keyboard dismissal restores focus to the row');
  assert.ok(palette.includes('onOpenContextMenu={openLayerMenu}'));
  assert.ok(palette.includes('rows.some(layer => layer.name === layerMenu.layer)'), 'a vanished row closes the menu');
  assert.ok(palette.includes('form !== null || controlsBusy'), 'a form or busy panel closes the menu');

  assert.ok(rowItem.includes('onContextMenu={event => {'));
  assert.ok(rowItem.includes('event.preventDefault();'));
  assert.ok(rowItem.includes('onOpenContextMenu(layer, event.clientX, event.clientY)'));
  assert.ok(rowItem.includes("event.key === 'ContextMenu'"));
  assert.ok(rowItem.includes("event.shiftKey && event.key === 'F10'"));
  assert.ok(rowItem.includes('getBoundingClientRect()'), 'keyboard opens near the row box');
  assert.ok(rowItem.includes('onOpenContextMenu(layer, rect.left + 12, rect.bottom)'));
});

test('the header band renders buttons and the sorting helper stays local and pure', async () => {
  const palette = await readModule('components/LayersPalette.tsx');
  const sort = await readModule('layers/layer-sort.ts');
  const viewFilterHook = await readModule('layers/use-layer-view-filters.ts');
  assert.ok(viewFilterHook.includes('filterLayersByState(searched, stateFilter)'), 'the state filter runs on the search result');
  assert.ok(viewFilterHook.includes('invertLayerRows(layers, matchedRows)'), 'the invert toggle complements the filtered view');
  assert.ok(palette.includes('useLayerViewFilters(state.layers, filteredRows)'), 'the palette uses the shared view-filter hook');
  assert.ok(palette.includes('sortLayers(viewRows, sort)'), 'sorting runs after search + state filter + invert');
  assert.ok(palette.includes('nextSort(current, key)'));
  assert.ok(palette.includes('const [sort, setSort] = useState<LayerSort | null>(null);'));
  assert.ok(palette.includes('<span className="layers__column layers__column--actions" />'));
  assert.ok(palette.includes('sortCellClass(key, column.sortKey)'), 'each header cell keeps its column modifier and sort key');
  assert.ok(palette.includes('sortButton(column.sortKey, columnLabel(key))'), 'each header button sorts the mapped column');
  assert.ok(palette.includes("case 'status': return t('layers.column.status');"), 'status sorts by current/status');
  assert.ok(palette.includes("case 'name': return t('layers.column.name');"), 'the name label comes from the catalog');
  assert.ok(palette.includes('{visibleColumns.map(key => {'), 'the header band renders in the custom column order');
  assert.equal(palette.includes('aria-hidden="true">\n'), false, 'the band is not hidden');
  assert.ok(palette.includes('className="layers__columns"'));
  assert.ok(palette.includes("title={t('layers.sort.hint')}"), 'the band keeps its sort hint title');
  // The helper never imports the host or the store: sorting is a local view.
  assert.equal(sort.includes("from '../host/invoke.ts'"), false);
  assert.equal(sort.includes('store.'), false);
  assert.equal(sort.includes('invoke('), false);
  const menu = await readModule('layers/layer-menu.ts');
  assert.equal(menu.includes('invoke'), false);
  assert.equal(menu.includes('onClick'), false, 'the model holds no callbacks');
  assert.ok(menu.includes("command: null"));
  assert.equal(menu.includes('cad_set_layer'), false, 'the menu never invents a host write');
});

test('the sorting and menu styles reuse the chrome tokens without fixed positioning', async () => {
  const css = await readCss();
  const start = css.indexOf('/* Layers palette');
  const end = css.indexOf('/* Navigation dock');
  const block = css.slice(start, end);
  for (const selector of [
    '.layers__column--sortable',
    '.layers__sort',
    '.layers__sort:hover',
    '.layers__sort:focus-visible',
    '.layers__sort.is-active',
    '.layers__sort-label',
    '.layers__sort-caret',
  ]) {
    assert.ok(block.includes(selector), `layers-palette.css styles ${selector}`);
  }
  assert.ok(block.includes('position: sticky'), 'the column band stays sticky');
  assert.ok(block.includes('var(--focus)'), 'focus ring uses the chrome focus token');
  assert.ok(block.includes('var(--hover)'), 'hover uses the chrome hover token');
  assert.ok(block.includes('var(--accent-text)'), 'active sort uses the accent text token');
  assert.equal(block.includes('position: fixed'), false, 'the portal owns fixed placement');
  assert.equal(block.includes('pointer-events'), false);
});

test('sorting and menu copy exists in both catalogs, with matching placeholders and no CJK source', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'layers.sort.ascending', 'layers.sort.descending', 'layers.sort.none',
    'layers.sort.to_ascending', 'layers.sort.to_descending', 'layers.sort.to_none',
    'layers.sort.hint', 'layers.sort.aria',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim(), `zh-CN ${key} is not blank`);
    assert.ok(en[key].trim(), `en ${key} is not blank`);
    const placeholders = source => [...String(source).matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
      .map(match => match[1]).sort();
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders`);
  }
  assert.deepEqual(
    [...String(zh['layers.sort.aria']).matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort(),
    ['action', 'column', 'state'],
  );
  for (const name of ['components/LayersPalette.tsx', 'components/LayerRowItem.tsx', 'layers/layer-sort.ts', 'layers/layer-menu.ts']) {
    const source = await readModule(name);
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, `${name}: no hardcoded CJK`);
  }
});

test('layerSelectCommand quotes spaced names and refuses quotes/control characters', () => {
  assert.equal(layerSelectCommand('0'), 'QSELECT LAYER = 0');
  assert.equal(layerSelectCommand(' hatch '), 'QSELECT LAYER = hatch');
  assert.equal(layerSelectCommand('hatch border'), 'QSELECT LAYER = "hatch border"');
  assert.equal(layerSelectCommand(''), null);
  assert.equal(layerSelectCommand('   '), null);
  assert.equal(layerSelectCommand('a"b'), null);
  assert.equal(layerSelectCommand('a\nb'), null);
  const quoted = layerContextMenu(row('hatch "quoted"')).sections.flatMap(section => section.items);
  assert.equal(quoted.find(item => item.id === LAYER_MENU_IDS.selectAll).enabled, true,
    'Select All is the local row-selection action, not a QSELECT line');
});
