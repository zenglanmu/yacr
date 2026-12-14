// Sheet-management write lines: the panel builds only lines the host's typed
// `LAYOUT` grammar can carry, and refuses names it cannot (whitespace, quotes,
// control characters) before any IPC. `node:test`/`node:assert/strict`, no DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  MAX_SHEET_NAME_LENGTH,
  copySheetCommand,
  deleteSheetCommand,
  newSheetCommand,
  renameSheetCommand,
  safeSheetName,
} from '../src/domains/drawing/sheet-actions.ts';

test('sheet command builders produce the exact host lines', () => {
  assert.equal(renameSheetCommand('Sheet1', 'Sheet2'), 'LAYOUT RENAME Sheet1 Sheet2');
  assert.equal(copySheetCommand('Sheet1', 'Sheet2'), 'LAYOUT COPY Sheet1 Sheet2');
  assert.equal(deleteSheetCommand('Sheet1'), 'LAYOUT DELETE Sheet1');
  assert.equal(newSheetCommand(), 'NEWSHEET');
});

test('safeSheetName trims and accepts a bounded single token', () => {
  assert.equal(safeSheetName('Sheet1'), 'Sheet1');
  assert.equal(safeSheetName('  Sheet1  '), 'Sheet1');
  assert.equal(safeSheetName('A-B_C.1'), 'A-B_C.1');
  assert.equal(safeSheetName('x'.repeat(MAX_SHEET_NAME_LENGTH)), 'x'.repeat(MAX_SHEET_NAME_LENGTH));
});

test('safeSheetName rejects empty, whitespace, quoted and control names', () => {
  const rejected = [
    '',
    '   ',
    'Sheet 1',
    'Sheet\t1',
    'Sheet\r',
    'Sheet\n',
    '\u00a0Sheet',
    '"Sheet1"',
    'Sheet"1',
    'Sheet\u0000',
    'Sheet\u0001',
    'Sheet\u001f',
    'Sheet\u007f',
    'Sheet\u0085',
    'x'.repeat(MAX_SHEET_NAME_LENGTH + 1),
  ];
  for (const value of rejected) {
    assert.equal(safeSheetName(value), null, JSON.stringify(value));
  }
  assert.equal(safeSheetName(null), null);
  assert.equal(safeSheetName(undefined), null);
  assert.equal(safeSheetName(42), null);
});

test('every builder returns null for an unsafe name', () => {
  const unsafe = ['', '   ', 'Sheet 1', '"New"', 'New\nName', '\u0000New', 'x'.repeat(65)];
  for (const name of unsafe) {
    assert.equal(renameSheetCommand('Sheet1', name), null, `rename target ${JSON.stringify(name)}`);
    assert.equal(renameSheetCommand(name, 'New'), null, `rename source ${JSON.stringify(name)}`);
    assert.equal(copySheetCommand('Sheet1', name), null, `copy target ${JSON.stringify(name)}`);
    assert.equal(copySheetCommand(name, 'New'), null, `copy source ${JSON.stringify(name)}`);
    assert.equal(deleteSheetCommand(name), null, `delete ${JSON.stringify(name)}`);
  }
});

test('no built command ever carries a whitespace-bearing name', () => {
  const commands = [
    renameSheetCommand('Sheet1', 'Sheet2'),
    copySheetCommand('Sheet1', 'Sheet2'),
    deleteSheetCommand('Sheet1'),
  ];
  for (const command of commands) {
    assert.ok(command !== null);
    // One keyword, then name tokens only (`COPY`/`RENAME` take two, `DELETE` one).
    assert.match(command, /^LAYOUT (RENAME|COPY|DELETE) \S+( \S+)?$/);
    // A whitespace name can only come from a token that itself has no spaces.
    for (const token of command.split(' ').slice(2)) {
      assert.equal(token.trim(), token);
      assert.ok(!/\s/.test(token), token);
    }
  }
  // The builders refuse rather than quote/escape a name split by a space.
  assert.equal(renameSheetCommand('Sheet 1', 'New'), null);
  assert.equal(copySheetCommand('Sheet 1', 'New'), null);
  assert.equal(deleteSheetCommand('Sheet 1'), null);
});
