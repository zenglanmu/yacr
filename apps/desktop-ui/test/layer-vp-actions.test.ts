// Layer Properties Manager per-viewport row actions: availability, the exact
// VPLAYER lines, the cad_layers read-back confirmation, host refusal wording,
// store single-flight wiring, and the cleaned-up copy contracts.
//
// Pure model/store tests with a fake invoke (no window, no Tauri).
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  EMPTY_LAYER_VP_CONTEXT,
  layerVpBaseline,
  layerVpContextFrom,
  layerVpNameToken,
  layerVpRowConfirms,
  layerVpUnavailableReason,
  removeViewportOverridesCommand,
  vpFreezeCommand,
  vpThawAllCommands,
  vpThawCommand,
} from '../src/layers/layer-vp-actions.ts';
import { createLayersStore, parseLayersAnswer } from '../src/layers/layers.ts';
import { LAYER_PENDING_COLUMNS } from '../src/layers/layer-columns.ts';
import { layerContextMenu } from '../src/layers/layer-menu.ts';
import { layerErrorKey } from '../src/layers/layer-labels.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const PRODUCT = /autocad|2024/i;
const CJK = /[\u3400-\u9fff]/;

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
    viewportOverridden: false,
    ...overrides,
  };
}

function answer(layers) {
  return { layers, active: null, overridden: 0 };
}

/** A fake host: one scripted post-command state plus the host's error. */
function scriptedHost({ initial, after = initial, afterError = '', throwOn = null }) {
  let rows = initial;
  let error = '';
  const calls = [];
  const invoke = async (name, args) => {
    calls.push([name, args]);
    if (name === 'cad_layers') return answer(rows);
    if (name === 'cad_command') {
      const command = args?.command;
      if (throwOn !== null && command === throwOn.command) throw new Error(throwOn.message);
      rows = after;
      error = afterError;
      return { accepted: true };
    }
    if (name === 'cad_status') return { error: error || null };
    throw new Error(`unexpected invoke ${name}`);
  };
  const commands = () => calls
    .filter(([name]) => name === 'cad_command')
    .map(([, args]) => args.command);
  return { invoke, calls, commands };
}

// --- context / availability ------------------------------------------------

test('context projects document, paper layout viewport count, live viewport and CVPORT', () => {
  const paper = {
    activeSpace: { kind: 'paper', id: 7 },
    layouts: [{ id: 7, name: 'Sheet', viewportCount: 3 }],
    viewport: { off: false },
    systemVariables: [{ name: 'CVPORT', value: '2', kind: 'integer', absent: null, watched: false }],
  };
  assert.deepEqual(layerVpContextFrom(paper, true), {
    documentOpen: true,
    activeSpace: { kind: 'paper', id: 7 },
    layoutViewportCount: 3,
    liveViewport: true,
    cvportIndex: 1,
  });
  // No document wins even if a stale status still says paper.
  assert.equal(layerVpContextFrom(paper, false), EMPTY_LAYER_VP_CONTEXT);
  // Model space, an older host that omits activeSpace, and a paper layout with
  // no viewport are all "not available" with their own context facts.
  assert.equal(layerVpContextFrom({ activeSpace: { kind: 'model' }, documentLabel: 'a' }, true).activeSpace.kind, 'model');
  assert.equal(layerVpContextFrom({}, true).activeSpace.kind, 'model');
  const emptyLayout = layerVpContextFrom({
    activeSpace: { kind: 'paper', id: 7 },
    layouts: [{ id: 7, name: 'Sheet', viewportCount: 0 }],
  }, true);
  assert.equal(emptyLayout.layoutViewportCount, 0);
  assert.equal(emptyLayout.liveViewport, false);
  // A stale CVPORT value outside the viewport count is not guessed as an index.
  const stale = layerVpContextFrom({
    activeSpace: { kind: 'paper', id: 7 },
    layouts: [{ id: 7, name: 'Sheet', viewportCount: 2 }],
    viewport: { off: false },
    systemVariables: [{ name: 'CVPORT', value: '9', kind: 'integer', absent: null, watched: false }],
  }, true);
  assert.equal(stale.liveViewport, true);
  assert.equal(stale.cvportIndex, null);
});

test('unavailable reasons are exact and ordered document -> space -> viewport -> name', () => {
  const paper = {
    documentOpen: true,
    activeSpace: { kind: 'paper', id: 1 },
    layoutViewportCount: 2,
    liveViewport: true,
    cvportIndex: 0,
  };
  const layer = row('WALLS');
  assert.equal(layerVpUnavailableReason(layer, EMPTY_LAYER_VP_CONTEXT), 'layers.menu.vp_unavailable.no_document');
  assert.equal(
    layerVpUnavailableReason(layer, { ...paper, activeSpace: { kind: 'model' } }),
    'layers.menu.vp_unavailable.model_space',
  );
  assert.equal(
    layerVpUnavailableReason(layer, { ...paper, layoutViewportCount: 0, liveViewport: false }),
    'layers.menu.vp_unavailable.no_viewport',
  );
  assert.equal(
    layerVpUnavailableReason(layer, { ...paper, liveViewport: false }),
    'layers.menu.vp_unavailable.no_viewport',
  );
  assert.equal(layerVpUnavailableReason(layer, paper), null);
  assert.equal(
    layerVpUnavailableReason(row('hatch border'), paper),
    'layers.menu.vp_unavailable.name',
  );
});

test('the VPLAYER token rule refuses names the typed grammar cannot carry', () => {
  assert.equal(layerVpNameToken('WALLS'), 'WALLS');
  assert.equal(layerVpNameToken('Layer-1_2'), 'Layer-1_2');
  assert.equal(layerVpNameToken('2'), '2', 'a numeric layer name stays a layer token');
  assert.equal(layerVpNameToken('[WALLS]'), null);
  assert.equal(layerVpNameToken('WALLS]'), null);
  assert.equal(layerVpNameToken(' [WALLS'), null);
  assert.equal(layerVpNameToken('hatch border'), null);
  assert.equal(layerVpNameToken('a\tb'), null);
  assert.equal(layerVpNameToken(''), null);
});

test('the row menu disables all three actions with the exact reason for each unavailable state', () => {
  const base = {
    documentOpen: true,
    activeSpace: { kind: 'paper', id: 1 },
    layoutViewportCount: 2,
    liveViewport: true,
    cvportIndex: 0,
  };
  const cases = [
    [{ ...base, documentOpen: false }, row('WALLS'), 'layers.menu.vp_unavailable.no_document'],
    [{ ...base, activeSpace: { kind: 'model' }, layoutViewportCount: 0, liveViewport: false }, row('WALLS'), 'layers.menu.vp_unavailable.model_space'],
    [{ ...base, liveViewport: false }, row('WALLS'), 'layers.menu.vp_unavailable.no_viewport'],
    [{ ...base, layoutViewportCount: 0, liveViewport: false }, row('WALLS'), 'layers.menu.vp_unavailable.no_viewport'],
    [base, row('hatch border'), 'layers.menu.vp_unavailable.name'],
  ];
  for (const [vp, layer, reason] of cases) {
    const items = layerContextMenu(layer, { rows: [layer], vp }).sections.flatMap(section => section.items);
    for (const id of ['layer.remove_viewport_overrides', 'layer.vp_freeze_layer', 'layer.vp_thaw_layer_in_all_viewports']) {
      const item = items.find(entry => entry.id === id);
      assert.equal(item.enabled, false, `${id} disabled for ${reason}`);
      assert.equal(item.pendingKey, reason, `${id} names ${reason}`);
    }
  }
});

test('an older host without viewport facts keeps the actions unavailable and tolerates omitted row fields', () => {
  const old = parseLayersAnswer({
    layers: [{
      name: '0', visible: true, databaseVisible: true, overridden: false, current: true,
      color: { aci: 7, rgb: '#ffffff' }, linetype: 'Continuous', lineweight: 'ByLayer',
      transparency: '0', locked: false, frozen: false, off: false, plottable: true,
    }],
    active: '0',
    overridden: 0,
  });
  assert.equal(old.layers[0].viewportOverridden, false, 'an omitted viewportOverridden reads false');
  const vp = layerVpContextFrom(undefined, true);
  assert.equal(vp.activeSpace.kind, 'model');
  const items = layerContextMenu(old.layers[0], { vp }).sections.flatMap(section => section.items);
  assert.equal(
    items.find(item => item.id === 'layer.vp_freeze_layer').pendingKey,
    'layers.menu.vp_unavailable.model_space',
  );
});

test('the unmodelled per-viewport attribute columns stay pending with their own honest reasons', () => {
  const columns = Object.fromEntries(LAYER_PENDING_COLUMNS.map(column => [column.key, column]));
  for (const key of ['vp_color', 'vp_linetype', 'vp_lineweight', 'vp_transparency', 'vp_plot_style']) {
    assert.equal(columns[key].pendingKey, 'layers.columns.pending.viewport_columns', key);
  }
  assert.equal(columns.vp_freeze.pendingKey, 'layers.columns.pending.vp_freeze');
  assert.equal(columns.new_vp_freeze.pendingKey, 'layers.columns.pending.new_vp_freeze');
});

// --- command lines ---------------------------------------------------------

test('commands use real VPLAYER grammar, one raw name token and the explicit index', () => {
  assert.equal(vpFreezeCommand('WALLS', 1), 'VPLAYER FREEZE WALLS [1]');
  assert.equal(vpFreezeCommand('WALLS', null), 'VPLAYER FREEZE WALLS');
  assert.equal(vpFreezeCommand('Wall Layer', 0), null);
  // The host grammar does not unquote: a simple name is never wrapped in quotes.
  assert.equal(vpFreezeCommand('WALLS', 0).startsWith('VPLAYER FREEZE WALLS '), true);
  assert.equal(vpFreezeCommand('WALLS', 0).includes('"'), false);
  assert.equal(vpThawCommand('DIMS', 2), 'VPLAYER THAW DIMS [2]');
  assert.equal(vpThawCommand('DIMS', null), 'VPLAYER THAW DIMS');
  assert.deepEqual([...vpThawAllCommands('WALLS', 3)], [
    'VPLAYER THAW WALLS [0]',
    'VPLAYER THAW WALLS [1]',
    'VPLAYER THAW WALLS [2]',
  ]);
  assert.equal(vpThawAllCommands('WALLS', 0), null);
  assert.equal(vpThawAllCommands('a b', 2), null);
  assert.equal(removeViewportOverridesCommand('all', null), 'VPLAYER REMOVEOVERRIDES ALL');
  assert.equal(removeViewportOverridesCommand('current', 2), 'VPLAYER REMOVEOVERRIDES [2]');
  assert.equal(removeViewportOverridesCommand('current', null), 'VPLAYER REMOVEOVERRIDES');
});

// --- read-back confirmation -------------------------------------------------

test('read-back needs the expected viewportOverridden and unchanged global flags', () => {
  const before = layerVpBaseline(row('WALLS'));
  assert.equal(layerVpRowConfirms('freeze', before, [row('WALLS', { viewportOverridden: true })], 'WALLS'), true);
  assert.equal(layerVpRowConfirms('freeze', before, [row('WALLS', { viewportOverridden: false })], 'WALLS'), false);
  assert.equal(layerVpRowConfirms('thaw_all', before, [row('WALLS', { viewportOverridden: false })], 'WALLS'), true);
  assert.equal(layerVpRowConfirms('thaw_all', before, [row('WALLS', { viewportOverridden: true })], 'WALLS'), false);
  assert.equal(layerVpRowConfirms('remove', before, [row('WALLS', { viewportOverridden: false })], 'WALLS'), true);
  assert.equal(layerVpRowConfirms('remove', before, [row('WALLS', { viewportOverridden: true })], 'WALLS'), false);
  // A VPLAYER write never flips the global visibility/freeze flags.
  assert.equal(layerVpRowConfirms('freeze', before, [row('WALLS', {
    viewportOverridden: true, visible: false,
  })], 'WALLS'), false);
  assert.equal(layerVpRowConfirms('freeze', before, [row('WALLS', {
    viewportOverridden: true, databaseVisible: false,
  })], 'WALLS'), false);
  assert.equal(layerVpRowConfirms('freeze', before, [row('WALLS', {
    viewportOverridden: true, frozen: true,
  })], 'WALLS'), false);
  assert.equal(layerVpRowConfirms('freeze', before, [row('WALLS', {
    viewportOverridden: true, off: true,
  })], 'WALLS'), false);
  assert.equal(layerVpRowConfirms('freeze', before, [row('OTHER', { viewportOverridden: true })], 'WALLS'), false);
});

// --- store: real commands, read-back and refusals --------------------------

test('freeze queues VPLAYER FREEZE with the current index and confirms via cad_layers', async () => {
  const host = scriptedHost({
    initial: [row('WALLS', { viewportOverridden: false })],
    after: [row('WALLS', { viewportOverridden: true })],
  });
  const store = createLayersStore(host.invoke, { wait: () => Promise.resolve() });
  await store.load();
  const ack = await store.freezeInViewport('WALLS', 1);
  assert.deepEqual(ack, { kind: 'ok' });
  assert.deepEqual(host.commands(), ['VPLAYER FREEZE WALLS [1]']);
  assert.equal(store.getState().layers.find(layer => layer.name === 'WALLS').viewportOverridden, true);
  assert.equal(store.getState().busy, false);
  assert.equal(store.getState().error, null);
});

test('thaw in all viewports queues one VPLAYER THAW per viewport of the active layout', async () => {
  const host = scriptedHost({
    initial: [row('WALLS', { viewportOverridden: true })],
    after: [row('WALLS', { viewportOverridden: false })],
  });
  const store = createLayersStore(host.invoke, { wait: () => Promise.resolve() });
  await store.load();
  const ack = await store.thawInViewports('WALLS', 2);
  assert.deepEqual(ack, { kind: 'ok' });
  assert.deepEqual(host.commands(), ['VPLAYER THAW WALLS [0]', 'VPLAYER THAW WALLS [1]']);
  assert.equal(store.getState().layers.find(layer => layer.name === 'WALLS').viewportOverridden, false);
});

test('remove viewport overrides queues the scoped REMOVEOVERRIDES and confirms', async () => {
  const all = scriptedHost({
    initial: [row('WALLS', { viewportOverridden: true })],
    after: [row('WALLS', { viewportOverridden: false })],
  });
  const allStore = createLayersStore(all.invoke, { wait: () => Promise.resolve() });
  await allStore.load();
  assert.deepEqual(await allStore.removeViewportOverrides('WALLS', 'all', null), { kind: 'ok' });
  assert.deepEqual(all.commands(), ['VPLAYER REMOVEOVERRIDES ALL']);

  const current = scriptedHost({
    initial: [row('WALLS', { viewportOverridden: true })],
    after: [row('WALLS', { viewportOverridden: false })],
  });
  const currentStore = createLayersStore(current.invoke, { wait: () => Promise.resolve() });
  await currentStore.load();
  assert.deepEqual(await currentStore.removeViewportOverrides('WALLS', 'current', 1), { kind: 'ok' });
  assert.deepEqual(current.commands(), ['VPLAYER REMOVEOVERRIDES [1]']);
});

test('a host refusal is reported verbatim and the rows stay the host answer', async () => {
  const reason = 'vplayer.no_viewport: layout 1 has no viewport to operate on';
  const host = scriptedHost({
    initial: [row('WALLS', { viewportOverridden: false })],
    after: [row('WALLS', { viewportOverridden: false })],
    afterError: reason,
  });
  const store = createLayersStore(host.invoke, { wait: () => Promise.resolve() });
  await store.load();
  const ack = await store.freezeInViewport('WALLS', 0);
  assert.deepEqual(ack, { kind: 'error', reason });
  assert.deepEqual(store.getState().error, { kind: 'mutation', reason });
  assert.equal(store.getState().layers[0].viewportOverridden, false);

  // An admission/IPC rejection throws with the host's words: they are kept.
  const thrown = 'vplayer.unknown_layer: no layer named "GONE"';
  const rejected = scriptedHost({
    initial: [row('WALLS')],
    throwOn: { command: 'VPLAYER FREEZE WALLS [0]', message: thrown },
  });
  const rejectedStore = createLayersStore(rejected.invoke, { wait: () => Promise.resolve() });
  await rejectedStore.load();
  assert.deepEqual(await rejectedStore.freezeInViewport('WALLS', 0), { kind: 'error', reason: thrown });
  assert.deepEqual(rejectedStore.getState().error, { kind: 'mutation', reason: thrown });
});

test('an unconfirmed re-read is a local error, never success', async () => {
  const host = scriptedHost({
    initial: [row('WALLS', { viewportOverridden: false })],
    after: [row('WALLS', { viewportOverridden: false })],
  });
  const store = createLayersStore(host.invoke, { wait: () => Promise.resolve() });
  await store.load();
  const ack = await store.freezeInViewport('WALLS', 0);
  assert.deepEqual(ack, { kind: 'error', reason: 'vp.unconfirmed' });
  assert.deepEqual(store.getState().error, { kind: 'mutation', reason: 'vp.unconfirmed' });
  // The local code maps to real bilingual copy; it is not a fake host code.
  assert.equal(layerErrorKey('vp.unconfirmed'), 'layers.error.vp.unconfirmed');
  for (const catalog of [zh, en]) {
    assert.equal(typeof catalog['layers.error.vp.unconfirmed'], 'string');
    assert.ok(catalog['layers.error.vp.unconfirmed'].trim().length > 0);
  }
  // A changed global visibility flag is also not a confirmation.
  const mutated = scriptedHost({
    initial: [row('WALLS', { viewportOverridden: false })],
    after: [row('WALLS', { viewportOverridden: true, visible: false })],
  });
  const mutatedStore = createLayersStore(mutated.invoke, { wait: () => Promise.resolve() });
  await mutatedStore.load();
  assert.deepEqual(await mutatedStore.freezeInViewport('WALLS', 0), { kind: 'error', reason: 'vp.unconfirmed' });
});

test('inapt names and zero viewports send no command', async () => {
  const host = scriptedHost({ initial: [row('hatch border')] });
  const store = createLayersStore(host.invoke, { wait: () => Promise.resolve() });
  await store.load();
  assert.deepEqual(await store.freezeInViewport('hatch border', 0), { kind: 'invalid' });
  assert.deepEqual(await store.thawInViewports('hatch border', 2), { kind: 'invalid' });
  assert.deepEqual(await store.thawInViewports('WALLS', 0), { kind: 'invalid' });
  assert.deepEqual(await store.removeViewportOverrides('missing', 'all', null), { kind: 'invalid' });
  assert.deepEqual(host.commands(), []);
});

// --- copy / catalog / source contracts -------------------------------------

test('the row-menu copy names the real reason and the VP column limits honestly', async () => {
  for (const key of [
    'layers.menu.vp_unavailable.no_document',
    'layers.menu.vp_unavailable.model_space',
    'layers.menu.vp_unavailable.no_viewport',
    'layers.menu.vp_unavailable.name',
    'layers.error.vp.unconfirmed',
    'layers.vp_overrides.title',
    'layers.vp_overrides.message',
    'layers.vp_overrides.layout_viewports',
    'layers.vp_overrides.current_scope',
    'layers.vp_overrides.all_scope',
    'layers.vp_overrides.current_action',
    'layers.vp_overrides.all_action',
    'layers.vp_overrides.cancel',
    'layers.columns.pending.vp_freeze',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, key);
    assert.ok(en[key].trim().length > 0, key);
    assert.equal(PRODUCT.test(zh[key]), false, `${key} zh no product wording`);
    assert.equal(PRODUCT.test(en[key]), false, `${key} en no product wording`);
    assert.equal(CJK.test(en[key]), false, `${key} en no CJK`);
    const placeholders = source => [...String(source).matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders`);
  }
  // The three old "viewport freeze is not modelled" sentences are gone.
  for (const key of [
    'layers.menu.pending.vp_freeze_layer',
    'layers.menu.pending.vp_thaw_layer_in_all_viewports',
    'layers.menu.pending.remove_viewport_overrides',
  ]) {
    assert.equal(key in en, false, `en drops stale ${key}`);
    assert.equal(key in zh, false, `zh-CN drops stale ${key}`);
  }
  // The filter-list sentence is a short neutral unavailable notice; the
  // per-viewport attribute columns keep their own short notice.
  assert.match(en['layers.filter_menu.pending.viewport'], /not available/i);
  assert.equal(/Layer Properties Manager|colour|linetype|host|this build/i.test(
    en['layers.filter_menu.pending.viewport'],
  ), false);
  assert.match(zh['layers.filter_menu.pending.viewport'], /不支持|不可用/);
  assert.equal(/图层面板|颜色|线型|宿主|本构建/.test(zh['layers.filter_menu.pending.viewport']), false);
  assert.match(en['layers.columns.pending.viewport_columns'], /colour, linetype, lineweight, transparency and plot-style/i);
  assert.match(en['layers.columns.pending.new_vp_freeze'], /default-for-new-viewports/i);
  // The remove confirmation states the broad scope and never touches the global table.
  assert.match(en['layers.vp_overrides.message'], /every stored layer override/i);
  assert.match(en['layers.vp_overrides.message'], /not only \{name\}/);
  assert.match(en['layers.vp_overrides.message'], /global layer table/);
});

test('other stale copy is cleaned: bim pending keys, filter pending keys and old attdef text settings', async () => {
  for (const key of [
    'bim.pending.project_browser', 'bim.pending.schedules',
    'layers.filter.pending.viewport_overrides', 'layers.filter_menu.pending.isolate',
    'attdef.pending.text_settings', 'attdef.pending.justification', 'attdef.pending.text_style',
  ]) {
    assert.equal(key in en, false, `en drops ${key}`);
    assert.equal(key in zh, false, `zh-CN drops ${key}`);
  }
});

test('the menu, hook, dialog and store sources carry the real wiring', async () => {
  const menu = await readModule('layers/layer-menu.ts');
  const hook = await readModule('layers/use-layer-vp-actions.ts');
  const dialog = await readModule('components/LayerViewportOverridesDialog.tsx');
  const store = await readModule('layers/layers.ts');
  const commands = await readModule('layers/layers-commands.ts');
  const columns = await readModule('layers/layer-columns.ts');
  for (const id of ['layer.vp_freeze_layer', 'layer.vp_thaw_layer_in_all_viewports', 'layer.remove_viewport_overrides']) {
    assert.ok(menu.includes(id), `menu names ${id}`);
  }
  assert.ok(menu.includes('layerVpUnavailableReason(layer, vp)'));
  assert.ok(menu.includes('vpFreeze?: (layer: LayerRow) => void'));
  assert.ok(hook.includes('store.freezeInViewport(layer.name, latest.cvportIndex)'));
  assert.ok(hook.includes('store.thawInViewports(layer.name, latest.layoutViewportCount)'));
  assert.ok(hook.includes('store.removeViewportOverrides('));
  assert.ok(dialog.includes('role="alertdialog"'));
  assert.ok(dialog.includes('data-scope="current"'));
  assert.ok(dialog.includes('data-scope="all"'));
  assert.ok(dialog.includes("removeViewportOverridesCommand('current', viewportIndex)"));
  assert.ok(dialog.includes("removeViewportOverridesCommand('all', null)"));
  assert.ok(store.includes('readHostStatusError(invoke)'));
  assert.ok(store.includes('sendCadCommand(invoke, command)'));
  assert.ok(commands.includes("export const CAD_COMMAND = 'cad_command'"));
  assert.ok(commands.includes("export const CAD_STATUS_COMMAND = 'cad_status'"));
  assert.ok(columns.includes("pendingKey: 'layers.columns.pending.vp_freeze'"));
  assert.equal(menu.includes('invoke('), false);
  assert.equal(hook.includes('invoke('), false);
  for (const source of [menu, hook, dialog, columns]) {
    assert.equal(CJK.test(source), false, 'no hardcoded CJK');
  }
});
