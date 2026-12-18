// Layer Walk dialog model + bare LAYWALK selector contract.
//
// The Rust command lane remains the authority for the override write and the
// active-layer rule; this suite pins the local keep-set, command grammar and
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
  LAYER_WALK_RESTORE_COMMAND,
  isLayerWalkDialogCommand,
  layerWalkCommand,
  layerWalkContextMenu,
  layerWalkErrorKey,
  layerWalkHoldSelection,
  layerWalkInitialSelection,
  layerWalkInvertSelection,
  layerWalkReleaseAll,
  layerWalkReleaseSelection,
  layerWalkRowKept,
  layerWalkSelectedNames,
} from '../src/layers/layer-walk.ts';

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

test('the Layer List shortcut menu exposes real keep-set actions and disabled pending entries', () => {
  const layers = [
    layer('0', { current: true }),
    layer('WALLS'),
    layer('DIMS'),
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
  assert.deepEqual([...LAYER_WALK_MENU_PENDING_IDS], LAYER_WALK_MENU_ORDER.slice(6));

  const model = layerWalkContextMenu({
    layers,
    selected: new Set(['0', 'WALLS']),
    highlighted: new Set(['DIMS']),
    busy: false,
    ready: true,
  });
  const items = model.sections.flatMap(section => section.items);
  assert.deepEqual(items.map(item => item.id), [...LAYER_WALK_MENU_ORDER]);
  const byId = Object.fromEntries(items.map(item => [item.id, item]));
  assert.equal(byId[LAYER_WALK_MENU_IDS.holdSelection].enabled, true);
  assert.equal(byId[LAYER_WALK_MENU_IDS.releaseSelection].enabled, false);
  assert.equal(byId[LAYER_WALK_MENU_IDS.releaseAll].enabled, true);
  assert.equal(byId[LAYER_WALK_MENU_IDS.selectAll].enabled, true);
  assert.equal(byId[LAYER_WALK_MENU_IDS.clearAll].enabled, true);
  assert.equal(byId[LAYER_WALK_MENU_IDS.invertSelection].enabled, true);
  for (const id of LAYER_WALK_MENU_PENDING_IDS) {
    assert.equal(byId[id].enabled, false, id);
    assert.equal(byId[id].pendingKey, id.replace('.menu.', '.menu.pending.'), id);
  }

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

  const busy = layerWalkContextMenu({
    layers,
    selected: new Set(['0', 'WALLS']),
    highlighted: new Set(['DIMS']),
    busy: true,
  });
  const busyItems = busy.sections.flatMap(section => section.items).slice(0, 6);
  assert.equal(busyItems.every(item => item.enabled === false), true, 'a write in flight disables local edits');
  const notReady = layerWalkContextMenu({ layers, ready: false, highlighted: new Set(['DIMS']) });
  assert.equal(notReady.sections.flatMap(section => section.items).slice(0, 6).every(item => item.enabled === false), true);
});

test('the Layer Walk dialog mounts through the shared chrome surface and keys exist', async () => {
  const dialog = await readModule('components/LayerWalkDialog.tsx');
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
  assert.ok(dialog.includes('requestClose'));
  assert.ok(dialog.includes('restoreNow'));
  assert.ok(dialog.includes("t('layer_walk.invert_selection')"));
  assert.ok(dialog.includes("t('layer_walk.filter_pending')"));
  assert.ok(dialog.includes("t('layer_walk.pending_placeholders')"));
  assert.ok(dialog.includes("t('layer_walk.select_objects')"));
  assert.ok(dialog.includes("t('layer_walk.purge')"));
  assert.ok(dialog.includes('data-pending="true"'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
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
      'layer_walk.filter', 'layer_walk.filter_pending', 'layer_walk.select_objects',
      'layer_walk.purge', 'layer_walk.pending_placeholders',
      'layer_walk.menu.hold_selection', 'layer_walk.menu.release_selection',
      'layer_walk.menu.release_all', 'layer_walk.menu.select_all',
      'layer_walk.menu.clear_all', 'layer_walk.menu.invert_selection',
      'layer_walk.menu.select_unreferenced', 'layer_walk.menu.save_layer_state',
      'layer_walk.menu.inspect', 'layer_walk.menu.copy_as_filter',
      'layer_walk.menu.save_current_filter', 'layer_walk.menu.delete_current_filter',
      'layer_walk.menu.pending.select_unreferenced', 'layer_walk.menu.pending.save_layer_state',
      'layer_walk.menu.pending.inspect', 'layer_walk.menu.pending.copy_as_filter',
      'layer_walk.menu.pending.save_current_filter', 'layer_walk.menu.pending.delete_current_filter',
      'layer_walk.override_count', 'layer_walk.hidden', 'layer_walk.select_all',
      'layer_walk.clear_all', 'layer_walk.apply', 'layer_walk.restore',
      'layer_walk.error.none', 'layer_walk.error.name', 'layer_walk.error.failed',
      'draw.kind.laywalk', 'draw.kind.laywalk.hint']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.match(en['layer_walk.title_count'], /\{count\}/);
  assert.match(en['layer_walk.title_count'], /layers/i);
});
