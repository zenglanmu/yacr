// The Filter List Shortcut Menu aligned with AutoCAD 2024's official order:
// official top-level entries and cascades, real Visibility/Lock flag writes,
// and honest pendingKey refusals for everything this build does not model.
// Pure model/dispatch tests plus source and catalog contracts; no jsdom.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  LAYER_FILTER_MENU_ACTIONS,
  LAYER_FILTER_MENU_DIALOG_IDS,
  LAYER_FILTER_MENU_IDS,
  LAYER_FILTER_MENU_ORDER,
  LAYER_FILTER_MENU_PENDING_IDS,
  LAYER_FILTER_MENU_SECTIONS,
  LAYER_FILTER_MENU_TOP_ORDER,
  LAYER_FILTER_MENU_TREE,
  filterListContextMenu,
  runLayerFilterMenuAction,
} from '../src/layers/layer-filter-menu.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const flat = menu => menu.sections.flatMap(section => section.items);
const byId = menu => Object.fromEntries(flat(menu).map(item => [item.id, item]));

const OFFICIAL_TOP = [
  ['layer_filter.visibility', 'layers.filter_menu.visibility', 'Visibility', 'pending-parent'],
  ['layer_filter.lock', 'layers.filter_menu.lock', 'Lock', 'pending-parent'],
  ['layer_filter.viewport', 'layers.filter_menu.viewport', 'Viewport', 'pending-parent'],
  ['layer_filter.isolate_group', 'layers.filter_menu.isolate_group', 'Isolate Group', 'pending-parent'],
  ['layer_filter.reset_xref_layer_properties', 'layers.filter_menu.reset_xref_layer_properties', 'Reset Xref Layer Properties', 'pending'],
  ['layer_filter.new_properties_filter', 'layers.filter_menu.new_properties_filter', 'New Properties Filter', 'dialog'],
  ['layer_filter.new_group_filter', 'layers.filter_menu.new_group_filter', 'New Group Filter', 'pending'],
  ['layer_filter.convert_to_group_filter', 'layers.filter_menu.convert_to_group_filter', 'Convert to Group Filter', 'pending'],
  ['layer_filter.rename', 'layers.filter_menu.rename', 'Rename', 'pending'],
  ['layer_filter.delete', 'layers.filter_menu.delete', 'Delete', 'pending'],
  ['layer_filter.properties', 'layers.filter_menu.properties', 'Properties', 'dialog'],
  ['layer_filter.select_layers', 'layers.filter_menu.select_layers', 'Select Layers', 'pending-parent'],
];

const OFFICIAL_CHILDREN = [
  ['layer_filter.visibility.off', 'layers.filter_menu.visibility_off', 'Off', 'real'],
  ['layer_filter.visibility.on', 'layers.filter_menu.visibility_on', 'On', 'real'],
  ['layer_filter.visibility.thaw', 'layers.filter_menu.visibility_thaw', 'Thaw', 'real'],
  ['layer_filter.visibility.freeze', 'layers.filter_menu.visibility_freeze', 'Freeze', 'real'],
  ['layer_filter.lock.lock', 'layers.filter_menu.lock_lock', 'Lock', 'real'],
  ['layer_filter.lock.unlock', 'layers.filter_menu.lock_unlock', 'Unlock', 'real'],
  ['layer_filter.viewport.vp_freeze', 'layers.filter_menu.viewport_vp_freeze', 'VP Freeze', 'pending'],
  ['layer_filter.viewport.vp_thaw', 'layers.filter_menu.viewport_vp_thaw', 'VP Thaw', 'pending'],
  ['layer_filter.isolate_group.all_viewports', 'layers.filter_menu.isolate_all_viewports', 'All Viewports', 'pending'],
  ['layer_filter.isolate_group.active_viewport_only', 'layers.filter_menu.isolate_active_viewport_only', 'Active Viewport Only', 'pending'],
  ['layer_filter.select_layers.add', 'layers.filter_menu.select_layers_add', 'Add', 'pending'],
  ['layer_filter.select_layers.replace', 'layers.filter_menu.select_layers_replace', 'Replace', 'pending'],
];

const OFFICIAL_FLAT_ORDER = [
  'layer_filter.visibility',
  'layer_filter.visibility.off',
  'layer_filter.visibility.on',
  'layer_filter.visibility.thaw',
  'layer_filter.visibility.freeze',
  'layer_filter.lock',
  'layer_filter.lock.lock',
  'layer_filter.lock.unlock',
  'layer_filter.viewport',
  'layer_filter.viewport.vp_freeze',
  'layer_filter.viewport.vp_thaw',
  'layer_filter.isolate_group',
  'layer_filter.isolate_group.all_viewports',
  'layer_filter.isolate_group.active_viewport_only',
  'layer_filter.reset_xref_layer_properties',
  'layer_filter.new_properties_filter',
  'layer_filter.new_group_filter',
  'layer_filter.convert_to_group_filter',
  'layer_filter.rename',
  'layer_filter.delete',
  'layer_filter.properties',
  'layer_filter.select_layers',
  'layer_filter.select_layers.add',
  'layer_filter.select_layers.replace',
];

const REAL_IDS = [
  'layer_filter.visibility.off',
  'layer_filter.visibility.on',
  'layer_filter.visibility.thaw',
  'layer_filter.visibility.freeze',
  'layer_filter.lock.lock',
  'layer_filter.lock.unlock',
];

const DIALOG_IDS = [
  'layer_filter.new_properties_filter',
  'layer_filter.properties',
];

test('the filter menu has the official 12 top-level entries in exact order with official English labels', async () => {
  assert.equal(OFFICIAL_TOP.length, 12);
  assert.deepEqual([...LAYER_FILTER_MENU_TOP_ORDER], OFFICIAL_TOP.map(entry => entry[0]));
  assert.deepEqual(LAYER_FILTER_MENU_TREE.map(node => node.id), OFFICIAL_TOP.map(entry => entry[0]));
  for (const [id, labelKey, label] of OFFICIAL_TOP) {
    assert.equal(en[labelKey], label, `official English label for ${id}`);
    assert.equal(typeof zh[labelKey], 'string', `zh-CN ${labelKey}`);
    assert.ok(zh[labelKey].trim().length > 0, `zh-CN ${labelKey} is not blank`);
  }
  assert.deepEqual([...LAYER_FILTER_MENU_SECTIONS], [
    'layer_filter.modify', 'layer_filter.new', 'layer_filter.edit', 'layer_filter.inspect',
  ]);
});

test('the official cascades keep their child labels and flattened official order', async () => {
  assert.equal(OFFICIAL_CHILDREN.length, 12);
  assert.deepEqual([...LAYER_FILTER_MENU_ORDER], OFFICIAL_FLAT_ORDER);
  for (const [id, labelKey, label] of OFFICIAL_CHILDREN) {
    assert.equal(en[labelKey], label, `official English label for ${id}`);
    assert.equal(typeof zh[labelKey], 'string', `zh-CN ${labelKey}`);
    assert.ok(zh[labelKey].trim().length > 0, `zh-CN ${labelKey} is not blank`);
  }
  const visibility = LAYER_FILTER_MENU_TREE.find(node => node.id === LAYER_FILTER_MENU_IDS.visibility);
  assert.deepEqual(visibility.children.map(node => node.id), [
    LAYER_FILTER_MENU_IDS.visibilityOff,
    LAYER_FILTER_MENU_IDS.visibilityOn,
    LAYER_FILTER_MENU_IDS.visibilityThaw,
    LAYER_FILTER_MENU_IDS.visibilityFreeze,
  ]);
  const lock = LAYER_FILTER_MENU_TREE.find(node => node.id === LAYER_FILTER_MENU_IDS.lock);
  assert.deepEqual(lock.children.map(node => node.id), [
    LAYER_FILTER_MENU_IDS.lockLock,
    LAYER_FILTER_MENU_IDS.lockUnlock,
  ]);
  const select = LAYER_FILTER_MENU_TREE.find(node => node.id === LAYER_FILTER_MENU_IDS.selectLayers);
  assert.deepEqual(select.children.map(node => node.id), [
    LAYER_FILTER_MENU_IDS.selectLayersAdd,
    LAYER_FILTER_MENU_IDS.selectLayersReplace,
  ]);
  const menu = filterListContextMenu({ layerCount: 3 });
  const items = flat(menu);
  assert.deepEqual(items.map(item => item.id), OFFICIAL_FLAT_ORDER);
  assert.ok(items.every(item => item.command === null), 'filter menu items are local, not routed commands');
});

test('real Visibility/Lock submenu entries write stored flags and are disabled only when not writable', async () => {
  assert.deepEqual(Object.keys(LAYER_FILTER_MENU_ACTIONS).sort(), [...REAL_IDS].sort());
  const menu = filterListContextMenu({ busy: false, layerCount: 2 });
  const map = byId(menu);
  for (const id of REAL_IDS) {
    const item = map[id];
    assert.equal(item.enabled, true, `${id} is enabled when rows exist and the store is idle`);
    assert.equal(item.pendingKey, undefined, `${id} is not pending`);
  }
  // Zero matched rows or a busy single-flight store disables the real writes
  // without turning them into pending placeholders.
  for (const context of [{ layerCount: 0 }, { busy: true, layerCount: 4 }]) {
    const blocked = byId(filterListContextMenu(context));
    for (const id of REAL_IDS) {
      assert.equal(blocked[id].enabled, false, `${id} disabled for ${JSON.stringify(context)}`);
      assert.equal(blocked[id].pendingKey, undefined);
    }
  }
});

test('New Properties Filter and Properties are real dialog entries, enabled even when flag writes are blocked', async () => {
  assert.deepEqual([...LAYER_FILTER_MENU_DIALOG_IDS], DIALOG_IDS);
  for (const context of [{ busy: false, layerCount: 3 }, { layerCount: 0 }, { busy: true, layerCount: 4 }]) {
    const map = byId(filterListContextMenu(context));
    for (const id of DIALOG_IDS) {
      const item = map[id];
      assert.equal(item.enabled, true, `${id} is enabled for ${JSON.stringify(context)}`);
      assert.equal(item.pendingKey, undefined, `${id} is not pending`);
      assert.equal(item.command, null, `${id} stays local`);
    }
  }
  const tree = Object.fromEntries(LAYER_FILTER_MENU_TREE.map(node => [node.id, node]));
  for (const id of DIALOG_IDS) {
    assert.equal(tree[id].openDialog, 'layer-filter-properties');
  }
  assert.equal(tree[LAYER_FILTER_MENU_IDS.newGroupFilter].openDialog, undefined);
});

test('unmodelled entries are disabled with resolvable pending sentences and never run', async () => {
  const menu = filterListContextMenu({ busy: false, layerCount: 5 });
  const map = byId(menu);
  const pendingIds = OFFICIAL_FLAT_ORDER.filter(id => !REAL_IDS.includes(id) && !DIALOG_IDS.includes(id));
  assert.deepEqual([...LAYER_FILTER_MENU_PENDING_IDS], pendingIds);
  for (const id of pendingIds) {
    const item = map[id];
    assert.equal(item.enabled, false, `${id} is disabled`);
    assert.equal(typeof item.pendingKey, 'string', `${id} carries pendingKey`);
    assert.notEqual(item.pendingKey, item.key, `${id} names a refusal, not its label`);
    assert.equal(typeof en[item.pendingKey], 'string', `en ${item.pendingKey}`);
    assert.equal(typeof zh[item.pendingKey], 'string', `zh-CN ${item.pendingKey}`);
    assert.ok(en[item.pendingKey].trim() && zh[item.pendingKey].trim(), item.pendingKey);
  }
  // Pending entries stay pending when the real ones become writable.
  const blocked = byId(filterListContextMenu({ layerCount: 0 }));
  for (const id of pendingIds) {
    assert.equal(blocked[id].enabled, false);
    assert.equal(typeof blocked[id].pendingKey, 'string');
  }
});

test('the dispatcher routes the six real flag entries and the two dialog entries, and returns false for pending or unknown ids', () => {
  const calls = [];
  const dialogCalls = [];
  const actions = {
    setFlag: (flag, value) => calls.push([flag, value]),
    openPropertiesDialog: () => dialogCalls.push('open'),
  };
  const expected = [
    ['layer_filter.visibility.off', ['off', true]],
    ['layer_filter.visibility.on', ['off', false]],
    ['layer_filter.visibility.thaw', ['frozen', false]],
    ['layer_filter.visibility.freeze', ['frozen', true]],
    ['layer_filter.lock.lock', ['locked', true]],
    ['layer_filter.lock.unlock', ['locked', false]],
  ];
  for (const [id, call] of expected) {
    assert.equal(runLayerFilterMenuAction(id, actions), true, id);
    assert.deepEqual(calls.at(-1), call, id);
  }
  assert.equal(calls.length, expected.length);
  for (const id of DIALOG_IDS) {
    assert.equal(runLayerFilterMenuAction(id, actions), true, id);
  }
  assert.equal(dialogCalls.length, DIALOG_IDS.length);
  assert.equal(calls.length, expected.length, 'dialog entries do not write flags');
  for (const id of OFFICIAL_FLAT_ORDER.filter(entry => !REAL_IDS.includes(entry) && !DIALOG_IDS.includes(entry))) {
    assert.equal(runLayerFilterMenuAction(id, actions), false, `${id} is pending`);
  }
  assert.equal(runLayerFilterMenuAction('layer_filter.future', actions), false);
  assert.equal(calls.length, expected.length, 'pending and unknown ids dispatch nothing');
  assert.equal(dialogCalls.length, DIALOG_IDS.length, 'pending and unknown ids open no dialog');
});

test('the model is pure data and the pane wires it through the shared ContextMenu', async () => {
  const menuSource = await readModule('layers/layer-filter-menu.ts');
  const pane = await readModule('components/LayersFilterPane.tsx');
  assert.ok(menuSource.includes("import type { ContextMenuModel, ContextMenuItem, ContextMenuSection } from '../commands/context-menu.ts';"));
  assert.equal(menuSource.includes('../host/invoke'), false, 'the menu model never calls the host');
  assert.equal(menuSource.includes('sharedLayersStore'), false, 'the menu model holds no store');
  assert.ok(pane.includes('filterListContextMenu({ busy: layersState.busy, layerCount: matchedCount })'));
  assert.ok(pane.includes('runLayerFilterMenuAction(item.id, {'));
  assert.ok(pane.includes('setFlag: (flag, value) =>'));
  assert.ok(pane.includes('openPropertiesDialog: () => openPropertiesDialog(null)'));
  assert.ok(pane.includes("import { LayerFilterPropertiesDialog } from './LayerFilterPropertiesDialog.tsx';"));
  assert.equal(/[\u3400-\u9fff]/.test(menuSource), false);
});
