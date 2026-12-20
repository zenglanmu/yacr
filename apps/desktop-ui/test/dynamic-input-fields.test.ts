// The near-cursor dynamic-input overlay's read-only field rows.
//
// Two contracts, both pure:
//
// * `dynFieldRows` — which boxes the overlay draws for a host `dynamicInput`
//   projection, and where each value really comes from (the machine's local
//   entry, the host's formatted planar readout, the host's live delta, or
//   nothing at all). A relative point entry projects no per-axis pair, so its
//   `X`/`Y` boxes stay empty instead of a chrome-computed offset.
// * the shared entry store + `dynFieldEntryFor` — the one piece of local state
//   the overlay may read (focus and the `Tab` lock), keyed by the step signature
//   so a stale publication can never claim another step's fields.
//
// The component half is a source contract: it renders labels/values/locks, has no
// DOM `<input>`, and keeps the existing `DYNMODE`/`DYNPROMPT` wiring.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  createDynFieldEntryStore,
  dynFieldEntryFor,
  dynFieldHostLocks,
  dynFieldLabelKey,
  dynFieldProjection,
  dynFieldRows,
  dynFieldSignature,
  dynOrdinateText,
} from '../src/cad/dynamic-input.ts';
import { dynFieldKeyDown, dynFieldState } from '../src/cad/dyn-field.ts';
import { unitsFormat } from '../src/cad/units-format.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const units = unitsFormat(null);

const XY = { fields: ['x', 'y'], pickOnly: false, hasBase: false };
const XY_RELATIVE = { fields: ['x', 'y'], pickOnly: false, hasBase: true };
const DISTANCE = { fields: ['distance'], pickOnly: false, hasBase: true };
const DIMENSIONAL = { fields: ['distance', 'angle'], pickOnly: false, hasBase: true };
const PICK = { fields: [], pickOnly: true, hasBase: false };

/** One projection object from a status block (the wire shape). */
const projectionOf = block => dynFieldProjection({ dynamicInput: block });

/** The row set for a projection without a local entry. */
function hostRows(block, extra = {}) {
  return dynFieldRows({
    projection: projectionOf(block),
    entry: null,
    delta: null,
    units,
    ordinateText: '',
    ...extra,
  });
}

test('no block, an entity pick and a fieldless step render no row at all', () => {
  assert.deepEqual(dynFieldRows({
    projection: null, entry: null, delta: null, units, ordinateText: '1.0, 2.0',
  }), []);
  assert.deepEqual(hostRows(PICK), []);
  assert.deepEqual(hostRows({ fields: [], pickOnly: false, hasBase: false }), []);
  // A pick is not a zero-valued entry: it never grows a box to fill.
  assert.equal(hostRows(PICK).length, 0);
});

test('an absolute point entry shows the host readout split per ordinate', () => {
  const rows = hostRows({ fields: ['x', 'y'], pickOnly: false, hasBase: false, base: null, delta: null }, {
    ordinateText: '12.5000, -3.2500',
  });
  assert.deepEqual(rows.map(row => row.kind), ['x', 'y']);
  assert.deepEqual(rows.map(row => row.value), ['12.5000', '-3.2500']);
  assert.deepEqual(rows.map(row => row.source), ['host-cursor', 'host-cursor']);
  // The labels are catalog keys, so the boxes are translated in both locales.
  assert.deepEqual(rows.map(row => row.labelKey), ['overlay.dyn_field_x', 'overlay.dyn_field_y']);
  // No local entry was published, so nothing claims a focus or a lock.
  assert.deepEqual(rows.map(row => row.focused), [false, false]);
  assert.deepEqual(rows.map(row => row.locked), [false, false]);
  assert.deepEqual(rows.map(row => row.relative), [false, false]);
});

test('a relative point entry leaves the per-axis boxes empty on purpose', () => {
  // The host reports the from-base offset as distance/angle only; a chrome-side
  // subtraction of `cursorWorld` would disagree with the snapped input cursor, so
  // the honest readout of `X`/`Y` here is "no value".
  const rows = hostRows(
    { fields: ['x', 'y'], pickOnly: false, hasBase: true, base: [1, 2, 0], delta: null },
    { ordinateText: '12.5000, -3.2500' },
  );
  assert.deepEqual(rows.map(row => row.value), ['', '']);
  assert.deepEqual(rows.map(row => row.source), ['none', 'none']);
  assert.deepEqual(rows.map(row => row.relative), [true, true]);
});

test('a placeholder or unreadable readout never becomes a coordinate', () => {
  for (const ordinateText of ['\u2014, \u2014', '', '   ', '12.5', 'a, b, c, d']) {
    const rows = hostRows(XY, { ordinateText });
    assert.deepEqual(rows.map(row => row.value), ['', ''], ordinateText);
    assert.deepEqual(rows.map(row => row.source), ['none', 'none'], ordinateText);
  }
  // Three ordinates are a real 3D readout: the planar pair is the first two.
  assert.deepEqual(hostRows(XY, { ordinateText: '1.0000, 2.0000, 3.0000' }).map(row => row.value),
    ['1.0000', '2.0000']);
  assert.deepEqual(dynOrdinateText('1.0000, 2.0000'), { x: '1.0000', y: '2.0000' });
  assert.equal(dynOrdinateText('\u2014, \u2014'), null);
  assert.equal(dynOrdinateText(''), null);
});

test('a dimensional prompt shows the host delta as distance and angle', () => {
  const rows = hostRows(
    { ...DIMENSIONAL, base: [0, 0, 0], delta: { distance: 5, angleDegrees: 90 } },
    { delta: { distance: 5, angleDegrees: 90 } },
  );
  assert.deepEqual(rows.map(row => row.kind), ['distance', 'angle']);
  assert.deepEqual(rows.map(row => row.labelKey), ['overlay.dyn_field_distance', 'overlay.dyn_field_angle']);
  assert.deepEqual(rows.map(row => row.value), ['5.0000', '90.0000\u00B0']);
  assert.deepEqual(rows.map(row => row.source), ['host-delta', 'host-delta']);
  assert.deepEqual(rows.map(row => row.relative), [true, true]);
});

test('CIRCLE radius shows only its distance box, never a fabricated angle', () => {
  const rows = hostRows(
    { fields: ['distance'], pickOnly: false, hasBase: true, base: [0, 0, 0], delta: { distance: 5, angleDegrees: 90 } },
    { delta: { distance: 5, angleDegrees: 90 } },
  );
  assert.deepEqual(rows.map(row => row.kind), ['distance']);
  assert.deepEqual(rows.map(row => row.value), ['5.0000']);
  assert.deepEqual(rows.map(row => row.source), ['host-delta']);
});

test('a dimensional prompt without a live offset keeps both boxes empty', () => {
  const rows = hostRows({ ...DIMENSIONAL, base: null, delta: null });
  assert.deepEqual(rows.map(row => row.kind), ['distance', 'angle']);
  assert.deepEqual(rows.map(row => row.value), ['', '']);
  assert.deepEqual(rows.map(row => row.source), ['none', 'none']);
  // No local delta (e.g. zero distance): the angle is empty, not `0`.
  assert.ok(!rows[1].value.includes('0'), 'no angle is invented');
});

test('a host dimensional entry carries both drafts, the Tab lock and the focus', () => {
  const entry = dynFieldState(['distance', 'angle']);
  assert.ok(entry);
  assert.equal(entry.polar, true);
  let next = entry;
  for (const key of ['5']) next = dynFieldKeyDown(next, key).state;
  const typed = dynFieldRows({
    projection: projectionOf(DIMENSIONAL), entry: next, delta: null, units, ordinateText: '',
  });
  assert.deepEqual(typed.map(row => row.kind), ['distance', 'angle']);
  assert.deepEqual(typed.map(row => row.value), ['5', '']);
  assert.deepEqual(typed.map(row => row.focused), [true, false]);
  const locked = dynFieldKeyDown(next, 'Tab').state;
  // The local machine holds the value, but the padlock is the host's answer:
  // without a host `locked` entry the row is not painted locked.
  const unconfirmed = dynFieldRows({
    projection: projectionOf(DIMENSIONAL), entry: locked, delta: null, units, ordinateText: '',
  });
  assert.deepEqual(unconfirmed.map(row => row.locked), [false, false]);
  const committed = dynFieldRows({
    projection: projectionOf(DIMENSIONAL), entry: locked, delta: null, units, ordinateText: '',
    hostLocked: [{ field: 'distance', value: 5 }],
  });
  assert.deepEqual(committed.map(row => row.locked), [true, false]);
  assert.deepEqual(committed.map(row => row.focused), [false, true]);
});

test('a published machine entry supplies the drafts, the focus and the lock', () => {
  const entry = dynFieldState(['x', 'y']);
  assert.ok(entry);
  let next = entry;
  for (const key of ['1', '2']) next = dynFieldKeyDown(next, key).state;
  const typed = dynFieldRows({
    projection: projectionOf(XY), entry: next, delta: null, units, ordinateText: '1.0000, 2.0000',
  });
  // The entry owns the value once it exists: the host readout is not mixed in.
  assert.deepEqual(typed.map(row => row.value), ['12', '']);
  assert.deepEqual(typed.map(row => row.source), ['draft', 'draft']);
  assert.deepEqual(typed.map(row => row.focused), [true, false]);
  // `Tab` commits the focused value: the lock belongs to that one box.
  const locked = dynFieldKeyDown(next, 'Tab').state;
  const confirmed = dynFieldRows({
    projection: projectionOf(XY), entry: locked, delta: null, units, ordinateText: '',
    hostLocked: [{ field: 'x', value: 12 }],
  });
  assert.deepEqual(confirmed.map(row => row.locked), [true, false]);
  // Without the host's real reply the row is not painted locked, even though
  // the local machine already committed the value.
  const committed = dynFieldRows({
    projection: projectionOf(XY), entry: locked, delta: null, units, ordinateText: '',
  });
  assert.deepEqual(committed.map(row => row.locked), [false, false]);
  assert.deepEqual(committed.map(row => row.source), ['lock', 'draft']);
  assert.deepEqual(committed.map(row => row.value), ['12', '']);
  // The focus moved on to the second box, exactly as the machine reports it.
  assert.deepEqual(committed.map(row => row.focused), [false, true]);
});

test('a host lock alone shows the real locked value, never the empty relative boxes', () => {
  // Relative X/Y: the host reports the locked X it really returned and the unit
  // formatter renders it; the unlocked Y keeps the honest empty readout.
  const rows = hostRows({ ...XY_RELATIVE, base: [1, 2, 0] }, {
    ordinateText: '12.5000, -3.2500',
    hostLocked: [{ field: 'x', value: 4 }],
  });
  assert.deepEqual(rows.map(row => row.kind), ['x', 'y']);
  assert.deepEqual(rows.map(row => row.locked), [true, false]);
  assert.deepEqual(rows.map(row => row.source), ['host-lock', 'none']);
  assert.deepEqual(rows.map(row => row.value), ['4.0000', '']);
  assert.deepEqual(rows.map(row => row.relative), [true, true]);

  // Dimensional: a locked distance renders the locked length; the unlocked
  // angle stays the host's live delta readout.
  const dimensional = hostRows({
    ...DIMENSIONAL,
    base: [0, 0, 0],
    delta: { distance: 5, angleDegrees: 90 },
  }, {
    delta: { distance: 5, angleDegrees: 90 },
    hostLocked: [{ field: 'distance', value: 5 }],
  });
  assert.deepEqual(dimensional.map(row => row.locked), [true, false]);
  assert.deepEqual(dimensional.map(row => row.source), ['host-lock', 'host-delta']);
  assert.deepEqual(dimensional.map(row => row.value), ['5.0000', '90.0000\u00B0']);

  // A locked angle renders in degrees from the host's own value.
  const angle = hostRows({
    ...DIMENSIONAL,
    base: [0, 0, 0],
    delta: { distance: 5, angleDegrees: 90 },
  }, {
    delta: { distance: 5, angleDegrees: 90 },
    hostLocked: [{ field: 'angle', value: 45 }],
  });
  assert.deepEqual(angle.map(row => row.locked), [false, true]);
  assert.deepEqual(angle.map(row => row.source), ['host-delta', 'host-lock']);
  assert.equal(angle[1].value, '45.0000\u00B0');
});

test('the host lock reader ignores an older host and malformed entries', () => {
  // An older host omits `locked`: no padlock is possible.
  assert.deepEqual(dynFieldHostLocks({
    dynamicInput: { fields: ['x', 'y'], base: null, delta: null, pickOnly: false },
  }), []);
  assert.deepEqual(dynFieldHostLocks(null), []);
  // A real payload projects each unique finite entry, in wire order.
  assert.deepEqual(dynFieldHostLocks({
    dynamicInput: {
      fields: ['distance', 'angle'],
      base: [0, 0, 0],
      delta: null,
      pickOnly: false,
      locked: [{ field: 'distance', value: 5 }, { field: 'angle', value: 30 }],
    },
  }), [{ field: 'distance', value: 5 }, { field: 'angle', value: 30 }]);
  // A raw/unvalidated payload cannot inject a lock the strict parser would have
  // refused: unknown fields, non-finite values and duplicates are dropped.
  assert.deepEqual(dynFieldHostLocks({
    dynamicInput: {
      fields: ['x', 'y'],
      base: null,
      delta: null,
      pickOnly: false,
      locked: [
        { field: 'z', value: 1 },
        { field: 'x', value: Number.NaN },
        { field: 'x', value: 2 },
        { field: 'x', value: 3 },
      ],
    },
  }), [{ field: 'x', value: 2 }]);
});

test('the polar switch turns the pair into distance and angle rows', () => {
  const entry = dynFieldState(['x', 'y']);
  const polar = dynFieldKeyDown(entry, '<').state;
  const rows = dynFieldRows({
    projection: projectionOf(XY), entry: polar, delta: null, units, ordinateText: '1.0000, 2.0000',
  });
  assert.deepEqual(rows.map(row => row.kind), ['distance', 'angle']);
  assert.deepEqual(rows.map(row => row.focused), [false, true]);
  assert.deepEqual(rows.map(row => row.relative), [false, true]);
});

test('an entry error paints its own box and never becomes a value', () => {
  const entry = dynFieldState(['x', 'y']);
  // A prefix typed after a value started is the documented entry error.
  const broken = dynFieldKeyDown(dynFieldKeyDown(entry, '5').state, '#').state;
  const rows = dynFieldRows({
    projection: projectionOf(XY), entry: broken, delta: null, units, ordinateText: '',
  });
  assert.equal(rows[0].invalid, true);
  assert.equal(rows[0].value, '5');
});

test('an entry for another field set is never reused', () => {
  const entry = dynFieldState(['x', 'y']);
  const rows = dynFieldRows({
    projection: projectionOf(DISTANCE), entry, delta: null, units, ordinateText: '1.0000, 2.0000',
  });
  assert.deepEqual(rows.map(row => row.kind), ['distance']);
  assert.deepEqual(rows.map(row => row.source), ['none']);
});

test('the shared entry store publishes one step at a time', () => {
  const store = createDynFieldEntryStore();
  const entry = dynFieldState(['x', 'y']);
  assert.deepEqual(store.getSnapshot(), { signature: '', state: null });
  let notifications = 0;
  const unsubscribe = store.subscribe(() => { notifications += 1; });
  store.publish('x,y|value', entry);
  assert.equal(store.getSnapshot().state, entry);
  assert.equal(notifications, 1);
  // The same pair is not a change.
  store.publish('x,y|value', entry);
  assert.equal(notifications, 1);
  // An entry with no step signature can never be matched back to a step.
  store.publish('', entry);
  assert.deepEqual(store.getSnapshot(), { signature: 'x,y|value', state: entry });
  // A new step replaces it, and `clear` drops it.
  store.publish('distance|value', null);
  assert.deepEqual(store.getSnapshot(), { signature: 'distance|value', state: null });
  store.clear();
  assert.deepEqual(store.getSnapshot(), { signature: '', state: null });
  const before = notifications;
  store.clear();
  assert.equal(notifications, before, 'clearing an empty store is not a change');
  unsubscribe();
  store.publish('x,y|value', entry);
  assert.equal(notifications, before, 'an unsubscribed listener is never called');
});

test('a publication is only readable for its own step signature', () => {
  const entry = dynFieldState(['x', 'y']);
  const signature = `${dynFieldSignature(projectionOf(XY))}`;
  assert.equal(dynFieldEntryFor({ signature, state: entry }, signature), entry);
  assert.equal(dynFieldEntryFor({ signature, state: entry }, ''), null);
  assert.equal(dynFieldEntryFor({ signature, state: entry }, 'distance|value'), null);
  assert.equal(dynFieldEntryFor({ signature: '', state: entry }, ''), null);
  // A pick step's signature is its own step: no value entry carries over.
  assert.equal(dynFieldEntryFor(
    { signature: dynFieldSignature(projectionOf(PICK)), state: entry },
    dynFieldSignature(projectionOf(XY)),
  ), null);
});

test('every field kind names a real catalog key in both locales', () => {
  for (const kind of ['x', 'y', 'distance', 'angle']) {
    const key = dynFieldLabelKey(kind);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].trim().length > 0, key);
    assert.ok(en[key].trim().length > 0, key);
  }
  // The visible copy is translated, not a single literal reused.
  assert.notEqual(zh['overlay.dyn_field_distance'], en['overlay.dyn_field_distance']);
  assert.notEqual(zh['overlay.dyn_read_only'], en['overlay.dyn_read_only']);
  assert.notEqual(zh['overlay.dyn_read_only_hint'], en['overlay.dyn_read_only_hint']);
  assert.notEqual(zh['overlay.dyn_locked'], en['overlay.dyn_locked']);
  for (const locale of [zh, en]) {
    for (const key of ['overlay.dyn_read_only', 'overlay.dyn_read_only_hint', 'overlay.dyn_locked']) {
      assert.ok(!/AutoCAD|2024/i.test(locale[key]), key);
    }
  }
});

test('the overlay renders read-only boxes and never a DOM input', async () => {
  const dynamic = await readModule('components/DynamicInput.tsx');
  // The field set comes from the host projection; the rows are its pure model.
  assert.ok(dynamic.includes('dynFieldRows({'));
  assert.ok(dynamic.includes('dynFieldProjection(shell.status)'));
  assert.ok(dynamic.includes('dynFieldHostLocks(shell.status)'));
  assert.ok(dynamic.includes('hostLocked,'));
  assert.ok(dynamic.includes('dynInputFieldsEnabled(shell.status, projection?.fields ?? [])'));
  // The local entry is read through the shared store, never re-implemented here.
  assert.ok(dynamic.includes('useSyncExternalStore(\n    dynFieldEntryStore.subscribe'));
  assert.ok(dynamic.includes('dynFieldEntryFor(dynEntry, dynFieldSignature(projection))'));
  // The boxes are spans: the `.native-input` surface stays childless (no input,
  // no textarea, no contenteditable).
  assert.ok(dynamic.includes('data-kind={row.kind}'));
  assert.ok(dynamic.includes('data-locked={row.locked'));
  assert.ok(dynamic.includes("data-empty={row.value === '' ? 'true' : 'false'}"));
  assert.ok(dynamic.includes('DYN_FIELD_NO_VALUE'));
  assert.ok(!dynamic.includes('<input'));
  assert.ok(!dynamic.includes('<textarea'));
  assert.ok(!dynamic.includes('contentEditable'));
  assert.ok(dynamic.includes("document.querySelector<HTMLElement>('.native-input')"));
  // Focus and lock are shown, both from the machine's own state.
  assert.ok(dynamic.includes('LOCK_GLYPH'));
  assert.ok(dynamic.includes("t('overlay.dyn_locked')"));
  assert.ok(dynamic.includes("t('overlay.dyn_read_only')"));
  assert.ok(dynamic.includes("t('overlay.dyn_read_only_hint')"));
  // The visibility resolver still drives the prompt/coordinate halves.
  assert.ok(dynamic.includes('dynamicInputVisibility(shell.status)'));
  assert.ok(dynamic.includes('volatileStatusStore.getCursor'));
  // No product name and no hardcoded CJK in the component.
  assert.ok(!/AutoCAD|2024/.test(dynamic));
  assert.ok(!/[\u4e00-\u9fff]/.test(dynamic));
});

test('the field model carries no product name and no hardcoded CJK', async () => {
  const model = await readModule('cad/dynamic-input.ts');
  assert.ok(!/AutoCAD|2024/.test(model));
  assert.ok(!/[\u4e00-\u9fff]/.test(model));
});
