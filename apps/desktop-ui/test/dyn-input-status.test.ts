// The additive `cad_status.dynamicInput` block on its two contracts:
//
// * the **strict parse** — a present block must carry one of the declared field
//   sets (`[]`, `['x','y']`, `['distance']`, `['distance','angle']`), a
//   `null`/finite base, a `null`/positive delta and a real `pickOnly`; an absent
//   one keeps parsing (an older host, or no capture);
// * the **readers** the field machine uses — the projection, the pointer and
//   dimensional input halves (`DYNMODE` bits 1 and 2) and the stable step
//   signature.
import test from 'node:test';
import assert from 'node:assert/strict';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import {
  dynDimensionalInputEnabled,
  dynFieldProjection,
  dynFieldSignature,
  dynInputFieldsEnabled,
  dynPointerInputEnabled,
  dynamicInputVisibility,
  statusDynMode,
} from '../src/cad/dynamic-input.ts';

const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

const block = {
  fields: ['x', 'y'],
  base: [1, 2, 0],
  delta: { distance: 5, angleDegrees: 90 },
  pickOnly: false,
};

test('an absent block keeps parsing and projects no field entry', () => {
  const parsed = parseCadStatus({ ...baseStatus });
  assert.equal(parsed.dynamicInput, undefined);
  assert.equal(dynFieldProjection(parsed), null);
  assert.equal(dynFieldSignature(null), '');
});

test('a present block parses verbatim and projects the machine inputs', () => {
  const parsed = parseCadStatus({ ...baseStatus, dynamicInput: block });
  assert.deepEqual(parsed.dynamicInput, block);
  assert.deepEqual(dynFieldProjection(parsed), {
    fields: ['x', 'y'], pickOnly: false, hasBase: true,
  });
  assert.equal(dynFieldSignature(dynFieldProjection(parsed)), 'x,y|value');
  // A pick step and a step with no field are both honest projections.
  const pick = parseCadStatus({
    ...baseStatus,
    dynamicInput: { fields: [], base: null, delta: null, pickOnly: true },
  });
  assert.deepEqual(dynFieldProjection(pick), { fields: [], pickOnly: true, hasBase: false });
  const ready = parseCadStatus({
    ...baseStatus,
    dynamicInput: { fields: [], base: [0, 0, 0], delta: null, pickOnly: false },
  });
  assert.equal(dynFieldProjection(ready)?.pickOnly, false);
  assert.equal(dynFieldSignature(dynFieldProjection(ready)), '|value');
  // The distance prompt reports the one field it really has.
  const radius = parseCadStatus({
    ...baseStatus,
    dynamicInput: { ...block, fields: ['distance'] },
  });
  assert.deepEqual(dynFieldProjection(radius)?.fields, ['distance']);
  // Dimensional input projects the real `distance`/`angle` pair in that order.
  const dimensional = parseCadStatus({
    ...baseStatus,
    dynamicInput: { ...block, fields: ['distance', 'angle'] },
  });
  assert.deepEqual(dynFieldProjection(dimensional)?.fields, ['distance', 'angle']);
  assert.equal(dynFieldSignature(dynFieldProjection(dimensional)), 'distance,angle|value');
});

test('a malformed block is a contract violation, never a coerced value', () => {
  const invalid = [
    null,
    'x',
    { ...block, fields: ['z'] },
    { ...block, fields: ['x', 'x'] },
    { ...block, fields: ['angle'] },
    { ...block, fields: ['x', 'angle'] },
    { ...block, fields: ['angle', 'distance'] },
    { ...block, fields: ['distance', 'x'] },
    { ...block, fields: ['distance', 'angle', 'x'] },
    { ...block, fields: 'xy' },
    { ...block, base: [1, 2] },
    { ...block, base: [1, 2, Number.NaN] },
    { ...block, pickOnly: 'no' },
    { ...block, delta: { distance: 0, angleDegrees: 90 } },
    { ...block, delta: { distance: 5, angleDegrees: 360 } },
    { ...block, delta: { distance: 5, angleDegrees: -1 } },
    { ...block, delta: { distance: 5 } },
  ];
  for (const dynamicInput of invalid) {
    assert.throws(() => parseCadStatus({ ...baseStatus, dynamicInput }), /CAD_STATUS_INVALID/,
      JSON.stringify(dynamicInput));
  }
});

test('DYNMODE bits: 1 pointer input, 2 dimensional input, 3 both; 0 off', () => {
  for (const [dynMode, pointer, dimensional] of [
    [0, false, false],
    [1, true, false],
    [2, false, true],
    [3, true, true],
  ] as const) {
    assert.equal(statusDynMode({ dynMode }), dynMode);
    assert.equal(dynPointerInputEnabled({ dynMode }), pointer, `DYNMODE ${dynMode}`);
    assert.equal(dynDimensionalInputEnabled({ dynMode }), dimensional, `DYNMODE ${dynMode}`);
    const visibility = dynamicInputVisibility({ dynMode });
    assert.equal(visibility.coordinates, pointer);
    assert.equal(visibility.dimensional, dimensional);
    // DYNPROMPT is independent of the mode split: when on, the prompt is shown
    // for every enabled mode (1, 2 or 3). It is not mode 2.
    assert.equal(visibility.prompt, dynMode !== 0, `DYNMODE ${dynMode}`);
  }
  // Fields are gated by the half they belong to, not by bit 1 alone.
  assert.equal(dynInputFieldsEnabled({ dynMode: 3 }, ['x', 'y']), true);
  assert.equal(dynInputFieldsEnabled({ dynMode: 2 }, ['x', 'y']), false);
  assert.equal(dynInputFieldsEnabled({ dynMode: 1 }, ['x', 'y']), true);
  assert.equal(dynInputFieldsEnabled({ dynMode: 3 }, ['distance', 'angle']), true);
  assert.equal(dynInputFieldsEnabled({ dynMode: 2 }, ['distance', 'angle']), true);
  assert.equal(dynInputFieldsEnabled({ dynMode: 1 }, ['distance', 'angle']), false);
  assert.equal(dynInputFieldsEnabled({ dynMode: 2 }, ['distance']), true);
  assert.equal(dynInputFieldsEnabled({ dynMode: 0 }, ['distance', 'angle']), false);
  // This build's wire carries `DYNMODE` as an unsigned 0..=3, so a negative
  // (off-but-remembered) value cannot be produced by it; a payload that carries
  // one anyway is off (`0`), which is the documented negative behavior.
  assert.equal(statusDynMode({ dynMode: -3 }), 0);
});
