// `REVISIONTABLEEXPORT <path.csv>`: the Drawing Tables panel's revision-table
// CSV export.
//
// The typed line mirrors the host path grammar, is mechanical-only, keeps the
// typed path tail and dispatches through the one `cad_command` funnel. The rows
// are the same derivation the paper `REVISIONTABLE` table prints and stay
// host-owned.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  revisionTableExportCommand,
  revisionTableExportPathValid,
} from '../src/domains/drawing/tables.ts';

setCommandCatalog(HOST_NAMES);

const loaded = {
  documentLabel: 'fixture.slddrw',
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

const ID = 'REVISIONTABLEEXPORT';
const LABEL_KEY = 'draw.kind.revisiontableexport';

test('the revision-table export builder keeps the typed path and mirrors the host .csv grammar', () => {
  assert.equal(
    revisionTableExportCommand('/tmp/Cut List.csv'),
    'REVISIONTABLEEXPORT /tmp/Cut List.csv',
  );
  assert.equal(
    revisionTableExportCommand('  C:\\Work\\Plan.CSV  '),
    'REVISIONTABLEEXPORT C:\\Work\\Plan.CSV',
  );
  assert.equal(revisionTableExportCommand('a.csv'), 'REVISIONTABLEEXPORT a.csv');
  for (const bad of ['', '   ', 'a.txt', 'a', '.csv.bak', 'a\nb.csv', 'a\u0000.csv', 'a.csv\u0007']) {
    assert.equal(revisionTableExportCommand(bad), null, JSON.stringify(bad));
    assert.equal(revisionTableExportPathValid(bad), false, JSON.stringify(bad));
  }
  assert.equal(revisionTableExportPathValid('b.csv'), true);
});

test('the selector is an admitted argument command with the .csv path grammar', () => {
  assert.equal(Object.keys(ARGUMENT_COMMANDS).length, 428);
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-1), 'ASSEMBLYVIEW');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-2), 'CURTAINGRID');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-5), 'ASSEMBLYRENAME');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-4), 'MULLION');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-3), 'MULLIONH');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-9), 'PROJECTINFO');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-8), 'ASSEMBLY');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-11), 'LEGENDREFRESH');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-10), 'FAMILYTYPE');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-12), 'SCHEDULEREFRESH');
  assert.ok(ID in ARGUMENT_COMMANDS, ID);
  assert.equal(ARGUMENT_COMMANDS[ID].parse('out.csv'), true);
  assert.equal(ARGUMENT_COMMANDS[ID].parse('C:\\Work\\Plan.CSV'), true);
  assert.equal(ARGUMENT_COMMANDS[ID].parse('out.txt'), false);
  assert.equal(ARGUMENT_COMMANDS[ID].parse(''), false);
  assert.equal(ARGUMENT_COMMANDS[ID].parse('a\u0000.csv'), false);
  const typed = `${ID} /tmp/Cut List.csv`;
  const admission = admitCommandText(typed, { status: loaded, domain: 'mechanical' });
  assert.equal(admission.kind, 'admitted');
  assert.equal(admission.reasonKey, null);
  assert.equal(admission.command, typed);
  assert.equal(
    commandTextForHost(splitCommandText(typed), typed),
    typed,
    'the path tail keeps its typed case and spaces',
  );
  assert.equal(ARGUMENT_COMMANDS[ID].requiresArgument, undefined);
  const bare = admitCommandText(ID, { status: loaded, domain: 'mechanical' });
  assert.equal(bare.kind, 'admitted');
  assert.equal(bare.command, ID);
});

test('the selector is mechanical-only and admits only from the mechanical domain', () => {
  assert.deepEqual(commandOwnerDomains(ID), ['mechanical']);
  assert.deepEqual(commandOwnerDomains(`${ID} out.csv`), ['mechanical'], 'selector form');
  assert.equal(commandAllowedInDomain(ID, 'mechanical'), true);
  assert.equal(commandAllowedInDomain(ID.toLowerCase(), 'mechanical'), true, 'case-insensitive');
  assert.equal(commandAllowedInDomain(ID, null), true, 'without a domain');
  const admitted = admitCommandText(`${ID.toLowerCase()} out.csv`, { status: loaded, domain: 'mechanical' });
  assert.equal(admitted.kind, 'admitted');
  assert.equal(admitted.reasonKey, null);
  for (const domain of ['concept', 'bim', 'cad2d']) {
    assert.equal(commandAllowedInDomain(ID, domain), false, domain);
    assert.equal(commandAllowedInDomain(ID.toLowerCase(), domain), false, domain);
    const refusal = admitCommandText(`${ID.toLowerCase()} out.csv`, { status: loaded, domain });
    assert.equal(refusal.kind, 'unsupported', domain);
    assert.equal(refusal.reasonKey, 'command.domain', domain);
  }
});

test('the catalog advertises the revision-table export with bilingual labels', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const entry = COMMAND_CATALOG.find(command => command.id === ID);
  assert.deepEqual(
    { ...entry },
    { id: ID, labelKey: LABEL_KEY, icon: 'table', group: 'annotate' },
  );
  assert.equal(zh[LABEL_KEY], '导出修订表');
  assert.equal(en[LABEL_KEY], 'Export Revision Table');
  assert.equal(Object.keys(zh).length, 11526);
  assert.equal(Object.keys(en).length, 11526);
});

test('the Drawing Tables panel wires the revision-table export to the one command funnel', async () => {
  const source = await readModule('domains/drawing/DrawingTablesPanel.tsx');
  assert.ok(source.includes('revisionTableExportCommand(exportPath)'));
  assert.ok(source.includes("t('draw.kind.revisiontableexport')"));
  assert.ok(source.includes("invoke('cad_command', { command })"));
  assert.ok(source.includes('role="alert"'));
  assert.equal(
    (source.match(/invoke\(/g) ?? []).length,
    1,
    'the panel keeps the one cad_command call',
  );
  assert.equal(source.includes('fetch('), false, 'no second command channel');
  assert.equal(source.includes('localStorage'), false, 'no new storage');
  assert.equal(/[\u4e00-\u9fff]/.test(source), false, 'no hard-coded CJK in the panel');

  const model = await readModule('domains/drawing/tables.ts');
  assert.equal(model.includes('invoke('), false, 'the path builders stay pure');
  assert.equal(/[\u4e00-\u9fff]/.test(model), false, 'no hard-coded CJK in the tables model');
});
