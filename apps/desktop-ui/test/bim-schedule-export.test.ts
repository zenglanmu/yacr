// `BIMEXPORT <path.csv>`: the Schedules tray's CSV export.
//
// The typed line is the only new surface: the host owns the document-wide BIM
// rows (same `cad_bim_query` semantics), the RFC 4180 CSV and the file write.
// These contracts pin the local path grammar, the BIM-only domain admission, the
// document scoping, the bilingual copy and the panel wiring to the one command
// funnel — never a second IPC path and never a fake success.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import {
  NO_DOCUMENT_KEY, admitCommandText, setCommandCatalog,
} from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS, DOCUMENT_SCOPED_COMMANDS } from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  bimExportCommand,
  bimExportPathValid,
  bimExportReady,
} from '../src/domains/bim/schedule-model.ts';

setCommandCatalog(HOST_NAMES);

const loaded = {
  documentLabel: 'fixture.ifc',
  entityCount: 4,
  loading: false,
  canOpen: true,
  canNew: true,
  gridEnabled: true,
  snapGridEnabled: false,
  snapSpacing: 10,
  orthoEnabled: false,
  canSave: true,
  canPlot: true,
  canFit: true,
};

const noDocument = { ...loaded, documentLabel: null };

test('bimExportCommand keeps the typed path and mirrors the host .csv grammar', () => {
  assert.equal(
    bimExportCommand('/tmp/Outlet Schedule.csv'),
    'BIMEXPORT /tmp/Outlet Schedule.csv',
  );
  assert.equal(bimExportCommand('  C:\\Work\\Plan.CSV  '), 'BIMEXPORT C:\\Work\\Plan.CSV');
  assert.equal(bimExportCommand('a.csv'), 'BIMEXPORT a.csv');
  for (const bad of ['', '   ', 'a.txt', 'a', '.csv.bak', 'a\nb.csv', 'a\u0000.csv', 'a.csv\u0007']) {
    assert.equal(bimExportCommand(bad), null, JSON.stringify(bad));
    assert.equal(bimExportPathValid(bad), false, JSON.stringify(bad));
  }
  assert.equal(bimExportPathValid('b.csv'), true);
});

test('the export action requires a document, an admitted command, rows and a valid path', () => {
  const base = {
    path: 'out.csv',
    documentOpen: true,
    commandAdmitted: true,
    componentTotal: 3,
  };
  assert.equal(bimExportReady(base), true);
  assert.equal(bimExportReady({ ...base, documentOpen: false }), false);
  assert.equal(bimExportReady({ ...base, commandAdmitted: false }), false);
  assert.equal(bimExportReady({ ...base, componentTotal: 0 }), false);
  assert.equal(bimExportReady({ ...base, componentTotal: null }), false);
  assert.equal(bimExportReady({ ...base, path: 'out.txt' }), false);
  assert.equal(bimExportReady({ ...base, path: '' }), false);
});

test('BIMEXPORT is an admitted argument command that preserves the path tail', () => {
  assert.ok('BIMEXPORT' in ARGUMENT_COMMANDS);
  assert.equal(ARGUMENT_COMMANDS.BIMEXPORT.parse('out.csv'), true);
  assert.equal(ARGUMENT_COMMANDS.BIMEXPORT.parse('out.txt'), false);
  assert.equal(ARGUMENT_COMMANDS.BIMEXPORT.parse(''), false);
  const typed = 'BIMEXPORT /tmp/Outlet Schedule.csv';
  const admission = admitCommandText(typed, { status: loaded, domain: 'bim' });
  assert.equal(admission.kind, 'admitted');
  assert.equal(admission.reasonKey, null);
  assert.equal(admission.command, typed);
  assert.equal(
    commandTextForHost(splitCommandText(typed), typed),
    typed,
    'the path tail keeps its typed case and spaces',
  );
  // The bare word stays a selector; the host refuses the text-less IPC form by
  // name (`bimexport.needs_path`), never a fabricated path.
  assert.equal(admitCommandText('BIMEXPORT', { status: loaded, domain: 'bim' }).kind, 'admitted');
});

test('BIMEXPORT belongs to the BIM domain only', () => {
  assert.deepEqual(commandOwnerDomains('BIMEXPORT'), ['bim']);
  assert.equal(commandAllowedInDomain('BIMEXPORT', 'bim'), true);
  assert.equal(commandAllowedInDomain('bimexport', 'bim'), true, 'case-insensitive');
  for (const other of ['cad2d', 'concept', 'mechanical']) {
    assert.equal(commandAllowedInDomain('BIMEXPORT', other), false, other);
    const refusal = admitCommandText('BIMEXPORT out.csv', { status: loaded, domain: other });
    assert.equal(refusal.kind, 'unsupported', other);
    assert.equal(refusal.reasonKey, 'command.domain', other);
  }
});

test('BIMEXPORT is document-scoped: the start page refuses it before IPC', () => {
  assert.ok(DOCUMENT_SCOPED_COMMANDS.includes('BIMEXPORT'));
  const start = admitCommandText('BIMEXPORT out.csv', { status: noDocument, domain: 'bim' });
  assert.equal(start.kind, 'unavailable');
  assert.equal(start.reasonKey, NO_DOCUMENT_KEY);
});

test('the catalog advertises BIMEXPORT with bilingual copy free of product/version names', async () => {
  const entry = COMMAND_CATALOG.find(command => command.id === 'BIMEXPORT');
  assert.deepEqual(
    { ...entry },
    { id: 'BIMEXPORT', labelKey: 'draw.kind.bimexport', icon: 'table', group: 'annotate' },
  );
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'draw.kind.bimexport',
    'bim.schedule.export',
    'bim.schedule.export_path',
    'bim.schedule.export_placeholder',
    'bim.schedule.export_hint',
    'bim.schedule.export_no_document',
    'bim.schedule.export_empty',
    'bim.schedule.export_path_invalid',
    'bim.schedule.export_unavailable',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim() !== '', `zh ${key}`);
    assert.ok(en[key].trim() !== '', `en ${key}`);
    assert.equal(/autocad/i.test(zh[key]), false, `zh ${key} names the reference product`);
    assert.equal(/autocad/i.test(en[key]), false, `en ${key} names the reference product`);
    assert.equal(zh[key].includes('2024'), false, `zh ${key} pins a release year`);
    assert.equal(en[key].includes('2024'), false, `en ${key} pins a release year`);
  }
  assert.notEqual(zh['bim.schedule.export_hint'], en['bim.schedule.export_hint']);
});

test('the Schedules panel wires the path input and Export button to the one command funnel', async () => {
  const source = await readModule('domains/bim/BimSchedule.tsx');
  assert.ok(source.includes("shell.canCommand('BIMEXPORT')"));
  assert.ok(source.includes('bimExportCommand(exportPath)'));
  assert.ok(source.includes('bimExportReady({'));
  assert.ok(source.includes('shell.runCommand(exportCommand)'));
  assert.ok(source.includes("t('bim.schedule.export_path')"));
  assert.ok(source.includes("t('bim.schedule.export')"));
  assert.ok(source.includes("t('bim.schedule.export_empty')"));
  assert.ok(source.includes('disabled={!canExport}'));
  assert.equal(source.includes("invoke('cad_command'"), false, 'no second command channel');
  assert.equal(/[\u4e00-\u9fff]/.test(source), false, 'no hard-coded CJK in the panel');
  const model = await readModule('domains/bim/schedule-model.ts');
  assert.equal(/[\u4e00-\u9fff]/.test(model), false, 'no hard-coded CJK in the schedule model');
});
