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
  LAYER_WALK_RESTORE_COMMAND,
  isLayerWalkDialogCommand,
  layerWalkCommand,
  layerWalkErrorKey,
  layerWalkInitialSelection,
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

test('the Layer Walk dialog mounts through the shared chrome surface and keys exist', async () => {
  const dialog = await readModule('components/LayerWalkDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('sharedLayersStore()'));
  assert.ok(dialog.includes('layerWalkCommand(keepNames)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes('await store.load()'));
  assert.ok(dialog.includes("import './layer-walk.css'"));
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
      'layer_walk.override_count', 'layer_walk.hidden', 'layer_walk.select_all',
      'layer_walk.clear_all', 'layer_walk.apply', 'layer_walk.restore',
      'layer_walk.error.none', 'layer_walk.error.name', 'layer_walk.error.failed',
      'draw.kind.laywalk', 'draw.kind.laywalk.hint']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});
