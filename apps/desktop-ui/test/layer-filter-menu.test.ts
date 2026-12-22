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
  LAYER_FILTER_MENU_ISOLATE_ACTIONS,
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
  ['layer_filter.rename', 'layers.filter_menu.rename', 'Rename', 'context'],
  ['layer_filter.delete', 'layers.filter_menu.delete', 'Delete', 'context'],
  ['layer_filter.properties', 'layers.filter_menu.properties', 'Properties', 'dialog-context'],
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
  ['layer_filter.isolate_group.all_viewports', 'layers.filter_menu.isolate_all_viewports', 'All Viewports', 'isolate'],
  ['layer_filter.isolate_group.active_viewport_only', 'layers.filter_menu.isolate_active_viewport_only', 'Active Viewport Only', 'isolate'],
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

/** The real Isolate Group children and the stored flag each one writes. */
const ISOLATE_IDS = [
  ['layer_filter.isolate_group.all_viewports', 'frozen'],
  ['layer_filter.isolate_group.active_viewport_only', 'off'],
];

const DIALOG_IDS = [
  'layer_filter.new_properties_filter',
  'layer_filter.properties',
];

const USER_FILTER_CONTEXT_IDS = [
  'layer_filter.properties',
  'layer_filter.delete',
  'layer_filter.rename',
];

const ISOLATE_ID_LIST = ISOLATE_IDS.map(([id]) => id);

/** Every official entry this build cannot run (nothing real, no dialog, no context). */
const PENDING_IDS = OFFICIAL_FLAT_ORDER.filter(id =>
  !REAL_IDS.includes(id) && !ISOLATE_ID_LIST.includes(id)
  && !DIALOG_IDS.includes(id) && !USER_FILTER_CONTEXT_IDS.includes(id));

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

test('New Properties Filter opens a new dialog and Properties/Delete/Rename need a selected user filter', async () => {
  assert.deepEqual([...LAYER_FILTER_MENU_DIALOG_IDS], DIALOG_IDS);
  for (const context of [
    { busy: false, layerCount: 3, userFilterId: 'user-filter-1' },
    { layerCount: 0, userFilterId: 'user-filter-1' },
    { busy: true, layerCount: 4, userFilterId: 'user-filter-1' },
  ]) {
    const map = byId(filterListContextMenu(context));
    for (const id of USER_FILTER_CONTEXT_IDS) {
      const item = map[id];
      assert.equal(item.enabled, true, `${id} is enabled for ${JSON.stringify(context)}`);
      assert.equal(item.pendingKey, undefined, `${id} is not pending`);
      assert.equal(item.command, null, `${id} stays local`);
    }
    assert.equal(map[LAYER_FILTER_MENU_IDS.newPropertiesFilter].enabled, true);
    assert.equal(map[LAYER_FILTER_MENU_IDS.newPropertiesFilter].pendingKey, undefined);
  }
  // Without a selected user filter the three contextual entries disable with
  // an honest context sentence; New Properties Filter stays live.
  for (const context of [{ busy: false, layerCount: 3 }, { layerCount: 0 }, { busy: true, layerCount: 4 }]) {
    const map = byId(filterListContextMenu(context));
    assert.equal(map[LAYER_FILTER_MENU_IDS.newPropertiesFilter].enabled, true);
    for (const id of USER_FILTER_CONTEXT_IDS) {
      const item = map[id];
      assert.equal(item.enabled, false, `${id} is disabled without a user filter`);
      assert.equal(item.pendingKey, 'layers.filter_menu.pending.no_user_filter');
    }
  }
  const tree = Object.fromEntries(LAYER_FILTER_MENU_TREE.map(node => [node.id, node]));
  for (const id of DIALOG_IDS) {
    assert.equal(tree[id].openDialog, 'layer-filter-properties');
  }
  assert.equal(tree[LAYER_FILTER_MENU_IDS.rename].pendingKey, undefined);
  assert.equal(tree[LAYER_FILTER_MENU_IDS.delete].pendingKey, undefined);
  assert.equal(tree[LAYER_FILTER_MENU_IDS.newGroupFilter].openDialog, undefined);
});

test('unmodelled entries are disabled with resolvable pending sentences and never run', async () => {
  const menu = filterListContextMenu({ busy: false, layerCount: 5, userFilterId: 'user-filter-1' });
  const map = byId(menu);
  const pendingIds = PENDING_IDS;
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
  assert.ok(en['layers.filter_menu.pending.no_user_filter'].trim());
  assert.ok(zh['layers.filter_menu.pending.no_user_filter'].trim());
  // Disabled entries carry short, neutral user copy rather than development notes.
  const devTone = /auto\s*cad|2024|this build|not model|placeholder|\bhost\b|本构建|宿主|未建模|待实现|pending/i;
  for (const [key, value] of Object.entries(en)) {
    if (!key.startsWith('layers.filter_menu.')) continue;
    assert.equal(devTone.test(value), false, `${key}: ${value}`);
    assert.ok(value.length <= 80, `${key} stays short`);
  }
  for (const [key, value] of Object.entries(zh)) {
    if (!key.startsWith('layers.filter_menu.')) continue;
    assert.equal(devTone.test(value), false, `${key}: ${value}`);
    assert.ok(value.length <= 40, `${key} stays short`);
  }
});

test('the dispatcher routes the six real flag entries and the user-filter entries, and returns false for pending or unknown ids', () => {
  const calls = [];
  const dialogCalls = [];
  const deleteCalls = [];
  const renameCalls = [];
  const actions = {
    setFlag: (flag, value) => calls.push([flag, value]),
    openPropertiesDialog: filterId => dialogCalls.push(filterId),
    deleteUserFilter: filterId => deleteCalls.push(filterId),
    renameUserFilter: filterId => renameCalls.push(filterId),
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
  assert.equal(runLayerFilterMenuAction(LAYER_FILTER_MENU_IDS.newPropertiesFilter, actions), true);
  assert.deepEqual(dialogCalls.at(-1), null);
  const selected = { userFilterId: 'user-filter-1' };
  assert.equal(runLayerFilterMenuAction(LAYER_FILTER_MENU_IDS.properties, actions, selected), true);
  assert.deepEqual(dialogCalls.at(-1), 'user-filter-1');
  assert.equal(runLayerFilterMenuAction(LAYER_FILTER_MENU_IDS.delete, actions, selected), true);
  assert.deepEqual(deleteCalls, ['user-filter-1']);
  assert.equal(runLayerFilterMenuAction(LAYER_FILTER_MENU_IDS.rename, actions, selected), true);
  assert.deepEqual(renameCalls, ['user-filter-1']);
  // Context-dependent ids dispatch nothing without a selected user filter.
  for (const id of USER_FILTER_CONTEXT_IDS) {
    assert.equal(runLayerFilterMenuAction(id, actions), false, `${id} needs a selected user filter`);
  }
  assert.equal(dialogCalls.length, 2);
  assert.equal(calls.length, expected.length, 'dialog entries do not write flags');
  const pendingIds = PENDING_IDS;
  for (const id of pendingIds) {
    assert.equal(runLayerFilterMenuAction(id, actions, selected), false, `${id} is pending`);
  }
  assert.equal(runLayerFilterMenuAction('layer_filter.future', actions, selected), false);
  assert.equal(calls.length, expected.length, 'pending and unknown ids dispatch nothing');
  assert.equal(dialogCalls.length, 2, 'pending and unknown ids open no dialog');
  assert.equal(deleteCalls.length, 1, 'pending and unknown ids delete nothing');
  assert.equal(renameCalls.length, 1, 'pending and unknown ids rename nothing');
});

test('Isolate Group writes real frozen/off flags on the layers outside the filter', () => {
  // The two real children, and the stored flag each one writes (the official
  // model-space action: All Viewports freezes, Active Viewport Only turns off).
  assert.deepEqual(
    Object.entries(LAYER_FILTER_MENU_ISOLATE_ACTIONS).sort(),
    [...ISOLATE_IDS].sort(),
  );
  for (const [id, labelKey, label] of OFFICIAL_CHILDREN.filter(row => row[3] === 'isolate')) {
    assert.equal(en[labelKey], label, `official English label for ${id}`);
    assert.equal(typeof zh[labelKey], 'string', `zh-CN ${labelKey}`);
    assert.ok(zh[labelKey].trim().length > 0, `zh-CN ${labelKey} is not blank`);
  }
  const flatten = nodes => nodes.flatMap(node => [node, ...(node.children ? flatten(node.children) : [])]);
  const tree = Object.fromEntries(flatten(LAYER_FILTER_MENU_TREE).map(node => [node.id, node]));
  for (const [id] of ISOLATE_IDS) {
    assert.equal(tree[id].pendingKey, undefined, `${id} is no longer a placeholder`);
    assert.equal(tree[id].openDialog, undefined, `${id} opens no dialog`);
  }

  // Enabled exactly while there is something outside the filter to change, and
  // never while a single-flight write is in flight.
  const live = byId(filterListContextMenu({
    busy: false,
    layerCount: 2,
    isolate: { freeze: 3, off: 4 },
  }));
  for (const [id] of ISOLATE_IDS) {
    assert.equal(live[id].enabled, true, `${id} is live when outside layers would change`);
    assert.equal(live[id].pendingKey, undefined, `${id} carries no pending sentence`);
    assert.equal(live[id].command, null, `${id} stays local`);
  }
  const noneOutside = byId(filterListContextMenu({
    busy: false,
    layerCount: 6,
    isolate: { freeze: 0, off: 0 },
  }));
  for (const [id] of ISOLATE_IDS) {
    assert.equal(noneOutside[id].enabled, false, `${id} is disabled when nothing would change`);
  }
  const busy = byId(filterListContextMenu({
    busy: true,
    layerCount: 0,
    isolate: { freeze: 3, off: 4 },
  }));
  for (const [id] of ISOLATE_IDS) assert.equal(busy[id].enabled, false, `${id} waits for the store`);
  // The two entries are independently gated: a filter that only has layers to
  // turn off must not offer the freeze entry.
  const offOnly = byId(filterListContextMenu({ isolate: { freeze: 0, off: 2 } }));
  assert.equal(offOnly[LAYER_FILTER_MENU_IDS.isolateAllViewports].enabled, false);
  assert.equal(offOnly[LAYER_FILTER_MENU_IDS.isolateActiveViewportOnly].enabled, true);

  // Dispatch: one isolate call per press, and never a flag write of the
  // Visibility/Lock kind; a missing callback is a false, not a claimed success.
  const isolateCalls = [];
  const flagCalls = [];
  const actions = {
    setFlag: (flag, value) => flagCalls.push([flag, value]),
    isolate: flag => isolateCalls.push(flag),
    openPropertiesDialog: () => {},
  };
  for (const [id, flag] of ISOLATE_IDS) {
    assert.equal(runLayerFilterMenuAction(id, actions), true, id);
    assert.equal(isolateCalls.at(-1), flag, id);
  }
  assert.deepEqual(isolateCalls, ['frozen', 'off']);
  assert.equal(flagCalls.length, 0, 'isolate entries are not the Visibility/Lock flag writes');
  for (const id of ISOLATE_IDS.map(([id]) => id)) {
    assert.equal(
      runLayerFilterMenuAction(id, { setFlag: () => {}, openPropertiesDialog: () => {} }),
      false,
      `${id} without an isolate callback dispatches nothing`,
    );
  }
});

test('the contextual entries name the selected filter kind in their disabled sentence', () => {
  // A predefined entry is built in; a state entry is this build's local view.
  const cases = [
    ['predefined', 'layers.filter_menu.pending.predefined'],
    ['state', 'layers.filter_menu.pending.state_filter'],
    [undefined, 'layers.filter_menu.pending.no_user_filter'],
  ];
  for (const [filterKind, pendingKey] of cases) {
    const map = byId(filterListContextMenu({ layerCount: 4, filterKind }));
    for (const id of USER_FILTER_CONTEXT_IDS) {
      assert.equal(map[id].enabled, false, `${id} disabled for ${String(filterKind)}`);
      assert.equal(map[id].pendingKey, pendingKey, `${id} names ${pendingKey}`);
    }
    assert.equal(typeof en[pendingKey], 'string', `en ${pendingKey}`);
    assert.equal(typeof zh[pendingKey], 'string', `zh-CN ${pendingKey}`);
    assert.ok(en[pendingKey].trim() && zh[pendingKey].trim(), pendingKey);
    // The three sentences are distinct: one catch-all sentence would not say
    // which kind of filter the user right-clicked.
  }
  assert.notEqual(
    en['layers.filter_menu.pending.predefined'],
    en['layers.filter_menu.pending.state_filter'],
  );
  assert.ok(/predefined/i.test(en['layers.filter_menu.pending.predefined']));
  assert.ok(/local view/i.test(en['layers.filter_menu.pending.state_filter']));
  // A selected user filter keeps the three entries real, whatever kind is set.
  const user = byId(filterListContextMenu({
    layerCount: 4,
    userFilterId: 'user-filter-1',
    filterKind: 'user',
  }));
  for (const id of USER_FILTER_CONTEXT_IDS) assert.equal(user[id].enabled, true, id);
});

test('the model is pure data and the pane wires it through the shared ContextMenu', async () => {
  const menuSource = await readModule('layers/layer-filter-menu.ts');
  const pane = await readModule('components/LayersFilterPane.tsx');
  assert.ok(menuSource.includes("import type { ContextMenuModel, ContextMenuItem, ContextMenuSection } from '../commands/context-menu.ts';"));
  assert.equal(menuSource.includes('../host/invoke'), false, 'the menu model never calls the host');
  assert.equal(menuSource.includes('sharedLayersStore'), false, 'the menu model holds no store');
  assert.ok(pane.includes('filterListContextMenu({'));
  assert.ok(pane.includes('busy: layersState.busy,'));
  assert.ok(pane.includes('layerCount: matchedCount,'));
  assert.ok(pane.includes('userFilterId: activeUserFilter ? activeUserFilter.id : null,'));
  assert.ok(pane.includes('runLayerFilterMenuAction(item.id, {'));
  assert.ok(pane.includes('setFlag: (flag, value) =>'));
  assert.ok(pane.includes('openPropertiesDialog: filterId => openPropertiesDialog(null, filterId)'));
  assert.ok(pane.includes('deleteUserFilter: removeUserFilter'));
  assert.ok(pane.includes('renameUserFilter: beginRenameUserFilter'));
  assert.ok(pane.includes('}, { userFilterId: selectedUserFilterId });'));
  assert.ok(pane.includes("import { LayerFilterPropertiesDialog } from './LayerFilterPropertiesDialog.tsx';"));
  assert.equal(/[\u3400-\u9fff]/.test(menuSource), false);
});
