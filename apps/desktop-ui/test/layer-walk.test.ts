// Layer Walk dialog model, filter store + bare LAYWALK selector contract.
//
// The Rust command lane remains the authority for the override write, PURGE
// LAYER and LAYERSTATE SAVE; this suite pins the local keep-set, command
// grammar, wildcard filter, session saved filters, shortcut menu and
// chrome-surface wiring.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import {
  LAYER_WALK_MENU_IDS,
  LAYER_WALK_MENU_ORDER,
  LAYER_WALK_MENU_PENDING_IDS,
  LAYER_WALK_PURGE_COMMAND,
  LAYER_WALK_RESTORE_COMMAND,
  LAYER_WALK_RESTORE_ON_EXIT_DEFAULT,
  LAYER_WALK_SAVE_STATE_PREFIX,
  isLayerWalkDialogCommand,
  layerWalkApplyNeedsRestore,
  layerWalkCloseAction,
  layerWalkCommand,
  layerWalkContextMenu,
  layerWalkCopyFilterText,
  layerWalkErrorKey,
  layerWalkHoldSelection,
  layerWalkInitialSelection,
  layerWalkInspectTarget,
  layerWalkInvertSelection,
  layerWalkKeptNames,
  layerWalkReleaseAll,
  layerWalkReleaseSelection,
  layerWalkRowKept,
  layerWalkSaveStateCommand,
  layerWalkSelectUnreferenced,
  layerWalkSelectedNames,
  layerWalkUnreferencedNames,
} from '../src/layers/layer-walk.ts';
import {
  createLayerWalkFilterStore,
  layerWalkFilterNameValid,
  layerWalkFilterNamed,
  layerWalkFilterPatternValid,
  layerWalkFilterRows,
  layerWalkVisibleRows,
  sessionLayerWalkFilters,
} from '../src/layers/layer-walk-filter.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

function layer(name, overrides = {}) {
  return {
    name,
    visible: true,
    databaseVisible: true,
    overridden: false,
    current: false,
    color: { aci: 7, rgb: '#ffffff' },
    linetype: 'Continuous',
    lineweight: 'Default',
    transparency: '0',
    locked: false,
    frozen: false,
    off: false,
    plottable: true,
    ...overrides,
  };
}

test('bare LAYWALK is the dialog selector while typed forms stay argument commands', () => {
  assert.equal(isLayerWalkDialogCommand('LAYWALK'), true);
  assert.equal(isLayerWalkDialogCommand(' laywalk '), true);
  assert.equal(isLayerWalkDialogCommand('LAYWALK WALLS,DIMS'), false);
  assert.deepEqual(localSelectorFor('LAYWALK', 'desktop'), { kind: 'layerWalk' });
  assert.deepEqual(localSelectorFor(' laywalk ', 'mobile'), { kind: 'layerWalk' });
  assert.equal(localSelectorFor('LAYWALK WALLS,DIMS', 'desktop'), null);
  assert.equal(ARGUMENT_COMMANDS.LAYWALK.parse('WALLS,DIMS'), true);
  assert.equal(ARGUMENT_COMMANDS.LAYWALK.parse('WALLS,DIMS,'), false);
  assert.equal(ARGUMENT_COMMANDS.LAYWALK.parse(''), false);
});

test('the Layer Walk keep-set follows effective visibility and the current layer', () => {
  const layers = [
    layer('0', { current: true }),
    layer('WALLS'),
    layer('HIDDEN', { visible: false, databaseVisible: false }),
    layer('FROZEN-CURRENT', { visible: false, current: true }),
  ];
  const initial = layerWalkInitialSelection(layers);
  assert.deepEqual([...initial], ['0', 'WALLS', 'FROZEN-CURRENT']);
  assert.deepEqual(layerWalkSelectedNames(layers, initial), ['0', 'WALLS', 'FROZEN-CURRENT']);
  // `Set` input is required: an array cannot be mistaken for a selection set.
  assert.deepEqual(layerWalkSelectedNames(layers, new Set(['WALLS', 'GONE'])), ['WALLS']);
  assert.deepEqual(layerWalkSelectedNames(layers, null), []);
  assert.deepEqual([...layerWalkInitialSelection(null)], []);
});

test('layerWalkCommand joins names with commas and refuses unrepresentable entries', () => {
  assert.equal(layerWalkCommand(['WALLS', 'DIMS']), 'LAYWALK WALLS,DIMS');
  assert.equal(layerWalkCommand([' WALLS ']), 'LAYWALK WALLS');
  assert.equal(layerWalkCommand([]), null);
  assert.equal(layerWalkCommand(null), null);
  assert.equal(layerWalkCommand(['WALLS', 'BAD,NAME']), null);
  assert.equal(layerWalkCommand(['WALLS', 'BAD\nNAME']), null);
  assert.equal(layerWalkErrorKey([]), 'layer_walk.error.none');
  assert.equal(layerWalkErrorKey(['A,B']), 'layer_walk.error.name');
  assert.equal(layerWalkErrorKey(['A', 'B']), null);
  assert.equal(LAYER_WALK_RESTORE_COMMAND, 'LAYUNISO');
  assert.equal(LAYER_WALK_RESTORE_ON_EXIT_DEFAULT, true);
});

test('Restore on Exit defaults to true and the close decision follows the real restore path', () => {
  assert.equal(LAYER_WALK_RESTORE_ON_EXIT_DEFAULT, true);
  // Default (checked): closing with temporary overrides restores first.
  assert.equal(layerWalkCloseAction({
    restoreOnExit: true, ready: true, overridden: 2, busy: false,
  }), 'restore');
  // Toggling the option off closes directly and keeps the session overrides.
  assert.equal(layerWalkCloseAction({
    restoreOnExit: false, ready: true, overridden: 2, busy: false,
  }), 'close');
  // Nothing to restore closes directly.
  assert.equal(layerWalkCloseAction({
    restoreOnExit: true, ready: true, overridden: 0, busy: false,
  }), 'close');
  // A write in flight blocks closing instead of skipping the promised restore.
  assert.equal(layerWalkCloseAction({
    restoreOnExit: true, ready: true, overridden: 1, busy: true,
  }), 'blocked');
});

test('Apply restores first only when a kept layer is still hidden by an earlier override', () => {
  const layers = [
    layer('0', { current: true }),
    layer('WALLS', { visible: false, databaseVisible: true, overridden: true }),
    layer('DIMS', { visible: false, databaseVisible: true, overridden: true }),
    layer('ROOF', { visible: false, databaseVisible: false }),
  ];
  assert.equal(layerWalkApplyNeedsRestore(layers, ['0', 'WALLS']), true);
  assert.equal(layerWalkApplyNeedsRestore(layers, ['0', 'DIMS']), true);
  assert.equal(layerWalkApplyNeedsRestore(layers, ['0']), false);
  assert.equal(layerWalkApplyNeedsRestore(layers, ['0', 'ROOF']), false);
  assert.equal(layerWalkApplyNeedsRestore([layer('0', { current: true })], ['0']), false);
  assert.equal(layerWalkApplyNeedsRestore(layers, []), false);
  assert.equal(layerWalkApplyNeedsRestore(null, ['0']), false);
  assert.equal(layerWalkApplyNeedsRestore(layers, null), false);
});

test('Layer Walk invert, hold, release and Always Show keep-set helpers pin the current layer', () => {
  const layers = [
    layer('0', { current: true }),
    layer('WALLS'),
    layer('DIMS'),
    layer('HIDDEN', { visible: false, databaseVisible: false }),
  ];
  assert.deepEqual([...layerWalkInvertSelection(layers, new Set(['WALLS', 'DIMS']))], ['0', 'HIDDEN']);
  assert.deepEqual([...layerWalkInvertSelection(layers, new Set(['0', 'WALLS']))], ['0', 'DIMS', 'HIDDEN']);
  assert.deepEqual([...layerWalkHoldSelection(layers, new Set(['WALLS']), new Set(['DIMS', 'GONE']))], [
    '0', 'WALLS', 'DIMS',
  ]);
  assert.deepEqual([...layerWalkReleaseSelection(layers, new Set(['0', 'WALLS', 'DIMS']), new Set(['WALLS', '0']))], [
    '0', 'DIMS',
  ]);
  assert.deepEqual([...layerWalkReleaseAll(layers)], ['0']);
  assert.equal(layerWalkRowKept(layers[0], new Set()), true, 'the current layer is always kept');
  assert.equal(layerWalkRowKept(layers[1], new Set(['WALLS'])), true, 'checkbox = Always Show / kept');
  assert.equal(layerWalkRowKept(layers[2], new Set(['WALLS'])), false);
});

test('Select Unreferenced derives from used !== true and joins the keep-set', () => {
  const layers = [
    layer('0', { current: true, used: false }),
    layer('WALLS', { used: true }),
    layer('UNUSED', { used: false }),
    layer('MISSING'),
  ];
  assert.deepEqual(layerWalkUnreferencedNames(layers), ['0', 'UNUSED', 'MISSING']);
  assert.deepEqual([...layerWalkSelectUnreferenced(layers, new Set(['WALLS', 'GONE']))], [
    '0', 'WALLS', 'UNUSED', 'MISSING',
  ]);
  assert.deepEqual([...layerWalkUnreferencedNames([])], []);
  assert.deepEqual([...layerWalkSelectUnreferenced(null, null)], []);
  const allUsed = [layer('0', { current: true, used: true }), layer('WALLS', { used: true })];
  assert.deepEqual(layerWalkUnreferencedNames(allUsed), []);
});

test('Copy as Filter joins the kept names and Inspect targets the highlighted row', () => {
  const layers = [
    layer('0', { current: true }),
    layer('WALLS'),
    layer('DIMS'),
  ];
  assert.deepEqual(layerWalkKeptNames(layers, new Set(['DIMS'])), ['0', 'DIMS']);
  assert.equal(layerWalkCopyFilterText(layers, new Set(['DIMS'])), '0,DIMS');
  assert.equal(layerWalkCopyFilterText(layers, new Set()), '0');
  assert.equal(layerWalkCopyFilterText([], new Set()), null);
  assert.equal(layerWalkInspectTarget(layers, new Set(['DIMS', 'WALLS']))?.name, 'WALLS');
  assert.equal(layerWalkInspectTarget(layers, new Set(['GONE'])), null);
  assert.equal(layerWalkInspectTarget(layers, null), null);
});

test('Purge and Save Layer State use the real host command strings', () => {
  assert.equal(LAYER_WALK_PURGE_COMMAND, 'PURGE LAYER');
  assert.equal(LAYER_WALK_SAVE_STATE_PREFIX, 'LAYERSTATE SAVE ');
  assert.equal(layerWalkSaveStateCommand('Plan'), 'LAYERSTATE SAVE Plan');
  assert.equal(layerWalkSaveStateCommand('  Plan  '), 'LAYERSTATE SAVE Plan');
  assert.equal(layerWalkSaveStateCommand(''), null);
  assert.equal(layerWalkSaveStateCommand('bad\nname'), null);
  assert.equal(layerWalkSaveStateCommand(42), null);
});

test('the Filter wildcard validates locally and reuses the shared layer wildcard rule', () => {
  const rows = ['0', 'WALLS', 'inner wall', 'WALL-A', 'hatch', 'A+B', 'layer[1]']
    .map(name => layer(name));
  assert.equal(layerWalkFilterPatternValid(''), true);
  assert.equal(layerWalkFilterPatternValid('   '), true);
  assert.equal(layerWalkFilterPatternValid('A*'), true);
  assert.equal(layerWalkFilterPatternValid('*WALL*'), true);
  assert.equal(layerWalkFilterPatternValid('?'), true);
  assert.equal(layerWalkFilterPatternValid('~'), false, 'a lone ~ cannot compile');
  assert.equal(layerWalkFilterPatternValid('A\n*'), false, 'control characters are refused');

  assert.deepEqual(layerWalkFilterRows(rows, 'A*').map(row => row.name), ['A+B']);
  assert.deepEqual(layerWalkFilterRows(rows, '*wall*').map(row => row.name), ['WALLS', 'inner wall', 'WALL-A']);
  assert.deepEqual(layerWalkFilterRows(rows, '?').map(row => row.name), ['0']);
  assert.deepEqual(layerWalkFilterRows(rows, 'wall').map(row => row.name), ['WALLS', 'inner wall', 'WALL-A']);
  assert.deepEqual(layerWalkFilterRows(rows, '~W*').map(row => row.name), [
    '0', 'inner wall', 'hatch', 'A+B', 'layer[1]',
  ]);
  // An empty or invalid pattern never hides rows.
  assert.deepEqual(layerWalkFilterRows(rows, '').map(row => row.name), rows.map(row => row.name));
  assert.deepEqual(layerWalkFilterRows(rows, '~').map(row => row.name), rows.map(row => row.name));
  assert.deepEqual(layerWalkFilterRows(null, 'A*'), []);

  // Filter applies on top of the Search view; turning it off keeps Search.
  assert.deepEqual(layerWalkVisibleRows(rows, 'wall', false, 'A*').map(row => row.name), [
    'WALLS', 'inner wall', 'WALL-A',
  ]);
  assert.deepEqual(layerWalkVisibleRows(rows, 'wall', true, 'WALL-*').map(row => row.name), ['WALL-A']);
  assert.deepEqual(layerWalkVisibleRows(rows, '', false, '*wall*').map(row => row.name), rows.map(row => row.name));
  assert.deepEqual(layerWalkVisibleRows(rows, '', true, '~').map(row => row.name), rows.map(row => row.name));
  assert.deepEqual(layerWalkVisibleRows(rows, 'hatch', true, 'H*').map(row => row.name), ['hatch']);
});

test('session saved filters validate names, replace duplicates case-insensitively and notify once', () => {
  const store = createLayerWalkFilterStore();
  let notifications = 0;
  const unsubscribe = store.subscribe(() => { notifications += 1; });
  try {
    assert.deepEqual(store.getSnapshot(), []);
    assert.equal(layerWalkFilterNameValid(''), false);
    assert.equal(layerWalkFilterNameValid('  Walls  '), true);
    assert.equal(layerWalkFilterNameValid('bad\nname'), false);
    assert.deepEqual(store.save('', 'A*'), {
      kind: 'error', errorKey: 'layer_walk.filter_name_invalid',
    });
    assert.deepEqual(store.save('Walls', ''), {
      kind: 'error', errorKey: 'layer_walk.filter_pattern_invalid',
    });
    assert.deepEqual(store.save('Walls', '~'), {
      kind: 'error', errorKey: 'layer_walk.filter_pattern_invalid',
    });
    assert.equal(notifications, 0, 'a refused save never notifies');

    const first = store.save('  Walls  ', 'A*');
    assert.equal(first.kind, 'saved');
    assert.equal(first.replaced, false);
    assert.equal(first.filter.name, 'Walls');
    assert.equal(first.filter.pattern, 'A*');
    assert.equal(notifications, 1);
    const snapshot = store.getSnapshot();

    const updated = store.save('walls', '*WALL*');
    assert.equal(updated.kind, 'saved');
    assert.equal(updated.replaced, true);
    assert.deepEqual(store.getSnapshot().map(filter => [filter.name, filter.pattern]), [
      ['walls', '*WALL*'],
    ]);
    assert.notEqual(store.getSnapshot(), snapshot, 'a mutation publishes a new snapshot');
    assert.equal(notifications, 2);
    assert.equal(layerWalkFilterNamed(store.getSnapshot(), 'WALLS')?.pattern, '*WALL*');

    assert.equal(store.remove('missing'), false);
    assert.equal(notifications, 2);
    assert.equal(store.remove('WALLS'), true);
    assert.equal(notifications, 3);
    assert.deepEqual(store.getSnapshot(), []);
    store.clear();
    assert.equal(notifications, 3, 'clearing an empty list is a no-op');
    store.save('One', 'A*');
    assert.equal(notifications, 4);
  } finally {
    unsubscribe();
    store.clear();
  }

  // The exported session store keeps saved filters across dialog mounts.
  sessionLayerWalkFilters.clear();
  try {
    const saved = sessionLayerWalkFilters.save('Session', '*WALL*');
    assert.equal(saved.kind, 'saved');
    assert.equal(sessionLayerWalkFilters.getSnapshot().length, 1);
    assert.equal(sessionLayerWalkFilters.getSnapshot()[0].name, 'Session');
  } finally {
    sessionLayerWalkFilters.clear();
  }
});

test('the Layer List shortcut menu exposes all twelve real actions in official order', () => {
  const layers = [
    layer('0', { current: true, used: false }),
    layer('WALLS', { used: true }),
    layer('DIMS', { used: false }),
  ];
  assert.equal(LAYER_WALK_MENU_ORDER.length, 12);
  assert.deepEqual([...LAYER_WALK_MENU_ORDER], [
    LAYER_WALK_MENU_IDS.holdSelection,
    LAYER_WALK_MENU_IDS.releaseSelection,
    LAYER_WALK_MENU_IDS.releaseAll,
    LAYER_WALK_MENU_IDS.selectAll,
    LAYER_WALK_MENU_IDS.clearAll,
    LAYER_WALK_MENU_IDS.invertSelection,
    LAYER_WALK_MENU_IDS.selectUnreferenced,
    LAYER_WALK_MENU_IDS.saveLayerState,
    LAYER_WALK_MENU_IDS.inspect,
    LAYER_WALK_MENU_IDS.copyAsFilter,
    LAYER_WALK_MENU_IDS.saveCurrentFilter,
    LAYER_WALK_MENU_IDS.deleteCurrentFilter,
  ]);
  assert.deepEqual([...LAYER_WALK_MENU_PENDING_IDS], []);

  const model = layerWalkContextMenu({
    layers,
    selected: new Set(['0', 'WALLS']),
    highlighted: new Set(['DIMS']),
    filterPattern: 'A*',
    selectedFilter: 'Walls',
    savedFilters: [{ name: 'Walls', pattern: 'W*' }],
    busy: false,
    ready: true,
  });
  const items = model.sections.flatMap(section => section.items);
  assert.deepEqual(items.map(item => item.id), [...LAYER_WALK_MENU_ORDER]);
  for (const item of items) assert.equal(item.pendingKey, undefined, item.id);
  const byId = Object.fromEntries(items.map(item => [item.id, item]));
  assert.equal(byId[LAYER_WALK_MENU_IDS.holdSelection].enabled, true);
  assert.equal(byId[LAYER_WALK_MENU_IDS.releaseSelection].enabled, false);
  assert.equal(byId[LAYER_WALK_MENU_IDS.releaseAll].enabled, true);
  assert.equal(byId[LAYER_WALK_MENU_IDS.selectAll].enabled, true);
  assert.equal(byId[LAYER_WALK_MENU_IDS.clearAll].enabled, true);
  assert.equal(byId[LAYER_WALK_MENU_IDS.invertSelection].enabled, true);
  assert.equal(byId[LAYER_WALK_MENU_IDS.selectUnreferenced].enabled, true);
  assert.equal(byId[LAYER_WALK_MENU_IDS.saveLayerState].enabled, true);
  assert.equal(byId[LAYER_WALK_MENU_IDS.inspect].enabled, true);
  assert.equal(byId[LAYER_WALK_MENU_IDS.copyAsFilter].enabled, true);
  assert.equal(byId[LAYER_WALK_MENU_IDS.saveCurrentFilter].enabled, true);
  assert.equal(byId[LAYER_WALK_MENU_IDS.deleteCurrentFilter].enabled, true);

  const releasing = layerWalkContextMenu({
    layers,
    selected: new Set(['0', 'WALLS']),
    highlighted: new Set(['WALLS']),
  });
  const releasingItems = Object.fromEntries(
    releasing.sections.flatMap(section => section.items).map(item => [item.id, item]),
  );
  assert.equal(releasingItems[LAYER_WALK_MENU_IDS.releaseSelection].enabled, true);
  assert.equal(releasingItems[LAYER_WALK_MENU_IDS.holdSelection].enabled, false);

  const allKept = layerWalkContextMenu({
    layers,
    selected: new Set(layers.map(row => row.name)),
    highlighted: new Set(['WALLS']),
  });
  const allItems = Object.fromEntries(
    allKept.sections.flatMap(section => section.items).map(item => [item.id, item]),
  );
  assert.equal(allItems[LAYER_WALK_MENU_IDS.selectAll].enabled, false);
  assert.equal(allItems[LAYER_WALK_MENU_IDS.holdSelection].enabled, false);
  assert.equal(allItems[LAYER_WALK_MENU_IDS.releaseSelection].enabled, true);

  // The derived actions disable honestly when they have nothing to act on.
  const usedLayers = [layer('0', { current: true, used: true }), layer('WALLS', { used: true })];
  const derivedOff = layerWalkContextMenu({
    layers: usedLayers,
    selected: new Set(['0']),
    highlighted: new Set(),
    filterPattern: '',
    savedFilters: [],
  });
  const derivedItems = Object.fromEntries(
    derivedOff.sections.flatMap(section => section.items).map(item => [item.id, item]),
  );
  assert.equal(derivedItems[LAYER_WALK_MENU_IDS.selectUnreferenced].enabled, false);
  assert.equal(derivedItems[LAYER_WALK_MENU_IDS.inspect].enabled, false);
  assert.equal(derivedItems[LAYER_WALK_MENU_IDS.saveCurrentFilter].enabled, false);
  assert.equal(derivedItems[LAYER_WALK_MENU_IDS.deleteCurrentFilter].enabled, false);
  assert.equal(derivedItems[LAYER_WALK_MENU_IDS.saveLayerState].enabled, true);
  assert.equal(derivedItems[LAYER_WALK_MENU_IDS.copyAsFilter].enabled, true);

  const invalidFilter = layerWalkContextMenu({
    layers,
    selected: new Set(['0']),
    highlighted: new Set(['DIMS']),
    filterPattern: '~',
  });
  assert.equal(
    invalidFilter.sections.flatMap(section => section.items)
      .find(item => item.id === LAYER_WALK_MENU_IDS.saveCurrentFilter)?.enabled,
    false,
  );

  for (const context of [
    { layers, selected: new Set(['0', 'WALLS']), highlighted: new Set(['DIMS']), busy: true },
    { layers, selected: new Set(['0', 'WALLS']), highlighted: new Set(['DIMS']), ready: false },
  ]) {
    const disabled = layerWalkContextMenu(context);
    assert.equal(
      disabled.sections.flatMap(section => section.items).every(item => item.enabled === false),
      true,
      'busy or not-ready disables every action',
    );
  }
});

test('the Layer Walk dialog mounts through the shared chrome surface and keys exist', async () => {
  const dialog = await readModule('components/LayerWalkDialog.tsx');
  const model = await readModule('layers/layer-walk.ts');
  const filterModel = await readModule('layers/layer-walk-filter.ts');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('sharedLayersStore()'));
  assert.ok(dialog.includes('layerWalkCommand(keepNames)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes('await store.load()'));
  assert.ok(dialog.includes("import './layer-walk.css'"));
  assert.ok(dialog.includes("t('layer_walk.title_count', { count: state.layers.length })"));
  assert.ok(dialog.includes('layerWalkContextMenu({'));
  assert.ok(dialog.includes('ContextMenu'));
  assert.ok(dialog.includes('onContextMenu'));
  assert.ok(dialog.includes('LAYER_WALK_MENU_IDS.holdSelection'));
  assert.ok(dialog.includes('LAYER_WALK_MENU_IDS.releaseSelection'));
  assert.ok(dialog.includes('LAYER_WALK_MENU_IDS.invertSelection'));
  assert.ok(dialog.includes('layerWalkInvertSelection'));
  assert.ok(dialog.includes('layerWalkRowKept'));
  assert.ok(dialog.includes("t('layer_walk.always_show')"));
  assert.ok(dialog.includes('onDoubleClick'));
  assert.ok(dialog.includes("'*'"));
  assert.ok(dialog.includes('restoreOnExit'));
  assert.ok(dialog.includes("t('layer_walk.restore_on_exit')"));
  assert.ok(dialog.includes('useState(LAYER_WALK_RESTORE_ON_EXIT_DEFAULT)'));
  assert.ok(dialog.includes('setRestoreOnExit(event.target.checked)'));
  assert.ok(dialog.includes('layerWalkCloseAction({'));
  assert.ok(dialog.includes('layerWalkApplyNeedsRestore(state.layers, keepNames)'));
  assert.ok(dialog.includes('LAYER_WALK_RESTORE_COMMAND'));
  assert.ok(dialog.includes("t('layer_walk.restore_failed')"));
  assert.ok(dialog.includes('requestClose'));
  assert.ok(dialog.includes('restoreNow'));
  assert.ok(dialog.includes("t('layer_walk.invert_selection')"));
  assert.ok(dialog.includes("t('layer_walk.select_objects')"));
  assert.ok(dialog.includes("t('layer_walk.purge')"));
  assert.ok(dialog.includes('data-pending="true"'));
  // Real Filter, Purge, Save Layer State, Copy as Filter, Select Unreferenced, Inspect.
  assert.ok(dialog.includes('layerWalkVisibleRows'));
  assert.ok(dialog.includes('layerWalkFilterPatternValid'));
  assert.ok(dialog.includes('sessionLayerWalkFilters'));
  assert.ok(dialog.includes('filterEnabled'));
  assert.ok(dialog.includes('filterPattern'));
  assert.ok(dialog.includes("t('layer_walk.filter')"));
  assert.ok(dialog.includes("t('layer_walk.filter_invalid')"));
  assert.ok(dialog.includes("t('layer_walk.filter_list')"));
  assert.ok(dialog.includes('applySavedFilter'));
  assert.ok(dialog.includes('LAYER_WALK_PURGE_COMMAND'));
  assert.ok(dialog.includes('PURGE LAYER'));
  assert.ok(dialog.includes("t('layer_walk.purge_confirm')"));
  assert.ok(dialog.includes('layerWalkSaveStateCommand'));
  assert.ok(dialog.includes('LAYERSTATE SAVE'));
  assert.ok(dialog.includes('readLayerStates'));
  assert.ok(dialog.includes('writeClipboardText'));
  assert.ok(dialog.includes('layerWalkCopyFilterText'));
  assert.ok(dialog.includes('layerWalkSelectUnreferenced'));
  assert.ok(dialog.includes('layerWalkUnreferencedNames'));
  assert.ok(dialog.includes('layerWalkInspectTarget'));
  assert.equal(dialog.includes("t('layer_walk.inspect_reference')"), false);
  assert.equal(dialog.includes("t('layer_walk.inspect_used')"), false);
  assert.equal(dialog.includes("t('layer_walk.inspect_unreferenced')"), false);
  assert.ok(dialog.includes('layerAttributes(inspectLayer)'));
  assert.equal(dialog.includes("t('layer_walk.inspect_hint')"), false);
  assert.ok(dialog.includes("t('layer_walk.select_objects_pending')"));
  assert.equal(dialog.includes("t('layer_walk.pending_placeholders')"), false);
  assert.equal(dialog.includes('layer-walk__hint'), false, 'no long body explanation');
  assert.equal(dialog.includes('layer-walk__pending-note'), false, 'no pending placeholder note');
  assert.equal(dialog.includes('layer-walk__inspect-hint'), false, 'no inspect implementation note');
  assert.ok(dialog.includes("title={t('layer_walk.hint')}"), 'Apply carries the short behavior tooltip');
  assert.match(
    dialog,
    /disabled\s+data-pending="true"\s+title=\{t\('layer_walk\.select_objects_pending'\)\}/,
  );
  assert.equal(dialog.includes("t('layer_walk.filter_pending')"), false);
  assert.equal(dialog.includes("t('host.poll_not_ready')"), false, 'no host implementation wording');
  // Clicking a row name only highlights the row; Apply stays the explicit commit.
  const rowButtonStart = dialog.indexOf('className="layer-walk__name-button"');
  assert.ok(rowButtonStart >= 0);
  const rowButton = dialog.slice(rowButtonStart, dialog.indexOf('</button>', rowButtonStart));
  assert.ok(rowButton.includes('onClick={event => selectRow(layer.name, event)}'));
  assert.equal(rowButton.includes('apply()'), false);
  assert.equal(rowButton.includes('submitCommand'), false);
  assert.ok(model.includes("export const LAYER_WALK_PURGE_COMMAND = 'PURGE LAYER';"));
  assert.ok(model.includes("export const LAYER_WALK_SAVE_STATE_PREFIX = 'LAYERSTATE SAVE ';"));
  assert.ok(filterModel.includes('export function createLayerWalkFilterStore'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK in dialog');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(model), false, 'no hardcoded CJK in model');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(filterModel), false, 'no hardcoded CJK in filter model');
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly layerWalk: boolean'));
  assert.ok(surfaces.includes('export function openLayerWalk()'));
  assert.ok(surfaces.includes('export function closeLayerWalk()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('{state.layerWalk ? <LayerWalkDialog onClose={closeLayerWalk} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openLayerWalk,'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'layerWalk': openLayerWalk(); break;"));
  for (const catalog of [zh, en]) {
    for (const key of ['layer_walk.title', 'layer_walk.hint', 'layer_walk.current_layer',
      'layer_walk.title_count', 'layer_walk.layer_list', 'layer_walk.invert_selection',
      'layer_walk.always_show', 'layer_walk.restore_on_exit', 'layer_walk.restore_on_exit_hint',
      'layer_walk.filter', 'layer_walk.filter_placeholder', 'layer_walk.filter_input',
      'layer_walk.filter_hint', 'layer_walk.filter_invalid', 'layer_walk.filter_list',
      'layer_walk.filter_list_empty', 'layer_walk.filter_name_label',
      'layer_walk.filter_name_placeholder', 'layer_walk.filter_name_invalid',
      'layer_walk.filter_pattern_invalid', 'layer_walk.filter_apply_aria',
      'layer_walk.filter_saved', 'layer_walk.filter_updated', 'layer_walk.filter_deleted',
      'layer_walk.filter_delete_failed', 'layer_walk.unreferenced_count',
      'layer_walk.unreferenced_selected', 'layer_walk.unreferenced_none',
      'layer_walk.purge', 'layer_walk.purge_confirm', 'layer_walk.purge_removed',
      'layer_walk.purge_none', 'layer_walk.purge_failed', 'layer_walk.purge_unavailable',
      'layer_walk.layer_state_name_label', 'layer_walk.layer_state_name_placeholder',
      'layer_walk.layer_state_name_invalid', 'layer_walk.layer_state_unavailable',
      'layer_walk.copy_filter_done', 'layer_walk.copy_filter_failed', 'layer_walk.copy_filter_empty',
      'layer_walk.inspect_title', 'layer_walk.inspect_close',
      'layer_walk.restore_failed',
      'layer_walk.select_objects', 'layer_walk.select_objects_pending',
      'layer_walk.menu.hold_selection', 'layer_walk.menu.release_selection',
      'layer_walk.menu.release_all', 'layer_walk.menu.select_all',
      'layer_walk.menu.clear_all', 'layer_walk.menu.invert_selection',
      'layer_walk.menu.select_unreferenced', 'layer_walk.menu.save_layer_state',
      'layer_walk.menu.inspect', 'layer_walk.menu.copy_as_filter',
      'layer_walk.menu.save_current_filter', 'layer_walk.menu.delete_current_filter',
      'layer_walk.override_count', 'layer_walk.hidden', 'layer_walk.select_all',
      'layer_walk.clear_all', 'layer_walk.apply', 'layer_walk.restore',
      'layer_walk.error.none', 'layer_walk.error.name', 'layer_walk.error.failed',
      'layers.states.saved', 'layers.states.write_failed', 'layers.states.name_empty',
      'layers.states.read_failed', 'layers.color', 'layers.color.aci', 'layers.linetype',
      'layers.lineweight', 'layers.transparency', 'layers.current',
      'layers.overridden_marker', 'layers.locked', 'layers.frozen', 'layers.off',
      'layers.no_plot', 'tool.cancel', 'draw.kind.laywalk', 'draw.kind.laywalk.hint']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.match(en['layer_walk.title_count'], /\{count\}/);
  assert.match(en['layer_walk.title_count'], /layers/i);
  assert.match(en['layer_walk.filter_apply_aria'], /\{name\}/);
  assert.match(en['layer_walk.filter_apply_aria'], /\{pattern\}/);
  assert.match(zh['layer_walk.filter_apply_aria'], /\{name\}/);
  assert.match(zh['layer_walk.filter_apply_aria'], /\{pattern\}/);
});

test('Inspect aligns to official layer-table attributes without the non-official object count', async () => {
  const dialog = await readModule('components/LayerWalkDialog.tsx');
  assert.ok(dialog.includes('layerAttributes(inspectLayer)'));
  assert.equal(dialog.includes("t('layer_walk.inspect_reference')"), false);
  assert.equal(dialog.includes("t('layer_walk.inspect_used')"), false);
  assert.equal(dialog.includes("t('layer_walk.inspect_unreferenced')"), false);
  for (const catalog of [zh, en]) {
    for (const key of [
      'layer_walk.inspect_reference',
      'layer_walk.inspect_used',
      'layer_walk.inspect_unreferenced',
      'layer_walk.inspect_hint',
    ]) {
      assert.equal(key in catalog, false, key);
    }
  }
  assert.equal(dialog.includes('layer-walk__inspect-hint'), false);
});

test('Layer Walk copy is short, user-facing and free of development wording', () => {
  const devTone = /auto\s*cad|2024|this build|not model|placeholder|\(pending\)|\bhost\b|\bbuild\b/i;
  for (const catalog of [zh, en]) {
    for (const [key, value] of Object.entries(catalog)) {
      if (!key.startsWith('layer_walk.')) continue;
      assert.equal(devTone.test(value), false, `${key}: ${value}`);
      assert.ok(value.length <= 120, `${key} stays short`);
    }
    for (const key of [
      'layer_walk.inspect_hint', 'layer_walk.pending_placeholders', 'layer_walk.filter_pending',
      'layer_walk.menu.pending.copy_as_filter', 'layer_walk.menu.pending.delete_current_filter',
      'layer_walk.menu.pending.inspect', 'layer_walk.menu.pending.save_current_filter',
      'layer_walk.menu.pending.save_layer_state', 'layer_walk.menu.pending.select_unreferenced',
    ]) {
      assert.equal(key in catalog, false, `drops stale ${key}`);
    }
  }
  assert.match(zh['layer_walk.hint'], /应用/);
  assert.match(en['layer_walk.hint'], /Apply/);
  assert.equal(zh['layer_walk.select_objects_pending'], '当前不可用');
  assert.equal(en['layer_walk.select_objects_pending'], 'Unavailable');
  assert.ok(en['layer_walk.restore_on_exit_hint'].length <= 80, 'the Restore on Exit tooltip stays short');
  assert.equal(/LAYUNISO|宿主|host|build/i.test(
    zh['layer_walk.restore_on_exit_hint'] + en['layer_walk.restore_on_exit_hint'],
  ), false);
});
