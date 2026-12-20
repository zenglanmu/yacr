// The current table cell on its two wires:
//
// * `cad_status.tableCell` — the additive optional block the host projects from
//   the cell the user is pointing at (a 1-based `(row, col)` on one table
//   entity, plus that table's grid dimensions); and
// * the contextual Table tab, which turns its cell-addressed rows into real
//   commands from that block.
//
// The parse is strict about a present block (a zero, a fraction, a negative or an
// address outside the reported grid is a contract violation, never a clamped
// guess) and tolerant about an absent one (an older host keeps parsing, and the
// ribbon then keeps every cell-addressed row pending).
import test from 'node:test';
import assert from 'node:assert/strict';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { tableCellOf } from '../src/cad/cad-status-shape.ts';

const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('an absent tableCell block keeps parsing on an older host', () => {
  const parsed = parseCadStatus({ ...baseStatus });
  assert.equal(parsed.tableCell, undefined);
  assert.equal(tableCellOf(parsed), null, 'not reported is never a fabricated cell');
  // `null` is the host's own "no cell is picked" answer, not a malformed block.
  assert.equal(parseCadStatus({ ...baseStatus, tableCell: null }).tableCell, null);
  assert.equal(tableCellOf({}), null);
  assert.equal(tableCellOf(null), null);
});

test('a present tableCell block carries the 1-based address and the grid', () => {
  const parsed = parseCadStatus({
    ...baseStatus,
    tableCell: { entityId: '42', row: 2, col: 3, rows: 5, cols: 4 },
  });
  assert.deepEqual(parsed.tableCell, { entityId: '42', row: 2, col: 3, rows: 5, cols: 4 });
  assert.deepEqual(tableCellOf(parsed), parsed.tableCell);
  // The grid dimensions are optional: a host that cannot report them still gives
  // a usable address, and the ribbon then keeps only the rows it can prove.
  const bare = parseCadStatus({ ...baseStatus, tableCell: { entityId: '42', row: 1, col: 1 } });
  assert.deepEqual(bare.tableCell, { entityId: '42', row: 1, col: 1 });
});

test('a malformed tableCell block is a parse refusal, never a clamped address', () => {
  for (const block of [
    { entityId: '42', row: 0, col: 1 },
    { entityId: '42', row: 1, col: 0 },
    { entityId: '42', row: -1, col: 1 },
    { entityId: '42', row: 1.5, col: 1 },
    { entityId: '42', row: '1', col: 1 },
    { entityId: '', row: 1, col: 1 },
    { entityId: '  ', row: 1, col: 1 },
    { row: 1, col: 1 },
    // An address the reported grid cannot hold is exactly the wrong-cell case the
    // block exists to prevent, so it is refused rather than clamped.
    { entityId: '42', row: 6, col: 1, rows: 5, cols: 4 },
    { entityId: '42', row: 1, col: 5, rows: 5, cols: 4 },
    // A reported dimension must be a real positive count.
    { entityId: '42', row: 1, col: 1, rows: 0, cols: 4 },
    { entityId: '42', row: 1, col: 1, rows: 5, cols: -4 },
    { entityId: '42', row: 1, col: 1, rows: 5.5, cols: 4 },
  ]) {
    assert.throws(() => parseCadStatus({ ...baseStatus, tableCell: block }),
      /CAD_STATUS_INVALID/, JSON.stringify(block));
  }
  for (const block of [1, 'cell', true, []]) {
    assert.throws(() => parseCadStatus({ ...baseStatus, tableCell: block }), /CAD_STATUS_INVALID/);
  }
});

test('a reported tableCell state byte is optional and strictly one whole byte', () => {
  // Absent keeps the pre-lock shape; a present byte is carried verbatim.
  const locked = parseCadStatus({
    ...baseStatus,
    tableCell: { entityId: '42', row: 2, col: 3, rows: 5, cols: 4, state: 0x11 },
  });
  assert.equal(locked.tableCell.state, 0x11, 'content+format lock bits survive the parse');
  const unlocked = parseCadStatus({
    ...baseStatus,
    tableCell: { entityId: '42', row: 2, col: 3, state: 0 },
  });
  assert.equal(unlocked.tableCell.state, 0);
  for (const state of [256, -1, 1.5, '17', null, true]) {
    assert.throws(
      () => parseCadStatus({
        ...baseStatus,
        tableCell: { entityId: '42', row: 1, col: 1, state },
      }),
      /CAD_STATUS_INVALID/,
      `state ${JSON.stringify(state)} must be refused`,
    );
  }
});

test('a reported tableCell format triple is verbatim and strictly shaped', () => {
  const format = {
    dataType: 'Decimal Number',
    unitType: 'Distance',
    formatString: '%lu2%pr2%th44',
  };
  const parsed = parseCadStatus({
    ...baseStatus,
    tableCell: { entityId: '42', row: 2, col: 3, rows: 5, cols: 4, format },
  });
  assert.deepEqual(parsed.tableCell.format, format, 'the stored triple survives unchanged');
  // An unknown stored token is still a real database value (verbatim), so it is
  // carried rather than rewritten here; the dialog reports the parse refusal.
  const unmodelled = {
    dataType: '123', unitType: '45', formatString: '%lu1',
  };
  assert.deepEqual(
    parseCadStatus({
      ...baseStatus,
      tableCell: { entityId: '42', row: 1, col: 1, format: unmodelled },
    }).tableCell.format,
    unmodelled,
  );
  // `format` itself is optional (an older host omits it), but when present it
  // must be an object with all three string members and a non-empty type/unit.
  for (const badFormat of [
    null,
    'General',
    1,
    [],
    {},
    { dataType: 'General', unitType: 'Unitless' },
    { dataType: 'General', unitType: 'Unitless', formatString: 12 },
    { dataType: '', unitType: 'Unitless', formatString: '' },
    { dataType: 'General', unitType: '   ', formatString: '' },
    { dataType: null, unitType: 'Unitless', formatString: '' },
    { dataType: 'General', unitType: 'Unitless', formatString: null },
  ]) {
    assert.throws(
      () => parseCadStatus({
        ...baseStatus,
        tableCell: { entityId: '42', row: 1, col: 1, format: badFormat },
      }),
      /CAD_STATUS_INVALID/,
      `format ${JSON.stringify(badFormat)} must be refused`,
    );
  }
});
