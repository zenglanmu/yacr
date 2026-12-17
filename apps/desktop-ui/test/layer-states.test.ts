// Layer States Manager contract: wire normalisation, typed LAYERSTATE command
// builders, and the dialog/toolbar integration read as source (no DOM).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  LAYER_STATES_COMMAND,
  LAYERSTATE_COMMAND,
  isLayerStateError,
  layerStateCommand,
  parseLayerStatesAnswer,
} from '../src/layers/layer-states.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('the host answer normalises rows, drops unusable rows and keeps the cap honest', () => {
  assert.equal(LAYER_STATES_COMMAND, 'cad_layer_states');
  const answer = parseLayerStatesAnswer({
    states: [
      { name: 'Plan A', layerCount: 5 },
      { name: 'Plan B', layerCount: 0 },
      { name: '  Plan C  ', layerCount: 3 },
      { name: 'Plan A', layerCount: 9 },
      { name: '', layerCount: 2 },
      { name: 'Bad count', layerCount: -1 },
      { name: 'NaN count', layerCount: Number.NaN },
      { layerCount: 2 },
      'not-a-row',
    ],
    cap: 32,
  });
  assert.deepEqual(answer.states, [
    { name: 'Plan A', layerCount: 5 },
    { name: 'Plan B', layerCount: 0 },
    { name: 'Plan C', layerCount: 3 },
  ]);
  assert.equal(answer.cap, 32);
  // Malformed/absent answers never invent a state or cap.
  assert.deepEqual(parseLayerStatesAnswer(null), { states: [], cap: 0 });
  assert.deepEqual(parseLayerStatesAnswer({ states: 'x', cap: -1 }), { states: [], cap: 0 });
});

test('LAYERSTATE lines trim names, preserve spaces and refuse empty/control names', () => {
  assert.equal(LAYERSTATE_COMMAND, 'LAYERSTATE');
  assert.equal(layerStateCommand('save', '  Plan A  '), 'LAYERSTATE SAVE Plan A');
  assert.equal(layerStateCommand('restore', 'Plan A'), 'LAYERSTATE RESTORE Plan A');
  assert.equal(layerStateCommand('delete', 'Plan B'), 'LAYERSTATE DELETE Plan B');
  for (const bad of ['', '   ', '\n', 'A\nB', 'A\tB', null, undefined, 42, {}]) {
    assert.equal(layerStateCommand('save', bad), null, String(bad));
  }
  // A name is passed verbatim (the host parser takes the trimmed remainder).
  assert.equal(layerStateCommand('save', 'A B'), 'LAYERSTATE SAVE A B');
});

test('only layer-state host reasons are treated as dialog errors', () => {
  assert.equal(isLayerStateError('layerstate.unknown_name: no named layer state is called X'), true);
  assert.equal(isLayerStateError('layerstate.dangling_layer: ...'), true);
  assert.equal(isLayerStateError('unsupported-runtime: layerStates'), true);
  assert.equal(isLayerStateError('layer.in_use: ...'), false);
  assert.equal(isLayerStateError(''), false);
  assert.equal(isLayerStateError(null), false);
});

test('the dialog reads cad_layer_states, writes via the shared funnel and is a portalled modal', async () => {
  const dialog = await readModule('components/LayerStatesDialog.tsx');
  const wire = await readModule('layers/layer-states.ts');
  assert.ok(wire.includes("export const LAYER_STATES_COMMAND = 'cad_layer_states'"));
  assert.ok(dialog.includes('readLayerStates(invoke)'));
  assert.ok(dialog.includes('shell.submitCommand(line)'), 'writes stay on the one command funnel');
  assert.ok(dialog.includes("import { createPortal } from 'react-dom'"));
  assert.ok(dialog.includes('document.body'));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(dialog.includes('event.key !== \'Escape\''));
  assert.ok(dialog.includes("event.stopPropagation()"));
  assert.ok(dialog.includes('confirmDelete'), 'delete is a two-step confirmation inside the dialog');
  assert.ok(dialog.includes("runAction('restore'"), 'double-click/row restore shares the action path');
  assert.ok(dialog.includes('onChanged?.()'));
  assert.ok(dialog.includes("t('layers.states.read_failed'"));
  assert.ok(dialog.includes("t('layers.states.write_failed'"));
  assert.ok(dialog.includes('nameRef.current?.focus?.({ preventScroll: true })'));
  assert.ok(dialog.includes('if (loading || initialFocusDone.current) return;'), 'focus lands after loading enables the field');
});

test('the Layers palette exposes the manager trigger and reloads its table after a restore', async () => {
  const tools = await readModule('components/LayersPaletteTools.tsx');
  const palette = await readModule('components/LayersPalette.tsx');
  assert.ok(tools.includes('layers__states-trigger'));
  assert.ok(tools.includes("t('layers.states.manager')"));
  assert.ok(tools.includes('aria-haspopup="dialog"'));
  assert.ok(tools.includes('aria-expanded={statesOpen}'));
  assert.ok(palette.includes("import { LayerStatesDialog } from './LayerStatesDialog.tsx'"));
  assert.ok(palette.includes('<LayerStatesDialog'));
  assert.ok(palette.includes('void store.load()'), 'restore refreshes the layer table');
  assert.ok(palette.includes('statesTriggerRef.current?.focus?.({ preventScroll: true })'));
});

test('all Layer States Manager copy exists in both catalogs and the sources carry no CJK', async () => {
  const keys = [
    'layers.states.manager',
    'layers.states.hint',
    'layers.states.count',
    'layers.states.name_label',
    'layers.states.new_placeholder',
    'layers.states.save',
    'layers.states.restore',
    'layers.states.delete',
    'layers.states.delete_confirm',
    'layers.states.confirm_delete',
    'layers.states.close',
    'layers.states.empty',
    'layers.states.name_empty',
    'layers.states.read_failed',
    'layers.states.write_failed',
    'layers.states.saved',
    'layers.states.restored',
    'layers.states.deleted',
    'layers.states.col_layers',
    'layers.states.busy',
  ];
  const sources = [
    await readModule('components/LayerStatesDialog.tsx'),
    await readModule('components/LayersPaletteTools.tsx'),
    await readModule('layers/layer-states.ts'),
  ].join('\n');
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.ok(sources.includes(`'${key}'`), `rendered ${key}`);
  }
  // Placeholders match between the two catalogs.
  for (const key of ['layers.states.count', 'layers.states.delete_confirm', 'layers.states.read_failed', 'layers.states.saved', 'layers.states.restored', 'layers.states.deleted']) {
    const placeholders = value => (String(value).match(/\{[a-z]+\}/gi) ?? []).sort().join(',');
    assert.equal(placeholders(zh[key]), placeholders(en[key]), key);
  }
  for (const name of ['components/LayerStatesDialog.tsx', 'components/LayersPaletteTools.tsx', 'layers/layer-states.ts']) {
    const source = await readModule(name);
    assert.equal(/[\u3400-\u9fff]/.test(source), false, name);
  }
});

test('the dialog styles use chrome tokens and never position the palette itself', async () => {
  const css = await readModule('components/layer-states.css');
  for (const token of ['var(--chrome-2)', 'var(--field)', 'var(--line-soft)', 'var(--focus)', 'var(--danger)', 'var(--accent-strong)']) {
    assert.ok(css.includes(token), `uses ${token}`);
  }
  assert.ok(css.includes('.layer-states__backdrop'));
  assert.ok(css.includes('position: fixed'));
  assert.ok(css.includes('.layer-states__row.is-selected'));
  assert.ok(css.includes('max-height: calc(100dvh - 32px)'));
});
