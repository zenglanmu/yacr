// `WELDCUTLISTEXPORT <path.csv>`: the Drawing Tables panel's weldment cut-list
// CSV export.
//
// The typed line is the only new surface: the host derives the rows with the
// same `weldment_cut_rows` projection the paper `WELDCUTLIST` table prints,
// quotes them as RFC 4180 CSV and writes the file through its one file channel.
// These contracts pin the local path grammar, the mechanical-only admission,
// the case-preserving path tail, the bilingual copy and the panel wiring to the
// one `cad_command` funnel (no second IPC, no storage).
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  weldCutListExportCommand,
  weldCutListExportPathValid,
} from '../src/domains/drawing/tables.ts';

setCommandCatalog(HOST_NAMES);

const loaded = {
  documentLabel: 'fixture.dwg',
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

test('weldCutListExportCommand keeps the typed path and mirrors the host .csv grammar', () => {
  assert.equal(
    weldCutListExportCommand('/tmp/Cut List.csv'),
    'WELDCUTLISTEXPORT /tmp/Cut List.csv',
  );
  assert.equal(
    weldCutListExportCommand('  C:\\Work\\Plan.CSV  '),
    'WELDCUTLISTEXPORT C:\\Work\\Plan.CSV',
  );
  assert.equal(weldCutListExportCommand('a.csv'), 'WELDCUTLISTEXPORT a.csv');
  for (const bad of ['', '   ', 'a.txt', 'a', '.csv.bak', 'a\nb.csv', 'a\u0000.csv', 'a.csv\u0007']) {
    assert.equal(weldCutListExportCommand(bad), null, JSON.stringify(bad));
    assert.equal(weldCutListExportPathValid(bad), false, JSON.stringify(bad));
  }
  assert.equal(weldCutListExportPathValid('b.csv'), true);
});

test('WELDCUTLISTEXPORT is an admitted argument command that preserves the path tail', () => {
  assert.ok('WELDCUTLISTEXPORT' in ARGUMENT_COMMANDS);
  assert.equal(ARGUMENT_COMMANDS.WELDCUTLISTEXPORT.parse('out.csv'), true);
  assert.equal(ARGUMENT_COMMANDS.WELDCUTLISTEXPORT.parse('C:\\Work\\Plan.CSV'), true);
  assert.equal(ARGUMENT_COMMANDS.WELDCUTLISTEXPORT.parse('out.txt'), false);
  assert.equal(ARGUMENT_COMMANDS.WELDCUTLISTEXPORT.parse(''), false);
  assert.equal(ARGUMENT_COMMANDS.WELDCUTLISTEXPORT.parse('a\u0000.csv'), false);
  const typed = 'WELDCUTLISTEXPORT /tmp/Cut List.csv';
  const admission = admitCommandText(typed, { status: loaded, domain: 'mechanical' });
  assert.equal(admission.kind, 'admitted');
  assert.equal(admission.reasonKey, null);
  assert.equal(admission.command, typed);
  assert.equal(
    commandTextForHost(splitCommandText(typed), typed),
    typed,
    'the path tail keeps its typed case and spaces',
  );
  // The bare selector keeps the name-only funnel; the host refuses the
  // text-less IPC form by name (`weldcutlistexport.needs_path`).
  assert.equal(ARGUMENT_COMMANDS.WELDCUTLISTEXPORT.requiresArgument, undefined);
  const bare = admitCommandText('WELDCUTLISTEXPORT', { status: loaded, domain: 'mechanical' });
  assert.equal(bare.kind, 'admitted');
  assert.equal(bare.command, 'WELDCUTLISTEXPORT');
});

test('WELDCUTLISTEXPORT belongs to the mechanical domain only', () => {
  assert.deepEqual(commandOwnerDomains('WELDCUTLISTEXPORT'), ['mechanical']);
  assert.equal(commandAllowedInDomain('WELDCUTLISTEXPORT', 'mechanical'), true);
  assert.equal(commandAllowedInDomain('weldcutlistexport', 'mechanical'), true, 'case-insensitive');
  for (const other of ['cad2d', 'bim', 'concept']) {
    assert.equal(commandAllowedInDomain('WELDCUTLISTEXPORT', other), false, other);
    const refusal = admitCommandText('WELDCUTLISTEXPORT out.csv', { status: loaded, domain: other });
    assert.equal(refusal.kind, 'unsupported', other);
    assert.equal(refusal.reasonKey, 'command.domain', other);
  }
});

test('the catalog advertises WELDCUTLISTEXPORT with bilingual copy', async () => {
  const entry = COMMAND_CATALOG.find(command => command.id === 'WELDCUTLISTEXPORT');
  assert.deepEqual(
    { ...entry },
    {
      id: 'WELDCUTLISTEXPORT',
      labelKey: 'draw.kind.weldcutlistexport',
      icon: 'table',
      group: 'annotate',
    },
  );
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'draw.kind.weldcutlistexport',
    'draw.kind.weldcutlistexport.hint',
    'drawing.tables.export',
    'drawing.tables.export_path',
    'drawing.tables.export_placeholder',
    'drawing.tables.export_hint',
    'drawing.tables.export_invalid',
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
  assert.notEqual(zh['drawing.tables.export_hint'], en['drawing.tables.export_hint']);
});

test('the Drawing Tables panel wires the path input and Export button to the one command funnel', async () => {
  const source = await readModule('domains/drawing/DrawingTablesPanel.tsx');
  assert.ok(source.includes('weldCutListExportCommand(exportPath)'));
  assert.ok(source.includes("t('drawing.tables.export_path')"));
  assert.ok(source.includes("t('drawing.tables.export')"));
  assert.ok(source.includes("t('drawing.tables.export_hint')"));
  assert.ok(source.includes("t('drawing.tables.export_invalid')"));
  assert.ok(source.includes("invoke('cad_command', { command })"));
  assert.ok(source.includes('setError(reason instanceof Error ? reason.message : String(reason))'));
  assert.ok(source.includes('role="alert"'), 'the host refusal is shown verbatim in the alert');
  assert.equal(
    (source.match(/invoke\(/g) ?? []).length,
    1,
    'the panel keeps the one cad_command call',
  );
  assert.equal(source.includes('fetch('), false, 'no second command channel');
  assert.equal(source.includes('localStorage'), false, 'no new storage');
  assert.equal(/[\u4e00-\u9fff]/.test(source), false, 'no hard-coded CJK in the panel');

  const model = await readModule('domains/drawing/tables.ts');
  assert.equal(model.includes('invoke('), false, 'the path builder stays pure');
  assert.equal(/[\u4e00-\u9fff]/.test(model), false, 'no hard-coded CJK in the tables model');
});

test('the touched UI sources stay inside the 1000-line gate', async () => {
  for (const file of [
    'domains/drawing/tables.ts',
    'domains/drawing/DrawingTablesPanel.tsx',
    'commands/argument-commands.ts',
    'commands/command-text.ts',
    'commands/command-domains.ts',
    'commands/catalog.ts',
  ]) {
    const source = await readModule(file);
    const lines = source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
    assert.ok(lines <= 1000, `${file} has ${lines} lines`);
  }
});
