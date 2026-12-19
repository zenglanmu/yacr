// The grip square size on the two wires it travels on:
//
// * `cad_settings.gripSize` — the editable value the Options row seeds from and
//   writes back through `cad_set_setting`; and
// * `cad_status.gripSize` — the additive optional block (`{ sizeDip }`) a
//   chrome-side reader uses to size itself from the very same number.
//
// The parse is strict about a present block (a zero, a fraction or an
// out-of-range value is a contract violation, never a clamped guess) and
// tolerant about an absent one (an older host keeps parsing).
import test from 'node:test';
import assert from 'node:assert/strict';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { draftFromSettings, fieldById, validateField } from '../src/options/options.ts';

const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('an absent gripSize block keeps parsing on an older host', () => {
  const parsed = parseCadStatus({ ...baseStatus });
  assert.equal(parsed.gripSize, undefined);
  // The value is optional, so "not reported" is never invented as the default.
  assert.equal(draftFromSettings({}).gripSize, null);
});

test('a present gripSize block carries the host value in logical pixels', () => {
  for (const sizeDip of [1, 5, 18, 255]) {
    const parsed = parseCadStatus({ ...baseStatus, gripSize: { sizeDip } });
    assert.deepEqual(parsed.gripSize, { sizeDip });
  }
  // `null` is the host's own "nothing to report" answer, not a malformed block.
  assert.equal(parseCadStatus({ ...baseStatus, gripSize: null }).gripSize, null);
  // The status block and the settings field are the same number: a size the
  // status reports is a size the Options row seeds as editable text.
  const parsed = parseCadStatus({ ...baseStatus, gripSize: { sizeDip: 18 } });
  assert.equal(draftFromSettings({ gripSize: parsed.gripSize.sizeDip }).gripSize, '18');
});

test('a malformed gripSize block is a parse refusal, never a clamped value', () => {
  for (const block of [
    { sizeDip: 0 },
    { sizeDip: 256 },
    { sizeDip: -1 },
    { sizeDip: 2.5 },
    { sizeDip: '5' },
    { sizeDip: null },
    {},
    [],
    '5',
    5,
  ]) {
    assert.throws(
      () => parseCadStatus({ ...baseStatus, gripSize: block }),
      /CAD_STATUS_INVALID/,
      `${JSON.stringify(block)} must be refused`,
    );
  }
});

test('the options row and the status block agree on the accepted range', () => {
  // Both ends of the host's own `1..=255` are legal on both wires; 0 is not a
  // size on either, so the UI and the strict parse cannot disagree.
  const field = fieldById('gripSize');
  assert.equal(field.min, 1);
  assert.equal(field.max, 255);
  for (const sizeDip of [1, 255]) {
    assert.equal(validateField('gripSize', String(sizeDip)), null);
    assert.doesNotThrow(() => parseCadStatus({ ...baseStatus, gripSize: { sizeDip } }));
  }
  assert.notEqual(validateField('gripSize', '0'), null);
  assert.throws(() => parseCadStatus({ ...baseStatus, gripSize: { sizeDip: 0 } }), /CAD_STATUS_INVALID/);
});
