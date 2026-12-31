// `MATLISTEXPORT <path.csv>` / `SHEETLISTEXPORT <path.csv>`: the Drawing Tables
// panel's material-list and sheet-list CSV exports.
//
// The typed lines mirror the host path grammar, are mechanical-only, keep the
// typed path tail and dispatch through the one `cad_command` funnel. The rows
// are the same derivations the paper `MATLIST` / `SHEETLIST` tables print and
// stay host-owned.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  matListExportCommand,
  matListExportPathValid,
  sheetListExportCommand,
  sheetListExportPathValid,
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

const COMMANDS = [
  {
    id: 'MATLISTEXPORT',
    builder: matListExportCommand,
    valid: matListExportPathValid,
    labelKey: 'draw.kind.matlistexport',
    zh: '导出材料清单',
    en: 'Export Material List',
  },
  {
    id: 'SHEETLISTEXPORT',
    builder: sheetListExportCommand,
    valid: sheetListExportPathValid,
    labelKey: 'draw.kind.sheetlistexport',
    zh: '导出图纸清单',
    en: 'Export Sheet List',
  },
] as const;

test('the list-export builders keep the typed path and mirror the host .csv grammar', () => {
  for (const { id, builder, valid } of COMMANDS) {
    assert.equal(builder('/tmp/Cut List.csv'), `${id} /tmp/Cut List.csv`, id);
    assert.equal(builder('  C:\\Work\\Plan.CSV  '), `${id} C:\\Work\\Plan.CSV`, id);
    assert.equal(builder('a.csv'), `${id} a.csv`, id);
    for (const bad of ['', '   ', 'a.txt', 'a', '.csv.bak', 'a\nb.csv', 'a\u0000.csv', 'a.csv\u0007']) {
      assert.equal(builder(bad), null, `${id} ${JSON.stringify(bad)}`);
      assert.equal(valid(bad), false, `${id} ${JSON.stringify(bad)}`);
    }
    assert.equal(valid('b.csv'), true, id);
  }
});

test('both selectors are admitted argument commands with the .csv path grammar', () => {
  assert.equal(Object.keys(ARGUMENT_COMMANDS).length, 436);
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
  for (const { id } of COMMANDS) {
    assert.ok(id in ARGUMENT_COMMANDS, id);
    assert.equal(ARGUMENT_COMMANDS[id].parse('out.csv'), true, id);
    assert.equal(ARGUMENT_COMMANDS[id].parse('C:\\Work\\Plan.CSV'), true, id);
    assert.equal(ARGUMENT_COMMANDS[id].parse('out.txt'), false, id);
    assert.equal(ARGUMENT_COMMANDS[id].parse(''), false, id);
    assert.equal(ARGUMENT_COMMANDS[id].parse('a\u0000.csv'), false, id);
    const typed = `${id} /tmp/Cut List.csv`;
    const admission = admitCommandText(typed, { status: loaded, domain: 'mechanical' });
    assert.equal(admission.kind, 'admitted', id);
    assert.equal(admission.reasonKey, null, id);
    assert.equal(admission.command, typed, id);
    assert.equal(
      commandTextForHost(splitCommandText(typed), typed),
      typed,
      `${id}: the path tail keeps its typed case and spaces`,
    );
    assert.equal(ARGUMENT_COMMANDS[id].requiresArgument, undefined, id);
    const bare = admitCommandText(id, { status: loaded, domain: 'mechanical' });
    assert.equal(bare.kind, 'admitted', id);
    assert.equal(bare.command, id, id);
  }
});

test('both selectors are mechanical-only and admit only from the mechanical domain', () => {
  for (const id of ['MATLISTEXPORT', 'SHEETLISTEXPORT']) {
    assert.deepEqual(commandOwnerDomains(id), ['mechanical'], id);
    assert.deepEqual(commandOwnerDomains(`${id} out.csv`), ['mechanical'], `${id} selector`);
    assert.equal(commandAllowedInDomain(id, 'mechanical'), true, `${id} in mechanical`);
    assert.equal(commandAllowedInDomain(id.toLowerCase(), 'mechanical'), true, `${id.toLowerCase()} in mechanical`);
    assert.equal(commandAllowedInDomain(id, null), true, `${id} without a domain`);
    const admitted = admitCommandText(`${id.toLowerCase()} out.csv`, { status: loaded, domain: 'mechanical' });
    assert.equal(admitted.kind, 'admitted', `${id} in mechanical`);
    assert.equal(admitted.reasonKey, null, `${id} in mechanical`);
    for (const domain of ['concept', 'bim', 'cad2d']) {
      assert.equal(commandAllowedInDomain(id, domain), false, `${id} in ${domain}`);
      assert.equal(commandAllowedInDomain(id.toLowerCase(), domain), false, `${id.toLowerCase()} in ${domain}`);
      const refusal = admitCommandText(`${id.toLowerCase()} out.csv`, { status: loaded, domain });
      assert.equal(refusal.kind, 'unsupported', `${id} in ${domain}`);
      assert.equal(refusal.reasonKey, 'command.domain', `${id} in ${domain}`);
    }
  }
});

test('the catalog advertises both list exports with bilingual labels', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const { id, labelKey, zh: zhCopy, en: enCopy } of COMMANDS) {
    const entry = COMMAND_CATALOG.find(command => command.id === id);
    assert.deepEqual(
      { ...entry },
      { id, labelKey, icon: 'table', group: 'annotate' },
      id,
    );
    assert.equal(zh[labelKey], zhCopy, `zh ${labelKey}`);
    assert.equal(en[labelKey], enCopy, `en ${labelKey}`);
  assert.equal(Object.keys(zh).length, 11545);
  assert.equal(Object.keys(en).length, 11545);
  }
});

test('the Drawing Tables panel wires both list exports to the one command funnel', async () => {
  const source = await readModule('domains/drawing/DrawingTablesPanel.tsx');
  assert.ok(source.includes('matListExportCommand(exportPath)'));
  assert.ok(source.includes('sheetListExportCommand(exportPath)'));
  assert.ok(source.includes("t('draw.kind.matlistexport')"));
  assert.ok(source.includes("t('draw.kind.sheetlistexport')"));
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
