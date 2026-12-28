// Sheet-management write lines: the panel builds only lines the host's typed
// `LAYOUT` grammar can carry, and refuses names it cannot (whitespace, quotes,
// control characters) before any IPC. `node:test`/`node:assert/strict`, no DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  DEFAULT_SHEET_FORMAT,
  MAX_SHEET_NAME_LENGTH,
  SHEET_FORMATS,
  copySheetCommand,
  deleteSheetCommand,
  isSheetFormat,
  newSheetCommand,
  renameSheetCommand,
  safeSheetName,
  sheetFormatCommand,
} from '../src/domains/drawing/sheet-actions.ts';
import { readCatalog, readModule } from './helpers.ts';

test('sheet command builders produce the exact host lines', () => {
  assert.equal(renameSheetCommand('Sheet1', 'Sheet2'), 'LAYOUT RENAME Sheet1 Sheet2');
  assert.equal(copySheetCommand('Sheet1', 'Sheet2'), 'LAYOUT COPY Sheet1 Sheet2');
  assert.equal(deleteSheetCommand('Sheet1'), 'LAYOUT DELETE Sheet1');
  assert.equal(newSheetCommand(), 'NEWSHEET');
});

test('sheet format lines keep the bare NEWSHEET for A4 and append other formats', () => {
  assert.equal(newSheetCommand('A4'), 'NEWSHEET');
  assert.equal(newSheetCommand('A3'), 'NEWSHEET A3');
  assert.equal(newSheetCommand('A2'), 'NEWSHEET A2');
  assert.equal(newSheetCommand('A1'), 'NEWSHEET A1');
  assert.equal(newSheetCommand('A0'), 'NEWSHEET A0');
  assert.equal(newSheetCommand('ANSI_A'), 'NEWSHEET ANSI_A');
  assert.equal(newSheetCommand('ANSI_B'), 'NEWSHEET ANSI_B');
  assert.equal(newSheetCommand('ANSI_C'), 'NEWSHEET ANSI_C');
  assert.equal(newSheetCommand('ANSI_D'), 'NEWSHEET ANSI_D');
  assert.equal(newSheetCommand('ANSI_E'), 'NEWSHEET ANSI_E');
  assert.equal(sheetFormatCommand('A4'), 'NEWSHEET');
  assert.equal(sheetFormatCommand('A3'), 'NEWSHEET A3');
  assert.equal(sheetFormatCommand('A2'), 'NEWSHEET A2');
  assert.equal(sheetFormatCommand('A1'), 'NEWSHEET A1');
  assert.equal(sheetFormatCommand('A0'), 'NEWSHEET A0');
  assert.equal(sheetFormatCommand('ANSI_A'), 'NEWSHEET ANSI_A');
  assert.equal(sheetFormatCommand('ANSI_E'), 'NEWSHEET ANSI_E');
});

test('sheet formats keep paper-size order and reject unknown values', () => {
  assert.deepEqual([...SHEET_FORMATS], [
    'A4', 'A3', 'A2', 'A1', 'A0', 'ANSI_A', 'ANSI_B', 'ANSI_C', 'ANSI_D', 'ANSI_E',
  ]);
  assert.equal(DEFAULT_SHEET_FORMAT, 'A4');
  for (const format of SHEET_FORMATS) {
    assert.equal(isSheetFormat(format), true, format);
  }
  for (const value of [
    '', 'a4', 'A5', 'B4', 'A4 ', ' A4', 'NEWSHEET',
    'ansi_a', 'ANSI', 'ANSI_F', 'ANSI A', 'ANSI_', 'ANSI_AA',
    null, undefined, 42,
  ]) {
    assert.equal(isSheetFormat(value), false, JSON.stringify(value));
    assert.equal(sheetFormatCommand(value), null, JSON.stringify(value));
  }
  // The panel passes a typed SheetFormat; a runtime stray falls back to A4
  // instead of being forwarded as an arbitrary token.
  assert.equal(newSheetCommand('A5'), 'NEWSHEET');
  assert.equal(newSheetCommand('a4'), 'NEWSHEET');
  assert.equal(newSheetCommand('ANSI_F'), 'NEWSHEET');
});

test('the Sheet List adds a sheet-format select wired to the one command funnel', async () => {
  const source = await readModule('domains/drawing/SheetList.tsx');
  assert.ok(source.includes("import type { SheetFormat } from './sheet-actions.ts';"));
  assert.ok(source.includes('DEFAULT_SHEET_FORMAT'));
  assert.ok(source.includes('SHEET_FORMATS'));
  assert.ok(source.includes('isSheetFormat'));
  assert.ok(source.includes('useState<SheetFormat>(DEFAULT_SHEET_FORMAT)'));
  assert.ok(source.includes('setFormat(next)'));
  assert.ok(source.includes('<select'));
  assert.ok(source.includes('className="drawing-sheets__format"'));
  assert.ok(source.includes("aria-label={t('drawing.sheets.format')}"));
  assert.ok(source.includes('value={format}'));
  assert.ok(source.includes('{SHEET_FORMATS.map(option => ('));
  assert.ok(source.includes('<option key={option} value={option}>{option}</option>'));
  assert.ok(source.includes('newSheetCommand(format)'));
  assert.equal(source.includes('newSheetCommand()'), false, 'the panel always passes the selected format');
  assert.equal(
    (source.match(/invoke\('cad_command'/g) ?? []).length,
    2,
    'the panel keeps the SPACE switch and the one command funnel',
  );
  assert.equal(source.includes('fetch('), false, 'no second command channel');
  assert.equal(source.includes('localStorage'), false, 'no new storage');
  assert.equal(source.includes('sessionStorage'), false, 'no new storage');
  assert.equal(/[\u4e00-\u9fff]/.test(source), false, 'no hard-coded CJK in the panel');
  const lines = source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
  assert.ok(lines <= 1000, `SheetList.tsx has ${lines} lines`);
});

test('both catalogs carry the sheet-format copy and the updated empty/hint sentences', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['drawing.sheets.format'], '图纸格式');
  assert.equal(en['drawing.sheets.format'], 'Sheet format');
  assert.match(zh['drawing.sheets.empty'], /图纸格式/);
  assert.match(zh['drawing.sheets.empty'], /新建图纸/);
  assert.match(en['drawing.sheets.empty'], /sheet format/);
  assert.match(en['drawing.sheets.empty'], /New sheet/);
  assert.match(zh['drawing.sheets.hint'], /A4\/A3\/A2\/A1\/A0/);
  assert.match(en['drawing.sheets.hint'], /A4\/A3\/A2\/A1\/A0/);
  assert.match(zh['drawing.sheets.hint'], /ANSI_A\/ANSI_B\/ANSI_C\/ANSI_D\/ANSI_E/);
  assert.match(en['drawing.sheets.hint'], /ANSI_A\/ANSI_B\/ANSI_C\/ANSI_D\/ANSI_E/);
  assert.match(en['drawing.sheets.hint'], /Title-block text/);
  assert.match(en['drawing.sheets.hint'], /view\/annotation editing/);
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
