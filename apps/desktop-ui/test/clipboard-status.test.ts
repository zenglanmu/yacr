// The additive `cad_status.clipboard` block on the new wire.
//
// The host publishes the session's in-process clipboard size (`{ length }`) so
// the drawing-area shortcut menu can disable the three paste rows while it is
// empty. The parse is tolerant of an absent block (older host / no session:
// paste stays the host's accept/refuse decision) and strict about a present one
// (a negative, fractional or non-number length is a contract violation, never a
// coerced empty clipboard). The reader is the one mapping the wire block to the
// `clipboardHasContent` menu fact.
import test from 'node:test';
import assert from 'node:assert/strict';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { clipboardHasContentOf } from '../src/cad/cad-status-shape.ts';

const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('an absent clipboard block keeps parsing and means "not published"', () => {
  const parsed = parseCadStatus({ ...baseStatus });
  assert.equal(parsed.clipboard, undefined);
  assert.equal(clipboardHasContentOf(parsed), undefined, 'not reported is never a guessed empty clipboard');
  assert.equal(clipboardHasContentOf({}), undefined);
  assert.equal(clipboardHasContentOf(null), undefined);
  assert.equal(clipboardHasContentOf(undefined), undefined);
});

test('a present clipboard block carries the real entry count', () => {
  const empty = parseCadStatus({ ...baseStatus, clipboard: { length: 0 } });
  assert.deepEqual(empty.clipboard, { length: 0 });
  assert.equal(clipboardHasContentOf(empty), false, 'zero entries is an empty clipboard');

  const filled = parseCadStatus({ ...baseStatus, clipboard: { length: 3 } });
  assert.deepEqual(filled.clipboard, { length: 3 });
  assert.equal(clipboardHasContentOf(filled), true, 'entries on the clipboard enable the pastes');
  assert.equal(clipboardHasContentOf({ clipboard: { length: 1 } }), true);
  assert.equal(clipboardHasContentOf({ clipboard: { length: 0 } }), false);
});

test('a malformed clipboard block is a parse refusal, never a coerced empty clipboard', () => {
  for (const block of [
    { length: -1 },
    { length: 1.5 },
    { length: '2' },
    { length: Number.NaN },
    { length: Number.POSITIVE_INFINITY },
    { length: null },
    { length: true },
    {},
    null,
    [],
    2,
    'clipboard',
  ]) {
    assert.throws(
      () => parseCadStatus({ ...baseStatus, clipboard: block }),
      /CAD_STATUS_INVALID/,
      JSON.stringify(block),
    );
  }
});
