// The drawing revision surface contract: the pure command builders, the typed
// argument grammar, the `cad_status.revisions` wire block and the Drawing
// Tables panel's revision section. No screenshot and no host call is made here.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  revisionAddCommand,
  revisionAddError,
  revisionClearCommand,
  revisionDeleteCommand,
  revisionTableCommand,
} from '../src/domains/drawing/revisions.ts';
import { paperTableCommand } from '../src/domains/drawing/tables.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';

const base = {
  documentLabel: null, entityCount: null, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: false, canPlot: false, canFit: false,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('the revision builders trim, normalize and refuse malformed input', () => {
  assert.equal(revisionAddCommand('  tighten tolerance  '), 'REVISION ADD tighten tolerance');
  assert.equal(revisionAddCommand(''), null);
  assert.equal(revisionAddCommand('   '), null);
  assert.equal(revisionAddCommand('bad\u0007text'), null);
  assert.equal(
    revisionAddCommand(' tighten ', ' 2026-01-15 ', ' A. Reviewer '),
    'REVISION ADD tighten DATE 2026-01-15 APPROVED A. Reviewer',
  );
  assert.equal(revisionAddCommand('tighten', '   ', ''), 'REVISION ADD tighten');
  assert.equal(revisionAddCommand('tighten', '', '  '), 'REVISION ADD tighten');
  assert.equal(revisionAddCommand('tighten', '2026 01', ''), null);
  assert.equal(revisionAddCommand('tighten', '', 'bad\u0007name'), null);
  assert.equal(revisionAddCommand('tighten', 'x'.repeat(33), ''), null);
  assert.equal(revisionAddCommand('tighten', '\u65e5'.repeat(11), ''), null);
  assert.equal(
    revisionAddCommand('tighten', '\u65e5'.repeat(10), ''),
    `REVISION ADD tighten DATE ${'\u65e5'.repeat(10)}`,
  );
  assert.equal(revisionAddError('', '', ''), 'drawing.revisions.invalid_description');
  assert.equal(revisionAddError('tighten', '2026 01', ''), 'drawing.revisions.invalid_date');
  assert.equal(revisionAddError('tighten', '', 'bad\u0007'), 'drawing.revisions.invalid_approved');
  assert.equal(revisionAddError('tighten', '2026-01-15', 'A. Reviewer'), null);
  assert.equal(revisionDeleteCommand(' a '), 'REVISION DELETE A');
  assert.equal(revisionDeleteCommand(''), null);
  assert.equal(revisionDeleteCommand('A B'), null);
  assert.equal(revisionDeleteCommand('A\u0001'), null);
  assert.equal(revisionClearCommand(), 'REVISION CLEAR');
  assert.equal(revisionTableCommand(10, -2.5), 'REVISIONTABLE 10 -2.5');
  assert.equal(revisionTableCommand('x', 0), null);
  assert.equal(revisionTableCommand(0, Infinity), null);
  assert.equal(paperTableCommand('REVISIONTABLE', 3, 4), 'REVISIONTABLE 3 4');
});

test('a revision description keeps its typed case and spacing on the wire', () => {
  const text = 'revision add Tighten  Tolerance';
  const split = splitCommandText(text);
  assert.equal(split.name, 'REVISION');
  assert.equal(commandTextForHost(split, text), 'REVISION add Tighten  Tolerance');
});

test('the command line admits the revision row and table grammars', () => {
  const parse = ARGUMENT_COMMANDS.REVISION.parse;
  for (const text of [
    'ADD tighten tolerance', 'add Tightened tolerance', 'ADD a', 'DELETE A', 'delete ab',
    'CLEAR', 'clear',
    'ADD tighten DATE 2026-01-15', 'ADD tighten APPROVED A. Reviewer',
    'ADD tighten DATE 2026-01-15 APPROVED A. Reviewer',
    'ADD tighten APPROVED A. Reviewer DATE 2026-01-15',
    'add tighten date 2026-01-15 approved A. Reviewer', 'ADD MOVE DATE',
  ]) {
    assert.equal(parse(text), true, text);
  }
  for (const text of [
    '', 'ADD', 'ADD   ', 'DELETE', 'DELETE A B', 'CLEAR extra', 'BOGUS A',
    'ADD bad\u0007text', 'DELETE A\u0001', 'ADD DATE 2026-01-15',
    'ADD desc DATE bad\u0007date', 'ADD desc APPROVED bad\u0007name',
  ]) {
    assert.equal(parse(text), false, JSON.stringify(text));
  }
  const table = ARGUMENT_COMMANDS.REVISIONTABLE.parse;
  assert.equal(table('10 -2.5'), true);
  for (const text of ['', '1', '1 2 3', 'x 2', '1 NaN']) {
    assert.equal(table(text), false, JSON.stringify(text));
  }
  const ids = new Set(COMMAND_CATALOG.map(row => row.id));
  assert.ok(ids.has('REVISION'));
  assert.ok(ids.has('REVISIONTABLE'));
  assert.equal(COMMAND_CATALOG.find(row => row.id === 'REVISION')?.labelKey, 'draw.kind.revision');
  assert.equal(
    COMMAND_CATALOG.find(row => row.id === 'REVISIONTABLE')?.labelKey,
    'draw.kind.revisiontable',
  );
});

test('cad_status.revisions is optional, defaults to empty and rejects malformed rows', () => {
  const older = { ...base };
  assert.equal(parseCadStatus(older), older);
  const withRows = { ...base, revisions: [{ label: 'A', description: 'Initial release' }] };
  assert.deepEqual(parseCadStatus(withRows).revisions, withRows.revisions);
  const withDetails = {
    ...base,
    revisions: [
      { label: 'A', description: 'Initial release', date: '2026-01-15', approved: 'A. Reviewer' },
      { label: 'B', description: 'Tightened tolerance', date: '', approved: '' },
    ],
  };
  assert.deepEqual(parseCadStatus(withDetails).revisions, withDetails.revisions);
  assert.throws(
    () => parseCadStatus({ ...base, revisions: [{ label: 'a', description: 'Initial release' }] }),
    /CAD_STATUS_INVALID/,
  );
  assert.throws(
    () => parseCadStatus({ ...base, revisions: [{ label: 'A', description: '   ' }] }),
    /CAD_STATUS_INVALID/,
  );
  for (const detail of [
    { date: '2026 01' }, { approved: 'A\u0007B' }, { date: 'x'.repeat(33) },
    { date: 7 }, { approved: null },
  ]) {
    assert.throws(
      () => parseCadStatus({
        ...base,
        revisions: [{ label: 'A', description: 'Initial release', ...detail }],
      }),
      /CAD_STATUS_INVALID/,
      JSON.stringify(detail),
    );
  }
});

test('the panel reads the real revision status and dispatches the five typed lines', async () => {
  const source = await readModule('domains/drawing/DrawingTablesPanel.tsx');
  assert.match(source, /shell\.status\?\.revisions \?\? \[\]/);
  assert.match(source, /revisionAddCommand\(revisionDescription, revisionDate, revisionApproved\)/);
  assert.match(source, /revisionAddError\(revisionDescription, revisionDate, revisionApproved\)/);
  assert.match(source, /revisionDeleteCommand\(row\.label\)/);
  assert.match(source, /revisionClearCommand\(\)/);
  assert.match(source, /revisionTableCommand\(x, y\)/);
  assert.match(source, /invoke\('cad_command', \{ command \}\)/);
  assert.match(source, /role="alert"/);
  assert.match(source, /drawing\.revisions\.clear_confirm/);
  assert.match(source, /drawing\.revisions\.empty/);
  assert.match(source, /drawing\.revisions\.table/);
  assert.match(source, /drawing\.revisions\.no_sheet/);
  assert.match(source, /drawing\.revisions\.invalid_description/);
  assert.match(source, /drawing\.revisions\.invalid_label/);
  assert.match(source, /drawing\.revisions\.invalid_table/);
  assert.match(source, /drawing\.revisions\.date_placeholder/);
  assert.match(source, /drawing\.revisions\.approved_placeholder/);
  assert.match(source, /row\.date/);
  assert.match(source, /row\.approved/);
  assert.equal(/localStorage|sessionStorage|cad_set_|invoke\('[^']+'/.test(source.replace(/invoke\('cad_command', \{ command \}\)/g, '')), false);
  assert.ok(source.split('\n').length <= 1000);
});

test('both catalogs carry the revision copy', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'draw.kind.revision', 'draw.kind.revisiontable',
    'drawing.revisions.title', 'drawing.revisions.hint', 'drawing.revisions.description',
    'drawing.revisions.date', 'drawing.revisions.date_placeholder',
    'drawing.revisions.approved', 'drawing.revisions.approved_placeholder',
    'drawing.revisions.add', 'drawing.revisions.delete', 'drawing.revisions.clear',
    'drawing.revisions.clear_confirm', 'drawing.revisions.empty', 'drawing.revisions.table',
    'drawing.revisions.invalid_description', 'drawing.revisions.invalid_date',
    'drawing.revisions.invalid_approved', 'drawing.revisions.invalid_label',
    'drawing.revisions.invalid_table', 'drawing.revisions.no_sheet',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key}`);
  }
});
