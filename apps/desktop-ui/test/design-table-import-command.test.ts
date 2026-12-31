// `DESIGNTABLEIMPORT <path.csv>`: the mechanical design table's parameter ×
// configuration CSV import grammar and catalog copy.
//
// The host owns the file read, the RFC 4180 parse, every document-semantic
// refusal and the atomic configuration/override write. These contracts pin the
// local path grammar (shared with `DESIGNTABLEEXPORT`), mechanical-only
// admission, the case-preserving path tail and the bilingual catalog copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';

setCommandCatalog(HOST_NAMES);

const loaded = {
  documentLabel: 'fixture.sldprt',
  entityCount: 3,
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

test('DESIGNTABLEIMPORT is an admitted argument command with the .csv path grammar', () => {
  assert.ok('DESIGNTABLEIMPORT' in ARGUMENT_COMMANDS);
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
  const parse = ARGUMENT_COMMANDS.DESIGNTABLEIMPORT.parse;
  for (const ok of ['in.csv', '/tmp/Design Table.csv', 'C:\\Work\\Plan.CSV', 'a b/c.csv']) {
    assert.equal(parse(ok), true, ok);
  }
  for (const bad of ['', '   ', 'in.txt', 'in', '.csv.bak', 'a\nb.csv', 'a\u0000.csv', 'a.csv\u0007']) {
    assert.equal(parse(bad), false, JSON.stringify(bad));
  }
  const typed = 'DESIGNTABLEIMPORT /tmp/Design Table.csv';
  const admission = admitCommandText(typed, { status: loaded, domain: 'mechanical' });
  assert.equal(admission.kind, 'admitted');
  assert.equal(admission.reasonKey, null);
  assert.equal(admission.command, typed);
  assert.equal(
    commandTextForHost(splitCommandText(typed), typed),
    typed,
    'the path tail keeps its typed case and spaces',
  );
  assert.equal(ARGUMENT_COMMANDS.DESIGNTABLEIMPORT.requiresArgument, undefined);
  const bare = admitCommandText('DESIGNTABLEIMPORT', { status: loaded, domain: 'mechanical' });
  assert.equal(bare.kind, 'admitted');
  assert.equal(bare.command, 'DESIGNTABLEIMPORT');
});

test('DESIGNTABLEIMPORT belongs to the mechanical domain only', () => {
  assert.deepEqual(commandOwnerDomains('DESIGNTABLEIMPORT'), ['mechanical']);
  assert.equal(commandAllowedInDomain('DESIGNTABLEIMPORT', 'mechanical'), true);
  assert.equal(commandAllowedInDomain('designtableimport', 'mechanical'), true, 'case-insensitive');
  for (const other of ['cad2d', 'bim', 'concept']) {
    assert.equal(commandAllowedInDomain('DESIGNTABLEIMPORT', other), false, other);
    const refusal = admitCommandText('DESIGNTABLEIMPORT in.csv', { status: loaded, domain: other });
    assert.equal(refusal.kind, 'unsupported', other);
    assert.equal(refusal.reasonKey, 'command.domain', other);
  }
});

test('the catalog advertises DESIGNTABLEIMPORT with bilingual copy', async () => {
  const entry = COMMAND_CATALOG.find(command => command.id === 'DESIGNTABLEIMPORT');
  assert.deepEqual(
    { ...entry },
    {
      id: 'DESIGNTABLEIMPORT',
      labelKey: 'draw.kind.designtableimport',
      icon: 'table',
      group: 'modify',
    },
  );
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['draw.kind.designtableimport'], '导入设计表（CSV）');
  assert.equal(en['draw.kind.designtableimport'], 'Import design table (CSV)');
  assert.equal(/autocad/i.test(zh['draw.kind.designtableimport']), false);
  assert.equal(/autocad/i.test(en['draw.kind.designtableimport']), false);
});
