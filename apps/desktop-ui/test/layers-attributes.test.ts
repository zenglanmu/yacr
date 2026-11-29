// Layer attributes in the palette, UI half.
//
// `layers.test.ts` owns the palette's model (selector, projections, identity dot,
// the structural table writes and the frozen `layers.*` key list);
// `layers-wire.test.ts` owns the attribute *wire* (normalisation of the new row
// fields, the sender, the store action). This file owns what the palette **does**
// with those fields: which color the row's dot paints, which state chips a row
// marks, what a press on one writes, and which strings the read-only secondaries
// show.
//
// The behaviour lives in `layer-attributes.ts` (pure data + predicates), so the
// interesting contracts are exercised directly instead of through a rendered
// tree; the markup contracts are read as source, the same way the other palette
// suites do it. No jsdom, no window.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  colorPayload,
  EMPTY_MARK_SUMMARY,
  flagPayload,
  layerAttributes,
  layerFlags,
  layerMarks,
  layerMarkSummary,
  layerSwatch,
  RESTING_MARK_LIMIT,
} from '../src/layers/layer-attributes.ts';
import {
  createLayersStore,
  LAYERS_COMMAND,
  layerTone,
  parseLayersAnswer,
  SET_LAYER_PROPERTY_COMMAND,
} from '../src/layers/layers.ts';
import { readCatalog, readModule } from './helpers.ts';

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

function answer(layers, extra = {}) {
  return { layers, active: null, overridden: 0, ...extra };
}

/** A promise plus its settle handle, for the in-flight test. */
function deferred() {
  let resolve;
  const promise = new Promise(res => { resolve = res; });
  return { promise, resolve };
}

/**
 * The catalog keys this lane adds. Every one of them is a sentence (or a mark)
 * the palette shows, so each must exist in both catalogs and be referenced
 * literally somewhere in the two modules that render the attribute surface.
 */
const ATTRIBUTE_KEYS = [
  // The four flags, their marks and the honest behavior behind each one.
  'layers.off',
  'layers.frozen',
  'layers.locked',
  'layers.plottable',
  'layers.no_plot',
  'layers.off.hint',
  'layers.frozen.hint',
  'layers.locked.hint',
  'layers.plottable.hint',
  'layers.no_plot.hint',
  // The count a row shows when it holds more states than it can spell out.
  'layers.marks_more',
  'layers.marks_more.hint',
  // The details line itself.
  'layers.attributes',
  'layers.attributes.close',
  'layers.attributes.hint',
  // The color control and the two things the dot may say about itself.
  'layers.color',
  'layers.color.aci',
  'layers.color.hint',
  'layers.color.marker',
  'layers.color.reported',
  // The three read-only secondaries.
  'layers.linetype',
  'layers.lineweight',
  'layers.transparency',
];

// --- the swatch ---------------------------------------------------------

test('the dot paints the host color when it sent one, the name marker otherwise', () => {
  // The drawing's own color: `row.color.rgb`, as the host answered it.
  const real = layerSwatch({ name: 'WALLS', color: { aci: 1, rgb: '#ff0000' } });
  assert.deepEqual(real, { color: '#ff0000', fromColor: true });
  // An uppercase hex is the same color, normalised once for CSS and for the
  // accessible name.
  assert.deepEqual(layerSwatch({ name: 'WALLS', color: { aci: null, rgb: '#FF7F00' } }), {
    color: '#ff7f00', fromColor: true,
  });
  // No usable color: the muted, name-derived marker — and `fromColor` says so, so
  // the dot can never be announced as the layer's own color.
  for (const rgb of ['', 'red', '#fff', '#ff00000', 'rgb(255,0,0)']) {
    const fallback = layerSwatch({ name: 'WALLS', color: { aci: 1, rgb } });
    assert.equal(fallback.fromColor, false, `rgb: ${String(rgb)}`);
    assert.deepEqual(fallback, { color: layerTone('WALLS').color, fromColor: false });
  }
  // A row that reported no color at all (or no row at all) is the marker too.
  assert.deepEqual(layerSwatch({ name: 'WALLS' }), { color: layerTone('WALLS').color, fromColor: false });
  assert.deepEqual(layerSwatch(undefined), { color: layerTone('').color, fromColor: false });
  // The marker is the same dot the palette always had: two names separate, one
  // name is stable, and the value is always paintable CSS.
  assert.notDeepEqual(layerSwatch({ name: 'WALLS' }), layerSwatch({ name: 'DIMS' }));
  assert.match(layerSwatch({ name: 'WALLS' }).color, /^#[0-9a-f]{6}$/);
});

test('a color pick is sent as #RRGGBB, never as anything the grammar would refuse', () => {
  // The native `<input type="color">` hands back lowercase; the host's color
  // grammar takes `#RRGGBB`. Same color, one spelling on the wire.
  assert.equal(colorPayload('#ff7f00'), '#FF7F00');
  assert.equal(colorPayload('  #Aa00Ff  '), '#AA00FF');
  // Anything that is not a hex color produces no write at all (an empty string is
  // what the control answers before the first pick).
  for (const value of ['', '   ', 'red', '#fff', '#ff00000', 'rgb(1,2,3)', null, undefined, 42, {}]) {
    assert.equal(colorPayload(value), '', `value: ${String(value)}`);
  }
  // The flag grammar is the host's own two words.
  assert.equal(flagPayload(true), 'true');
  assert.equal(flagPayload(false), 'false');
  assert.equal(flagPayload('true'), 'false', 'only the boolean `true` is true');
  assert.equal(flagPayload(undefined), 'false');
});

// --- the flags and the marks --------------------------------------------

test('the four flags come from the row, and a press sends the opposite value', () => {
  const [walls] = parseLayersAnswer(answer([
    row('WALLS', { off: true, frozen: false, locked: true, plottable: false }),
  ])).layers;
  const flags = layerFlags(walls);
  // One entry per writable key, in the host's own grouping — and the values are
  // the row's fields, not a guess from `visible`.
  assert.deepEqual(flags.map(flag => flag.key), ['off', 'frozen', 'locked', 'plottable']);
  assert.deepEqual(flags.map(flag => flag.value), [true, false, true, false]);
  assert.deepEqual(flags.map(flag => flag.next), ['false', 'true', 'false', 'true']);
  assert.deepEqual(flags.map(flag => flag.labelKey), [
    'layers.off', 'layers.frozen', 'layers.locked', 'layers.plottable',
  ]);
  assert.deepEqual(flags.map(flag => flag.hintKey), [
    'layers.off.hint', 'layers.frozen.hint', 'layers.locked.hint', 'layers.plottable.hint',
  ]);

  // A row that carried none of the fields claims nothing: every flag reads false
  // (the same "not reported is not a state" rule the parser follows) and
  // `plottable` included — a missing plot flag is not a layer that plots.
  const [bare] = parseLayersAnswer(answer([{ name: '0' }])).layers;
  assert.deepEqual(layerFlags(bare).map(flag => flag.value), [false, false, false, false]);
  assert.deepEqual(layerFlags(undefined).map(flag => flag.value), [false, false, false, false]);
});

test('only the states that are not the default carry a mark, and each clears itself', () => {
  // A plain row: no chips at all, so the marks column is exactly what it was.
  const [plain] = parseLayersAnswer(answer([row('0')])).layers;
  assert.deepEqual(layerMarks(plain), []);

  const [marked] = parseLayersAnswer(answer([
    row('WALLS', { off: true, frozen: true, locked: true, plottable: false }),
  ])).layers;
  const marks = layerMarks(marked);
  assert.deepEqual(marks.map(mark => mark.key), ['off', 'frozen', 'locked', 'plottable']);
  // A press on a mark clears that very state: the one direction the mark promises.
  assert.deepEqual(marks.map(mark => mark.next), ['false', 'false', 'false', 'true']);
  assert.deepEqual(marks.map(mark => mark.labelKey), [
    'layers.off', 'layers.frozen', 'layers.locked', 'layers.no_plot',
  ]);
  assert.deepEqual(marks.map(mark => mark.hintKey), [
    'layers.off.hint', 'layers.frozen.hint', 'layers.locked.hint', 'layers.no_plot.hint',
  ]);

  // `plottable` is the one flag whose notable state is `false`: a layer that plots
  // carries no chip, a layer that does not carries the `no_plot` one — and a row
  // that never reported the field carries nothing (it is not marked as if it had).
  assert.deepEqual(layerMarks({ name: 'X', plottable: true }), []);
  assert.deepEqual(layerMarks({ name: 'X' }), []);
  assert.deepEqual(layerMarks({ name: 'X', plottable: false }).map(mark => mark.labelKey), ['layers.no_plot']);
  // And one flag at a time: an off layer alone marks nothing else.
  assert.deepEqual(layerMarks({ name: 'X', off: true }).map(mark => mark.key), ['off']);
  assert.deepEqual(layerMarks(undefined), []);
});

test('a resting row spells out two states and counts the rest, never dropping one', () => {
  // The dock's marks column fits two chips next to a name; more are counted.
  assert.equal(RESTING_MARK_LIMIT, 2);
  assert.deepEqual({ ...EMPTY_MARK_SUMMARY }, { marks: [], hidden: 0 });

  const [plain] = parseLayersAnswer(answer([row('0')])).layers;
  assert.deepEqual(layerMarkSummary(plain), { marks: [], hidden: 0 });

  const [one] = parseLayersAnswer(answer([row('A', { off: true })])).layers;
  assert.deepEqual(layerMarkSummary(one).marks.map(mark => mark.key), ['off']);
  assert.equal(layerMarkSummary(one).hidden, 0);

  // Three set states: the first two in the host's own order, and the third counted.
  const [three] = parseLayersAnswer(answer([
    row('B', { off: true, frozen: true, locked: true, plottable: false }),
  ])).layers;
  const summary = layerMarkSummary(three);
  assert.deepEqual(summary.marks.map(mark => mark.key), ['off', 'frozen']);
  assert.equal(summary.hidden, 2, 'locked and no-plot are counted, not lost');

  // The same row always spells out the same chips (no reordering between renders).
  assert.deepEqual(layerMarkSummary(three), summary);
  // And the count is never negative for a row with nothing set.
  assert.equal(layerMarkSummary(undefined).hidden, 0);
});

test('a mark press writes that key with the cleared value, one write per press', async () => {
  const layers = parseLayersAnswer(answer([
    row('WALLS', { off: true, frozen: true, locked: true, plottable: false }),
  ])).layers;
  const calls = [];
  const store = createLayersStore(async (command, args) => {
    calls.push({ command, args });
    if (command === SET_LAYER_PROPERTY_COMMAND) return { accepted: true };
    if (command === LAYERS_COMMAND) return answer([row('WALLS')]);
    throw new Error(`unexpected ${command}`);
  }, { wait: async () => {} });

  for (const mark of layerMarks(layers[0])) {
    assert.deepEqual(await store.setProperty('WALLS', mark.key, mark.next), { kind: 'ok' });
  }
  assert.deepEqual(
    calls.filter(call => call.command === SET_LAYER_PROPERTY_COMMAND).map(call => call.args),
    [
      { layer: 'WALLS', key: 'off', value: 'false' },
      { layer: 'WALLS', key: 'frozen', value: 'false' },
      { layer: 'WALLS', key: 'locked', value: 'false' },
      { layer: 'WALLS', key: 'plottable', value: 'true' },
    ],
  );
});

test('the details toggles send the flip in both directions, and a busy palette is refused', async () => {
  const [walls] = parseLayersAnswer(answer([
    row('WALLS', { off: false, frozen: true, locked: false, plottable: true }),
  ])).layers;
  const calls = [];
  const store = createLayersStore(async (command, args) => {
    calls.push({ command, args });
    if (command === SET_LAYER_PROPERTY_COMMAND) return { accepted: true };
    if (command === LAYERS_COMMAND) return answer([row('WALLS')]);
    throw new Error(`unexpected ${command}`);
  }, { wait: async () => {} });

  // Off is set (true), frozen is cleared (false), locked is set, plot is cleared.
  for (const flag of layerFlags(walls)) {
    await store.setProperty('WALLS', flag.key, flag.next);
  }
  assert.deepEqual(
    calls.filter(call => call.command === SET_LAYER_PROPERTY_COMMAND).map(call => call.args),
    [
      { layer: 'WALLS', key: 'off', value: 'true' },
      { layer: 'WALLS', key: 'frozen', value: 'false' },
      { layer: 'WALLS', key: 'locked', value: 'true' },
      { layer: 'WALLS', key: 'plottable', value: 'false' },
    ],
  );

  // The palette drops a press while a mutation is in flight (its `writeProperty`
  // guard), and the store refuses the same second call locally, so one press is
  // one write: no queue, no second request.
  const gate = deferred();
  const gated = [];
  const busyStore = createLayersStore(async (command, args) => {
    gated.push({ command, args });
    if (command === SET_LAYER_PROPERTY_COMMAND) return gate.promise;
    if (command === LAYERS_COMMAND) return answer([row('WALLS')]);
    throw new Error(`unexpected ${command}`);
  }, { wait: async () => {} });
  const first = busyStore.setProperty('WALLS', 'off', 'true');
  assert.deepEqual(await busyStore.setProperty('WALLS', 'frozen', 'true'), { kind: 'busy' });
  gate.resolve({ accepted: true });
  assert.deepEqual(await first, { kind: 'ok' });
  assert.equal(
    gated.filter(call => call.command === SET_LAYER_PROPERTY_COMMAND).length,
    1,
    'the refused press never reached the host',
  );
});
