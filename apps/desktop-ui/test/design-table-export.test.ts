// `DESIGNTABLEEXPORT <path.csv>`: the mechanical design table's parameter ×
// configuration CSV export.
//
// The typed line is the only new surface: the host derives the columns from the
// parameter list it already serves, quotes the fields as RFC 4180 CSV and
// writes the file through its one file channel. These contracts pin the local
// path grammar, the mechanical-only admission, the case-preserving path tail
// and the bilingual catalog copy. The host owns every semantic refusal.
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

test('DESIGNTABLEEXPORT is an admitted argument command with the .csv path grammar', () => {
  assert.ok('DESIGNTABLEEXPORT' in ARGUMENT_COMMANDS);
  const parse = ARGUMENT_COMMANDS.DESIGNTABLEEXPORT.parse;
  for (const ok of ['out.csv', '/tmp/Design Table.csv', 'C:\\Work\\Plan.CSV', 'a b/c.csv']) {
    assert.equal(parse(ok), true, ok);
  }
  for (const bad of ['', '   ', 'out.txt', 'out', '.csv.bak', 'a\nb.csv', 'a\u0000.csv', 'a.csv\u0007']) {
    assert.equal(parse(bad), false, JSON.stringify(bad));
  }
  const typed = 'DESIGNTABLEEXPORT /tmp/Design Table.csv';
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
  // text-less IPC form by name instead of fabricating a destination path.
  assert.equal(ARGUMENT_COMMANDS.DESIGNTABLEEXPORT.requiresArgument, undefined);
  const bare = admitCommandText('DESIGNTABLEEXPORT', { status: loaded, domain: 'mechanical' });
  assert.equal(bare.kind, 'admitted');
  assert.equal(bare.command, 'DESIGNTABLEEXPORT');
});

test('DESIGNTABLEEXPORT belongs to the mechanical domain only', () => {
  assert.deepEqual(commandOwnerDomains('DESIGNTABLEEXPORT'), ['mechanical']);
  assert.equal(commandAllowedInDomain('DESIGNTABLEEXPORT', 'mechanical'), true);
  assert.equal(commandAllowedInDomain('designtableexport', 'mechanical'), true, 'case-insensitive');
  for (const other of ['cad2d', 'bim', 'concept']) {
    assert.equal(commandAllowedInDomain('DESIGNTABLEEXPORT', other), false, other);
    const refusal = admitCommandText('DESIGNTABLEEXPORT out.csv', { status: loaded, domain: other });
    assert.equal(refusal.kind, 'unsupported', other);
    assert.equal(refusal.reasonKey, 'command.domain', other);
  }
});

test('the catalog advertises DESIGNTABLEEXPORT with bilingual copy', async () => {
  const entry = COMMAND_CATALOG.find(command => command.id === 'DESIGNTABLEEXPORT');
  assert.deepEqual(
    { ...entry },
    {
      id: 'DESIGNTABLEEXPORT',
      labelKey: 'draw.kind.designtableexport',
      icon: 'table',
      group: 'annotate',
    },
  );
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of ['draw.kind.designtableexport']) {
    assert.equal(typeof zh[key], 'string', `zh ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim() !== '', `zh ${key}`);
    assert.ok(en[key].trim() !== '', `en ${key}`);
    assert.equal(/autocad/i.test(zh[key]), false, `zh ${key} names the reference product`);
    assert.equal(/autocad/i.test(en[key]), false, `en ${key} names the reference product`);
    assert.notEqual(zh[key], en[key], `the copy is translated (${key})`);
  }
});
