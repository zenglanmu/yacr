// The Layer Properties Manager row shortcut menu aligned with AutoCAD 2024's
// official "Layer List Shortcut Menu": 24 items in official order, real actions
// wired to the palette's existing handlers/local view state, and honest
// pendingKey refusals for everything this build does not model. Also covers the
// local row multi-selection the Select All family operates on.
//
// Pure model/dispatch/selection tests plus source and catalog contracts; no
// jsdom, no window.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  LAYER_MENU_IDS,
  LAYER_MENU_ORDER,
  LAYER_MENU_PENDING_IDS,
  LAYER_MENU_SECTIONS,
  layerContextMenu,
  runLayerMenuAction,
} from '../src/layers/layer-menu.ts';
import {
  clearLayerSelection,
  clickLayerSelection,
  invertLayerSelection,
  pruneLayerSelection,
  sameLayerNameSet,
  selectAllButCurrentLayers,
  selectAllLayers,
} from '../src/layers/layer-row-selection.ts';
import { readCatalog, readCss, readModule } from './helpers.ts';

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

const rows = () => [
  row('0', { current: true }),
  row('WALLS'),
  row('DIMS'),
  row('TEXT'),
];

/** The live facts of an active paper layout with two viewports and CVPORT 2. */
const PAPER_VP = {
  documentOpen: true,
  activeSpace: { kind: 'paper', id: 1 },
  layoutViewportCount: 2,
  liveViewport: true,
  cvportIndex: 1,
};

/** The official 24 entries, in order: id, label key, official English label. */
const OFFICIAL = [
  ['layer.show_filter_tree', 'layers.menu.show_filter_tree', 'Show Filter Tree', 'real'],
  ['layer.show_filters_in_layer_list', 'layers.menu.show_filters_in_layer_list', 'Show Filters in Layer List', 'pending'],
  ['layer.set_current', 'layers.menu.set_current', 'Set Current', 'real'],
  ['layer.new_layer', 'layers.menu.new_layer', 'New Layer', 'real'],
  ['layer.rename_layer', 'layers.menu.rename_layer', 'Rename Layer', 'real'],
  ['layer.delete_layer', 'layers.menu.delete_layer', 'Delete Layer', 'real'],
  ['layer.change_description', 'layers.menu.change_description', 'Change Description', 'pending'],
  ['layer.remove_from_group_filter', 'layers.menu.remove_from_group_filter', 'Remove from Group Filter', 'pending'],
  ['layer.reset_xref_layer_properties', 'layers.menu.reset_xref_layer_properties', 'Reset Xref Layer Properties for', 'pending'],
  ['layer.reconcile_layer', 'layers.menu.reconcile_layer', 'Reconcile Layer', 'pending'],
  ['layer.remove_viewport_overrides', 'layers.menu.remove_viewport_overrides', 'Remove Viewport Overrides For', 'vp'],
  ['layer.new_layer_frozen_in_all_viewports', 'layers.menu.new_layer_frozen_in_all_viewports', 'New Layer Frozen in All Viewports', 'pending'],
  ['layer.vp_freeze_layer', 'layers.menu.vp_freeze_layer', 'VP Freeze Layer', 'vp'],
  ['layer.vp_thaw_layer_in_all_viewports', 'layers.menu.vp_thaw_layer_in_all_viewports', 'VP Thaw Layer in All Viewports', 'vp'],
  ['layer.isolate_selected_layers', 'layers.menu.isolate_selected_layers', 'Isolate Selected Layers', 'pending'],
  ['layer.merge_selected_layers_to', 'layers.menu.merge_selected_layers_to', 'Merge Selected Layer(s) To', 'pending'],
  ['layer.select_all', 'layers.menu.select_all', 'Select All', 'real'],
  ['layer.clear_all', 'layers.menu.clear_all', 'Clear All', 'real'],
  ['layer.select_all_but_current', 'layers.menu.select_all_but_current', 'Select All But Current', 'real'],
  ['layer.invert_selection', 'layers.menu.invert_selection', 'Invert Selection', 'real'],
  ['layer.invert_layer_filter', 'layers.menu.invert_layer_filter', 'Invert Layer Filter', 'real'],
  ['layer.layer_filters', 'layers.menu.layer_filters', 'Layer Filters', 'real'],
  ['layer.save_layer_states', 'layers.menu.save_layer_states', 'Save Layer States', 'real'],
  ['layer.restore_layer_state', 'layers.menu.restore_layer_state', 'Restore Layer State', 'real'],
];

const flat = menu => menu.sections.flatMap(section => section.items);
const byId = menu => Object.fromEntries(flat(menu).map(item => [item.id, item]));

test('the menu has the official 24 items in exact order with official English labels', async () => {
  assert.equal(OFFICIAL.length, 24);
  assert.deepEqual([...LAYER_MENU_ORDER], OFFICIAL.map(entry => entry[0]));
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  const menu = layerContextMenu(row('WALLS'), { rows: rows() });
  const items = flat(menu);
  assert.equal(items.length, 24);
  assert.deepEqual(items.map(item => item.id), OFFICIAL.map(entry => entry[0]));
  assert.deepEqual(items.map(item => item.key), OFFICIAL.map(entry => entry[1]));
  for (const [id, key, label] of OFFICIAL) {
    assert.equal(en[key], label, `official English label for ${id}`);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is not blank`);
  }
  assert.deepEqual(menu.sections.map(section => section.id), [...LAYER_MENU_SECTIONS]);
  assert.ok(items.every(item => item.command === null), 'layer menu items are local, not routed commands');
});

test('pending items are disabled with a resolvable refusal sentence and never run', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  const menu = layerContextMenu(row('WALLS'), { rows: rows() });
  const map = byId(menu);
  const pendingIds = OFFLINE_PENDING();
  assert.deepEqual([...LAYER_MENU_PENDING_IDS], pendingIds);
  for (const [id, , , kind] of OFFICIAL) {
    const item = map[id];
    if (kind === 'pending') {
      assert.equal(item.enabled, false, `${id} is disabled`);
      assert.equal(typeof item.pendingKey, 'string', `${id} carries pendingKey`);
      assert.notEqual(item.pendingKey, item.key, `${id} names a refusal, not its label`);
      assert.equal(typeof en[item.pendingKey], 'string', `en ${item.pendingKey}`);
      assert.equal(typeof zh[item.pendingKey], 'string', `zh-CN ${item.pendingKey}`);
      assert.ok(en[item.pendingKey].trim().length > 0, `en ${item.pendingKey} is not blank`);
      assert.ok(zh[item.pendingKey].trim().length > 0, `zh-CN ${item.pendingKey} is not blank`);
      assert.match(en[item.pendingKey], /not available|not modeled|not implemented/i);
    } else if (kind === 'vp') {
      // The per-viewport row actions are real, but without a document/model
      // context they disable with the exact availability sentence; the paper
      // context below enables them without any refusal key.
      assert.equal(item.enabled, false, `${id} is unavailable without a paper viewport`);
      assert.equal(item.pendingKey, 'layers.menu.vp_unavailable.no_document');
      assert.equal(typeof en[item.pendingKey], 'string', `en ${item.pendingKey}`);
      assert.equal(typeof zh[item.pendingKey], 'string', `zh-CN ${item.pendingKey}`);
      assert.match(en[item.pendingKey], /not available/i);
    } else {
      assert.equal(item.pendingKey, undefined, `${id} is real and carries no refusal`);
    }
  }
  const paper = byId(layerContextMenu(row('WALLS'), { rows: rows(), vp: PAPER_VP }));
  for (const id of ['layer.remove_viewport_overrides', 'layer.vp_freeze_layer', 'layer.vp_thaw_layer_in_all_viewports']) {
    assert.equal(paper[id].enabled, true, `${id} is real with a live paper viewport`);
    assert.equal(paper[id].pendingKey, undefined, `${id} carries no refusal when available`);
  }
});

function OFFLINE_PENDING() {
  return OFFICIAL.filter(entry => entry[3] === 'pending').map(entry => entry[0]);
}

test('real items follow row/state/selection facts; busy only disables writes', () => {
  const currentRows = rows();
  const currentRow = currentRows[0];
  const idle = byId(layerContextMenu(currentRow, { rows: currentRows }));
  assert.equal(idle['layer.show_filter_tree'].checked, false);
  assert.equal(idle['layer.invert_layer_filter'].checked, false);
  assert.equal(idle['layer.set_current'].enabled, false, 'the current layer is not set current again');
  assert.equal(idle['layer.delete_layer'].enabled, false, 'default layer 0 is not deletable');
  assert.equal(idle['layer.new_layer'].enabled, true);
  assert.equal(idle['layer.rename_layer'].enabled, true);

  const walls = currentRows[1];
  const wallMenu = byId(layerContextMenu(walls, {
    rows: currentRows,
    filtersOpen: true,
    invertFilter: true,
  }));
  assert.equal(wallMenu['layer.show_filter_tree'].checked, true);
  assert.equal(wallMenu['layer.invert_layer_filter'].checked, true);
  assert.equal(wallMenu['layer.set_current'].enabled, true);
  assert.equal(wallMenu['layer.delete_layer'].enabled, true);
  const paperMenu = byId(layerContextMenu(walls, { rows: currentRows, vp: PAPER_VP }));
  for (const id of ['layer.remove_viewport_overrides', 'layer.vp_freeze_layer', 'layer.vp_thaw_layer_in_all_viewports']) {
    assert.equal(paperMenu[id].enabled, true, `${id} is a real write with a live paper viewport`);
    assert.equal(paperMenu[id].pendingKey, undefined);
  }
  const paperBusy = byId(layerContextMenu(walls, { rows: currentRows, vp: PAPER_VP, busy: true }));
  for (const id of ['layer.remove_viewport_overrides', 'layer.vp_freeze_layer', 'layer.vp_thaw_layer_in_all_viewports']) {
    assert.equal(paperBusy[id].enabled, false, `${id} disabled while busy`);
    assert.equal(paperBusy[id].pendingKey, undefined, `${id} busy is not a pending refusal`);
  }

  // Select All family reflects what it would change in the current selection.
  const empty = byId(layerContextMenu(walls, { rows: currentRows, selected: new Set() }));
  assert.equal(empty['layer.select_all'].enabled, true);
  assert.equal(empty['layer.clear_all'].enabled, false);
  assert.equal(empty['layer.select_all_but_current'].enabled, true);
  assert.equal(empty['layer.invert_selection'].enabled, true);
  const all = byId(layerContextMenu(walls, { rows: currentRows, selected: selectAllLayers(currentRows) }));
  assert.equal(all['layer.select_all'].enabled, false);
  assert.equal(all['layer.clear_all'].enabled, true);
  assert.equal(all['layer.select_all_but_current'].enabled, true);
  assert.equal(all['layer.invert_selection'].enabled, true);
  const allButCurrent = selectAllButCurrentLayers(currentRows);
  const butCurrent = byId(layerContextMenu(walls, { rows: currentRows, selected: allButCurrent }));
  assert.equal(butCurrent['layer.select_all_but_current'].enabled, false);
  assert.equal(butCurrent['layer.clear_all'].enabled, true);
  assert.equal(butCurrent['layer.select_all'].enabled, true);
  // Only the current layer displayed: Select All But Current has nothing to do.
  const onlyCurrent = byId(layerContextMenu(currentRow, { rows: [currentRow] }));
  assert.equal(onlyCurrent['layer.select_all_but_current'].enabled, false);
  assert.equal(onlyCurrent['layer.select_all'].enabled, true);

  // Busy: write/open-form entries disabled; local view entries stay available.
  const busy = byId(layerContextMenu(walls, { rows: currentRows, busy: true, selected: new Set(['WALLS']) }));
  for (const id of ['layer.set_current', 'layer.new_layer', 'layer.rename_layer', 'layer.delete_layer']) {
    assert.equal(busy[id].enabled, false, `${id} disabled while busy`);
  }
  for (const item of flat(layerContextMenu(walls, { rows: currentRows, busy: true, selected: new Set(['WALLS']) }))) {
    if (item.pendingKey === undefined && !['layer.set_current', 'layer.new_layer', 'layer.rename_layer', 'layer.delete_layer'].includes(item.id)) {
      assert.equal(item.enabled, true, `${item.id} is local and enabled while busy`);
    }
  }
  // A table that cannot create (no ready layer table) disables New Layer.
  assert.equal(byId(layerContextMenu(walls, { rows: currentRows, canCreate: false }))['layer.new_layer'].enabled, false);
});

test('runLayerMenuAction dispatches every real id and nothing for pending/unknown ids', () => {
  const calls = [];
  const actions = {
    setCurrent: layer => calls.push(['setCurrent', layer.name]),
    newLayer: () => calls.push(['newLayer']),
    rename: layer => calls.push(['rename', layer.name]),
    delete: layer => calls.push(['delete', layer.name]),
    toggleFilters: () => calls.push(['toggleFilters']),
    openFilters: () => calls.push(['openFilters']),
    toggleInvertFilter: () => calls.push(['toggleInvertFilter']),
    selectAll: () => calls.push(['selectAll']),
    clearAll: () => calls.push(['clearAll']),
    selectAllButCurrent: () => calls.push(['selectAllButCurrent']),
    invertSelection: () => calls.push(['invertSelection']),
    openLayerStates: () => calls.push(['openLayerStates']),
    vpFreeze: layer => calls.push(['vpFreeze', layer.name]),
    vpThawAll: layer => calls.push(['vpThawAll', layer.name]),
    removeViewportOverrides: layer => calls.push(['removeViewportOverrides', layer.name]),
  };
  const target = row('WALLS');
  const expected = {
    'layer.show_filter_tree': ['toggleFilters'],
    'layer.set_current': ['setCurrent', 'WALLS'],
    'layer.new_layer': ['newLayer'],
    'layer.rename_layer': ['rename', 'WALLS'],
    'layer.delete_layer': ['delete', 'WALLS'],
    'layer.select_all': ['selectAll'],
    'layer.clear_all': ['clearAll'],
    'layer.select_all_but_current': ['selectAllButCurrent'],
    'layer.invert_selection': ['invertSelection'],
    'layer.invert_layer_filter': ['toggleInvertFilter'],
    'layer.layer_filters': ['openFilters'],
    'layer.save_layer_states': ['openLayerStates'],
    'layer.restore_layer_state': ['openLayerStates'],
    'layer.vp_freeze_layer': ['vpFreeze', 'WALLS'],
    'layer.vp_thaw_layer_in_all_viewports': ['vpThawAll', 'WALLS'],
    'layer.remove_viewport_overrides': ['removeViewportOverrides', 'WALLS'],
  };
  for (const [id, call] of Object.entries(expected)) {
    calls.length = 0;
    assert.equal(runLayerMenuAction(id, target, actions), true, `${id} runs`);
    assert.deepEqual(calls, [call], `${id} routes to its handler`);
  }
  for (const [id, , , kind] of OFFICIAL) {
    if (kind !== 'pending') continue;
    calls.length = 0;
    assert.equal(runLayerMenuAction(id, target, actions), false, `${id} is pending`);
    assert.deepEqual(calls, [], `${id} dispatches nothing`);
  }
  calls.length = 0;
  assert.equal(runLayerMenuAction('layer.unknown', target, actions), false);
  assert.deepEqual(calls, []);
  // The three per-viewport callbacks are optional: a dispatcher without them
  // reports `false` instead of claiming the action ran.
  for (const id of ['layer.vp_freeze_layer', 'layer.vp_thaw_layer_in_all_viewports', 'layer.remove_viewport_overrides']) {
    assert.equal(runLayerMenuAction(id, target, {
      setCurrent: () => {},
      newLayer: () => {},
      rename: () => {},
      delete: () => {},
      toggleFilters: () => {},
      openFilters: () => {},
      toggleInvertFilter: () => {},
      selectAll: () => {},
      clearAll: () => {},
      selectAllButCurrent: () => {},
      invertSelection: () => {},
      openLayerStates: () => {},
    }), false, `${id} without a callback dispatches nothing`);
  }
});

test('row selection helpers: click/Ctrl/Shift, Select All family and pruning', () => {
  const list = rows();
  const state = { selected: new Set(), anchor: null };
  const first = clickLayerSelection(list, state, 'WALLS');
  assert.deepEqual([...first.selected], ['WALLS']);
  assert.equal(first.anchor, 'WALLS');
  // Ctrl toggles and moves the anchor.
  const toggledOn = clickLayerSelection(list, first, 'DIMS', { toggle: true });
  assert.deepEqual([...toggledOn.selected].sort(), ['DIMS', 'WALLS']);
  assert.equal(toggledOn.anchor, 'DIMS');
  const toggledOff = clickLayerSelection(list, toggledOn, 'WALLS', { toggle: true });
  assert.deepEqual([...toggledOff.selected], ['DIMS']);
  // Shift selects the range from the anchor to the pressed row.
  const anchorWalls = { selected: new Set(['WALLS']), anchor: 'WALLS' };
  const range = clickLayerSelection(list, anchorWalls, 'TEXT', { range: true });
  assert.deepEqual([...range.selected], ['WALLS', 'DIMS', 'TEXT']);
  assert.equal(range.anchor, 'WALLS');
  const reverse = clickLayerSelection(list, { selected: new Set(['TEXT']), anchor: 'TEXT' }, 'WALLS', { range: true });
  assert.deepEqual([...reverse.selected], ['WALLS', 'DIMS', 'TEXT']);
  // Ctrl+Shift adds the range to the existing selection.
  const additive = clickLayerSelection(list, { selected: new Set(['0']), anchor: 'WALLS' }, 'DIMS', { range: true, toggle: true });
  assert.deepEqual([...additive.selected].sort(), ['0', 'DIMS', 'WALLS']);
  // A missing row changes nothing.
  const missing = clickLayerSelection(list, first, 'NOPE');
  assert.deepEqual([...missing.selected], ['WALLS']);
  assert.equal(missing.anchor, 'WALLS');

  assert.deepEqual([...selectAllLayers(list)], ['0', 'WALLS', 'DIMS', 'TEXT']);
  assert.deepEqual([...selectAllButCurrentLayers(list)], ['WALLS', 'DIMS', 'TEXT']);
  assert.deepEqual([...invertLayerSelection(list, new Set(['WALLS', 'TEXT']))].sort(), ['0', 'DIMS']);
  assert.deepEqual([...clearLayerSelection()], []);
  assert.deepEqual([...pruneLayerSelection(new Set(['WALLS', 'GONE']), ['0', 'WALLS'])], ['WALLS']);
  assert.equal(sameLayerNameSet(new Set(['WALLS']), new Set(['WALLS'])), true);
  assert.equal(sameLayerNameSet(new Set(['WALLS']), new Set(['DIMS'])), false);
  assert.equal(sameLayerNameSet(new Set(['WALLS', 'DIMS']), new Set(['WALLS'])), false);
});

test('the palette, row, menu and menu model wire the real actions and pending refusals', async () => {
  const palette = await readModule('components/LayersPalette.tsx');
  const rowItem = await readModule('components/LayerRowItem.tsx');
  const menu = await readModule('layers/layer-menu.ts');
  const selection = await readModule('layers/layer-row-selection.ts');
  const hook = await readModule('layers/use-layer-row-selection.ts');
  const vpActionsHook = await readModule('layers/use-layer-vp-actions.ts');
  const contextMenu = await readModule('components/ContextMenu.tsx');
  const contextModel = await readModule('commands/context-menu.ts');
  const css = await readModule('layers-palette.css');

  // PendingKey is part of the shared model and rendered as the disabled title.
  assert.ok(contextModel.includes('readonly pendingKey?: string;'));
  assert.ok(contextMenu.includes('const pending = item.pendingKey ? t(item.pendingKey) : undefined;'));
  assert.ok(contextMenu.includes('title={pending}'));
  assert.ok(contextMenu.includes('data-pending-key={item.pendingKey}'));

  // The palette passes its real state into the pure model and dispatches.
  assert.ok(palette.includes('useLayerRowSelection(state.layers, rows, shell.documentLabel ?? null)'));
  assert.ok(palette.includes('layerContextMenu(menuLayer, {'));
  for (const field of ['busy: controlsBusy,', 'filtersOpen,', 'invertFilter: viewFilters.invertFilter,', 'selected: rowSelection.selected,', 'rows,', 'canCreate,', 'vp: vpActions.context,']) {
    assert.ok(palette.includes(field), `model reads ${field}`);
  }
  assert.ok(palette.includes('runLayerMenuAction(item.id, layer, {'));
  assert.ok(palette.includes('useLayerVpActions(store)'), 'the palette builds the VP action hook');
  assert.ok(palette.includes('...vpActions.actions,'), 'the palette spreads the three VP dispatcher callbacks');
  assert.ok(palette.includes('{vpActions.dialog}'), 'the palette renders the scope confirmation once');
  for (const wiring of [
    "vpFreeze: layer => run(layer, 'freeze')",
    "vpThawAll: layer => run(layer, 'thaw_all')",
    'removeViewportOverrides: layer => {',
    'void store.freezeInViewport(layer.name, latest.cvportIndex)',
    'void store.thawInViewports(layer.name, latest.layoutViewportCount)',
    'void store.removeViewportOverrides(',
  ]) {
    assert.ok(vpActionsHook.includes(wiring), `the VP action hook wires ${wiring}`);
  }
  for (const action of [
    'setCurrent: makeCurrent', 'newLayer: openCreate', 'rename: openRename', 'delete: openDelete',
    'toggleFilters: () => setFiltersOpen(open => !open)',
    'openFilters: focusFilterList',
    'toggleInvertFilter: () => viewFilters.setInvertFilter(value => !value)',
    'selectAll: rowSelection.selectAllRows',
    'clearAll: rowSelection.clearSelection',
    'selectAllButCurrent: rowSelection.selectAllButCurrentRows',
    'invertSelection: rowSelection.invertRowSelection',
    'openLayerStates: () => setStatesOpen(true)',
  ]) {
    assert.ok(palette.includes(action), `palette wires ${action}`);
  }
  assert.ok(palette.includes("setStatesOpen(true)"), 'Save/Restore Layer States open the existing dialog');
  assert.ok(palette.includes('<LayerStatesDialog'), 'the Layer States dialog is the same existing dialog');
  assert.ok(palette.includes("paletteRef.current?.querySelector<HTMLButtonElement>('.layers__filter-item.is-active')?.focus?.()"),
    'Layer Filters opens and focuses the Filters pane');
  assert.ok(palette.includes("if (!rowSelection.selected.has(layer.name)) rowSelection.setSelection([layer.name]);"));
  assert.ok(palette.includes('rowSelection.clearSelection()'), 'Escape/blank click clears the selection');
  assert.ok(palette.includes('selected={rowSelection.selected.has(layer.name)}'));
  assert.ok(palette.includes('onSelect={rowSelection.selectRow}'));
  assert.ok(palette.includes('<section ref={paletteRef}'));
  assert.ok(palette.includes('onClick={event => {'), 'blank-area click clears the selection');
  // No new invoke or layer-table write path appears in the menu lane.
  for (const source of [palette, menu, selection, hook, vpActionsHook]) {
    assert.equal(source.includes('invoke('), false, 'no invoke in the layer menu lane');
    assert.equal(source.includes('@tauri-apps/api'), false, 'no Tauri import in the layer menu lane');
  }
  for (const source of [menu, selection]) {
    assert.equal(source.includes('store.'), false, 'the model/selection helpers touch no store');
  }
  assert.equal(palette.includes('cad_set_layer'), false, 'no raw layer write command in the palette');
  assert.equal(palette.includes('cad_create_layer'), false);
  assert.equal(palette.includes('cad_rename_layer'), false);
  assert.equal(palette.includes('cad_delete_layer'), false);

  // The row carries the selection visual and Ctrl/Shift/click modifiers.
  assert.ok(rowItem.includes('readonly selected: boolean;'));
  assert.ok(rowItem.includes('readonly onSelect: (layer: LayerRow, click:'));
  assert.ok(rowItem.includes("selected ? 'is-selected' : ''"));
  assert.ok(rowItem.includes('data-selected={selected ? \'true\' : undefined}'));
  assert.ok(rowItem.includes("event.target.closest('button, input, select, textarea, a, label, .layers__details, .layers__confirm')"));
  assert.ok(rowItem.includes("onSelect(layer, { toggle: event.ctrlKey || event.metaKey, range: event.shiftKey });"));
  assert.ok(css.includes('.layers__row.is-selected'));
  assert.ok(css.includes('--layers-row-bg: var(--well-hi)'));

  // Pending items stay in the model with their refusal key; no fake handlers.
  for (const id of LAYER_MENU_PENDING_IDS) {
    assert.ok(menu.includes(id));
  }
  assert.ok(menu.includes('pendingKey'));
  assert.equal(selection.includes('invoke'), false);
  assert.equal(selection.includes("from 'react'"), false);
  assert.equal(hook.includes('invoke'), false);
});

test('menu copy and new sources carry no hardcoded CJK and no unmatched placeholders', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = OFFICIAL.map(entry => entry[1]);
  const menu = layerContextMenu(row('WALLS'), { rows: rows() });
  const pendingKeys = flat(menu).filter(item => item.pendingKey).map(item => item.pendingKey);
  assert.equal(pendingKeys.length, LAYER_MENU_PENDING_IDS.length + 3);
  for (const key of [...keys, ...pendingKeys]) {
    const placeholders = source => [...String(source).matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders`);
  }
  for (const name of [
    'components/LayersPalette.tsx',
    'components/LayerRowItem.tsx',
    'components/ContextMenu.tsx',
    'commands/context-menu.ts',
    'layers/layer-menu.ts',
    'layers/layer-row-selection.ts',
    'layers/use-layer-row-selection.ts',
    'layers/layer-vp-actions.ts',
    'layers/use-layer-vp-actions.ts',
    'components/LayerViewportOverridesDialog.tsx',
  ]) {
    const source = await readModule(name);
    assert.equal(/[\u3400-\u4dbf\u4e00-\u9fff\uf900-\ufaff\u3000-\u303f\uff00-\uffef]/.test(source), false,
      `${name}: no hardcoded CJK`);
  }
});
