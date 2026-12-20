// The additive layout-viewport status blocks:
// * `cad_status.viewport` carries the active paper layout's current viewport
//   display on/off state (`off`), omitted when there is no paper viewport;
// * `cad_status.maxActiveViewports` carries the drawing header's `$MAXACTVP`
//   (`1..=256`), omitted without a document.
//
// Both are optional for an older host; a present block is validated strictly.
import test from 'node:test';
import assert from 'node:assert/strict';
import { parseCadStatus } from '../src/cad/cad-status.ts';

const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('absent or null viewport blocks keep parsing on an older host', () => {
  const parsed = parseCadStatus({ ...baseStatus });
  assert.equal(parsed.viewport, undefined);
  assert.equal(parsed.maxActiveViewports, undefined);
  assert.equal(parseCadStatus({ ...baseStatus, viewport: null }).viewport, null);
  assert.equal(parseCadStatus({ ...baseStatus, maxActiveViewports: null }).maxActiveViewports, null);
});

test('a present viewport block carries a real off boolean', () => {
  assert.deepEqual(parseCadStatus({ ...baseStatus, viewport: { off: true } }).viewport, { off: true });
  assert.deepEqual(parseCadStatus({ ...baseStatus, viewport: { off: false } }).viewport, { off: false });
});

test('a present maxActiveViewports is a whole integer in the documented range', () => {
  for (const value of [1, 2, 64, 256]) {
    assert.equal(
      parseCadStatus({ ...baseStatus, maxActiveViewports: value }).maxActiveViewports,
      value,
    );
  }
});

test('a malformed viewport block is a parse refusal, never a coerced state', () => {
  for (const block of [
    {}, { off: 'true' }, { off: 1 }, { off: null }, [], 'off', true,
  ]) {
    assert.throws(
      () => parseCadStatus({ ...baseStatus, viewport: block }),
      /CAD_STATUS_INVALID/,
      JSON.stringify(block),
    );
  }
});

test('an out-of-range or non-integer maxActiveViewports is refused', () => {
  for (const value of [0, 257, -1, 1.5, '64', true, Number.NaN, Number.POSITIVE_INFINITY]) {
    assert.throws(
      () => parseCadStatus({ ...baseStatus, maxActiveViewports: value }),
      /CAD_STATUS_INVALID/,
      String(value),
    );
  }
});
