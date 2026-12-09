// Layers palette contract (spec F03), UI half.
//
// Pure-function tests for the wire normalisation, the projections and the
// single-flight mutation store, plus source assertions for the parts that only
// exist as markup (the `LAYER` selector's interception, the docked mount, the
// catalog-only copy). No jsdom: the store is a plain object, so its behaviour is
// exercised with a fake `invoke` instead of a rendered tree.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  ackAdmitted,
  createLayer,
  CREATE_LAYER_COMMAND,
  createLayersStore,
  deleteLayer,
  DELETE_LAYER_COMMAND,
  EMPTY_LAYERS_ANSWER,
  EMPTY_LAYERS_STATE,
  errorCode,
  filterLayers,
  isLayersCommand,
  isWaitingError,
  LAYERS_COMMAND,
  LAYER_READ_DELAY_MS,
  layerNameHash,
  layerTone,
  nextFocusIndex,
  overrideCount,
  parseLayersAnswer,
  refreshLayers,
  renameLayer,
  RENAME_LAYER_COMMAND,
  RESTORE_LAYERS_COMMAND,
  restoreLayers,
  SET_ACTIVE_LAYER_COMMAND,
  setActiveLayer,
  SET_LAYER_VISIBLE_COMMAND,
  setLayerVisible,
  visibleLayers,
  WAITING_CODE,
} from '../src/layers/layers.ts';
import { DEFAULT_LAYER_NAME, deletableLayer, layerErrorKey } from '../src/layers/layer-labels.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import { offeredItems, PALETTE_COMMANDS } from '../src/ribbon/ribbon-model.ts';
import { readCatalog, readCss, readModule, readShellSource } from './helpers.ts';

/**
 * One layer row as the host sends it.
 *
 * Every field is present, exactly like the Rust `CadLayer` (the attributes are
 * display/edit inputs, never behaviour — see `layers-wire.test.ts` for their
 * normalisation contracts).
 */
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

/** One `cad_layers` answer. */
function answer(layers, extra = {}) {
  return { layers, active: null, overridden: 0, ...extra };
}

/** A promise plus its settle handle, for the in-flight tests. */
function deferred() {
  let resolve;
  const promise = new Promise(res => { resolve = res; });
  return { promise, resolve };
}

// --- the selector -------------------------------------------------------



test('a refused mutation keeps the previous list and reports the real reason', async () => {
  const calls = [];
  const store = createLayersStore(async (command) => {
    calls.push(command);
    if (command === SET_LAYER_VISIBLE_COMMAND) throw new Error('layer.unknown: WALLS');
    if (command === LAYERS_COMMAND) return answer([row('0'), row('WALLS')], { overridden: 0 });
    throw new Error(`unexpected ${command}`);
  }, { wait: () => Promise.resolve() });
  await store.load();
  calls.length = 0;
  const result = await store.setVisible('WALLS', false);
  assert.deepEqual(result, { kind: 'error', reason: 'layer.unknown: WALLS' });
  const state = store.getState();
  assert.equal(state.layers.length, 2, 'no row is dropped on a refusal');
  assert.equal(state.busy, false);
  assert.deepEqual(state.error, { kind: 'mutation', reason: 'layer.unknown: WALLS' });
  assert.deepEqual(calls, [SET_LAYER_VISIBLE_COMMAND], 'a refused call is not read back');
});

test('restore and set-current ride the same single-flight path, and the read owns the count', async () => {
  const calls = [];
  let overridden = 0;
  let active = null;
  const store = createLayersStore(async (command, args) => {
    calls.push([command, args]);
    if (command === RESTORE_LAYERS_COMMAND) {
      overridden = 0;
      return { accepted: true };
    }
    if (command === SET_ACTIVE_LAYER_COMMAND) {
      active = args.name;
      return { accepted: true };
    }
    if (command === LAYERS_COMMAND) {
      return answer(
        [row('0', { current: active === '0' }), row('WALLS', { current: active === 'WALLS' })],
        { active, overridden },
      );
    }
    throw new Error(`unexpected ${command}`);
  }, { wait: () => Promise.resolve() });
  await store.load();
  assert.equal(store.getState().overridden, 0);

  overridden = 2;
  await store.load();
  assert.equal(store.getState().overridden, 2);
  await store.restore();
  assert.equal(store.getState().overridden, 0, 'the count comes from the read-back');
  assert.deepEqual(calls.at(-2), [RESTORE_LAYERS_COMMAND, undefined]);
  assert.equal(calls.at(-1)[0], LAYERS_COMMAND);

  await store.setActive('WALLS');
  assert.equal(store.getState().active, 'WALLS');
  assert.equal(store.getState().layers.find(layer => layer.name === 'WALLS').current, true);
  assert.deepEqual(calls.at(-2), [SET_ACTIVE_LAYER_COMMAND, { name: 'WALLS' }]);
});

test('reads are serialised, so a document change during a read still gets its own read', async () => {
  const gate = deferred();
  const calls = [];
  const store = createLayersStore(async (command) => {
    calls.push(command);
    if (calls.length === 1) return gate.promise;
    return answer([row('WALLS')]);
  });
  const first = store.load();
  const second = store.load();
  assert.equal(calls.length, 1, 'the second read waits for the first');
  gate.resolve(answer([row('0')]));
  await Promise.all([first, second]);
  assert.equal(calls.length, 2);
  assert.deepEqual(store.getState().layers.map(layer => layer.name), ['WALLS'],
    'the newest answer wins');
});

test('the empty state is the documented shape', () => {
  assert.deepEqual({ ...EMPTY_LAYERS_STATE }, {
    phase: 'idle', layers: [], active: null, overridden: 0, busy: false, error: null,
  });
});

// --- the structural layer writes (create / rename / delete) -------------

test('the three table writes send their own command and payload', async () => {
  assert.equal(CREATE_LAYER_COMMAND, 'cad_create_layer');
  assert.equal(RENAME_LAYER_COMMAND, 'cad_rename_layer');
  assert.equal(DELETE_LAYER_COMMAND, 'cad_delete_layer');

  const calls = [];
  const ok = async (command, args) => { calls.push([command, args]); return { accepted: true }; };
  assert.deepEqual(await createLayer(ok, 'DOORS'), { kind: 'ok' });
  assert.deepEqual(await renameLayer(ok, 'DOORS', 'PARTITIONS'), { kind: 'ok' });
  assert.deepEqual(await deleteLayer(ok, 'PARTITIONS'), { kind: 'ok' });
  assert.deepEqual(calls, [
    [CREATE_LAYER_COMMAND, { name: 'DOORS' }],
    [RENAME_LAYER_COMMAND, { layer: 'DOORS', name: 'PARTITIONS' }],
    [DELETE_LAYER_COMMAND, { layer: 'PARTITIONS' }],
  ]);

  // An unaddressable row or a nameless create never reaches the host.
  const unreachable = async () => { throw Error('reached IPC'); };
  assert.deepEqual(await createLayer(unreachable, ''), { kind: 'invalid' });
  assert.deepEqual(await renameLayer(unreachable, '', 'X'), { kind: 'invalid' });
  assert.deepEqual(await renameLayer(unreachable, 'X', ''), { kind: 'invalid' });
  assert.deepEqual(await deleteLayer(unreachable, ''), { kind: 'invalid' });

  // The database's own refusals travel untouched.
  const refusing = async () => { throw new Error('layer.duplicate_name: this drawing already has a layer named \'WALLS\''); };
  const refused = await createLayer(refusing, 'walls');
  assert.equal(refused.kind, 'error');
  assert.equal(errorCode(refused.reason), 'layer.duplicate_name');
});

test('create, rename and delete re-read the host instead of inventing a row', async () => {
  const log = [];
  let rows = [row('0', { current: true }), row('WALLS', { overridden: true })];
  let applyOnHost = true;
  const store = createLayersStore(async (command, args) => {
    log.push([command, args]);
    if (command === CREATE_LAYER_COMMAND) {
      if (applyOnHost) rows = [...rows, row(args.name, { databaseVisible: true })];
      return { accepted: true };
    }
    if (command === RENAME_LAYER_COMMAND) {
      if (applyOnHost) {
        rows = rows.map(layer => layer.name === args.layer
          ? { ...layer, name: args.name }
          : layer);
      }
      return { accepted: true };
    }
    if (command === DELETE_LAYER_COMMAND) {
      if (applyOnHost) rows = rows.filter(layer => layer.name !== args.layer);
      return { accepted: true };
    }
    if (command === LAYERS_COMMAND) {
      return answer(rows, { active: '0', overridden: overrideCount(rows) });
    }
    throw new Error(`unexpected ${command}`);
  }, { wait: async () => { log.push('tick'); } });
  await store.load();
  log.length = 0;

  assert.deepEqual(await store.createLayer('DOORS'), { kind: 'ok' });
  assert.deepEqual(log, [[CREATE_LAYER_COMMAND, { name: 'DOORS' }], 'tick', [LAYERS_COMMAND, undefined]],
    'the ack is a queue, so the row arrives with the read-back');
  assert.deepEqual(store.getState().layers.map(layer => layer.name), ['0', 'WALLS', 'DOORS']);

  log.length = 0;
  await store.renameLayer('WALLS', 'PARTITIONS');
  assert.deepEqual(store.getState().layers.map(layer => layer.name), ['0', 'PARTITIONS', 'DOORS']);
  assert.equal(store.getState().layers.find(layer => layer.name === 'WALLS'), undefined,
    'the old name is gone');
  // Renaming never clears the session's temporary override.
  assert.equal(store.getState().layers.find(layer => layer.name === 'PARTITIONS').overridden, true);
  assert.equal(store.getState().overridden, 1);

  log.length = 0;
  await store.deleteLayer('DOORS');
  assert.deepEqual(store.getState().layers.map(layer => layer.name), ['0', 'PARTITIONS']);
  assert.equal(store.getState().active, '0', 'the active layer comes from the read-back');

  // A host that has not applied the write yet gets exactly one follow-up read,
  // and the panel then shows the host's own answer — never the requested one.
  applyOnHost = false;
  log.length = 0;
  await store.createLayer('MISSING');
  assert.deepEqual(log.map(entry => (Array.isArray(entry) ? entry[0] : entry)),
    [CREATE_LAYER_COMMAND, 'tick', LAYERS_COMMAND, 'tick', LAYERS_COMMAND]);
  assert.equal(store.getState().layers.some(layer => layer.name === 'MISSING'), false);
});

test('a refused delete keeps every row and reports the stable reason', async () => {
  const calls = [];
  let refusal = 'layer.in_use: layer \'WALLS\' (id 2) is still referenced by 4 entities; not deleted';
  const store = createLayersStore(async (command) => {
    calls.push(command);
    if (command === DELETE_LAYER_COMMAND) throw new Error(refusal);
    if (command === LAYERS_COMMAND) return answer([row('0', { current: true }), row('WALLS')]);
    throw new Error(`unexpected ${command}`);
  }, { wait: () => Promise.resolve() });
  await store.load();
  calls.length = 0;

  const refused = await store.deleteLayer('WALLS');
  assert.equal(refused.kind, 'error');
  assert.equal(errorCode(refused.reason), 'layer.in_use');
  assert.deepEqual(calls, [DELETE_LAYER_COMMAND], 'a refused write is not read back');
  assert.equal(store.getState().layers.length, 2, 'no row is dropped on a refusal');
  assert.deepEqual(store.getState().error, { kind: 'mutation', reason: refused.reason });
  assert.equal(store.getState().busy, false);

  // Deleting the default layer is refused for its own reason.
  refusal = 'layer.default_undeletable: layer \'0\' is the drawing\'s default layer and cannot be deleted';
  const zero = await store.deleteLayer('0');
  assert.equal(errorCode(zero.reason), 'layer.default_undeletable');
  assert.equal(store.getState().layers.length, 2);
});

test('the structural writes are single flight and never send a nameless request', async () => {
  const gate = deferred();
  const calls = [];
  const store = createLayersStore(async (command) => {
    calls.push(command);
    if (command === CREATE_LAYER_COMMAND) return gate.promise;
    if (command === LAYERS_COMMAND) return answer([row('0', { current: true })]);
    throw new Error(`unexpected ${command}`);
  }, { wait: () => Promise.resolve() });
  await store.load();

  const first = store.createLayer('DOORS');
  assert.deepEqual(await store.renameLayer('0', 'ROOT'), { kind: 'busy' },
    'the window covers the queued write and its read-back');
  gate.resolve({ accepted: true });
  assert.deepEqual(await first, { kind: 'ok' });
  assert.equal(calls.filter(command => command === CREATE_LAYER_COMMAND).length, 1);
  assert.deepEqual(await store.createLayer(''), { kind: 'invalid' });
  assert.deepEqual(await store.deleteLayer(''), { kind: 'invalid' });
});

// --- source / catalog assertions ---------------------------------------

test('the palette floats in the palette layer and is opened by a shell action', async () => {
  const workspace = await readModule('components/Workspace.tsx');
  assert.ok(workspace.includes("import { LayersPalette } from './LayersPalette.tsx';"));
  assert.ok(workspace.includes('const showLayers = palettesAvailable && Boolean(shell.layersOpen);'));
  assert.match(workspace, /\{showLayers \? \(\s*<PaletteWindow windowKey="layers"[^>]*>\s*<LayersPalette \/>\s*<\/PaletteWindow>\s*\) : null\}/);
  // It is no longer part of the left dock: the dock belongs to the start screen
  // alone, so opening LAYER never changes the partition rect.
  assert.ok(workspace.includes('const leftOpen = showStart;'));
  assert.ok(!workspace.includes('const leftOpen = showStart ||'));

  const app = await readShellSource();
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("import { isLayersCommand } from '../layers/layers.ts';"));
  assert.ok(app.includes('const [layersOpen, setLayersOpen] = useState(false);'),
    'closed by default, so the start page keeps its geometry');
  assert.ok(app.includes('const [layersFocus, setLayersFocus] = useState(0);'));
  assert.ok(app.includes('setLayersFocus(value => value + 1)'), 'a repeat LAYER re-focuses and re-reads');
  assert.ok(app.includes('layersOpen,'));
  assert.ok(app.includes('toggleLayers: () => setLayersOpen(value => !value)'));
  // The selector is intercepted before the in-flight guard, like OPTIONS/PROPERTIES.
  const intercept = selectors.indexOf('isLayersCommand(text)');
  assert.ok(intercept > 0);
  assert.ok(app.indexOf('runLocalSelector(text') < app.indexOf('submitting.current = true'));

  // The close control lives in the header-tools component.
  const palette = `${await readModule('components/LayersPalette.tsx')}\n${await readModule('components/LayersPaletteTools.tsx')}`;
  assert.ok(palette.includes('useSyncExternalStore'), 'the panel subscribes to the store, not to polls');
  assert.ok(palette.includes("shell.runCommand('LAYERCLOSE')"), 'it closes through the LAYERCLOSE command');
  assert.ok(palette.includes('shell.layersFocus'), 'a repeat LAYER focuses and re-reads it');
  assert.ok(palette.includes('shell.documentLabel'), 'a new document re-reads the table');
  // No modal and no backdrop: the floating window never gates the drawing, so
  // the CAD partition keeps its pointer input outside the window.
  assert.equal(palette.includes('position: fixed'), false);
  assert.equal(palette.includes('role="dialog"'), false);
  assert.equal(palette.includes('aria-modal'), false);
});

test('LAYER is not offered as a ribbon affordance on a carrier without palettes', () => {
  // The layer-state commands ride the same carrier filter: a carrier that never
  // renders the layers palette has no surface for the isolation, previous-state or
  // off/on state.
  assert.deepEqual([...PALETTE_COMMANDS], ['LAYER', 'LAYISO', 'LAYUNISO', 'LAYERP', 'LAYOFF', 'LAYON', 'LAYCUR', 'LAYMCUR', 'LAYFRZ', 'LAYTHW', 'LAYLCK', 'LAYULK', 'SETBYLAYER', 'LAYMCH', 'LAYMRG', 'LAYDEL', 'LAYERSTATE', 'LAYWALK', 'FONTS']);
  const layer = { id: 'LAYER', labelKey: 'layers.panel', command: 'LAYER' };
  const properties = { id: 'PROPERTIES', labelKey: 'properties.panel', action: 'properties' };
  const items = [layer, properties, { id: 'OPEN', command: 'OPEN' }];
  assert.deepEqual(offeredItems(items, false).map(item => item.id), ['OPEN']);
  assert.equal(offeredItems(items, true), items);
});
