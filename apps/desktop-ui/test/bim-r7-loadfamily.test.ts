// `LOADFAMILY <path.rfa>` / `LOADFAMILYTYPE <path.rfa> <type-name>`: BIM
// family metadata import command-line admission, domain ownership and catalog
// copy. The host owns the file read, the PartAtom parse, every document
// semantic refusal and the one-revision definition-table write.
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
  documentLabel: 'fixture.rvt',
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

test('LOADFAMILY is an admitted BIM argument command with the .rfa/.rft path grammar', () => {
  assert.ok('LOADFAMILY' in ARGUMENT_COMMANDS);
  assert.ok(ARGUMENT_COMMANDS.LOADFAMILY);
  const parse = ARGUMENT_COMMANDS.LOADFAMILY.parse;
  for (const ok of ['family.rfa', '/tmp/My Family.rft', 'C:\\Work\\Door.RFA', 'a b/c.rft']) {
    assert.equal(parse(ok), true, ok);
  }
  for (const bad of ['', '   ', 'family.rvt', 'family', 'family.rfa.bak', 'a\nb.rfa', 'a\u0000.rfa']) {
    assert.equal(parse(bad), false, JSON.stringify(bad));
  }
  const typed = 'LOADFAMILY /tmp/My Family.RFA';
  const admission = admitCommandText(typed, { status: loaded, domain: 'bim' });
  assert.equal(admission.kind, 'admitted');
  assert.equal(admission.reasonKey, null);
  assert.equal(admission.command, typed);
  assert.equal(
    commandTextForHost(splitCommandText(typed), typed),
    typed,
    'the path tail keeps its typed case',
  );
});

test('LOADFAMILYTYPE splits a path that may contain spaces from the exact type name', () => {
  assert.ok('LOADFAMILYTYPE' in ARGUMENT_COMMANDS);
  assert.ok(ARGUMENT_COMMANDS.LOADFAMILYTYPE);
  const parse = ARGUMENT_COMMANDS.LOADFAMILYTYPE.parse;
  for (const ok of [
    'family.rfa Type One',
    '/tmp/My Family.rfa 600 x 2100mm',
    'C:\\Work\\Door.RFT Type A',
  ]) {
    assert.equal(parse(ok), true, ok);
  }
  for (const bad of [
    '',
    'family.rfa',
    'family.rfa ',
    'family.txt Type',
    'Type family.rfa',
    'family.rfa Type\u0000',
    'family.rfa Type\nOne',
  ]) {
    assert.equal(parse(bad), false, JSON.stringify(bad));
  }
  const typed = 'LOADFAMILYTYPE /tmp/My Family.RFA 600 x 2100mm';
  const admission = admitCommandText(typed, { status: loaded, domain: 'bim' });
  assert.equal(admission.kind, 'admitted');
  assert.equal(admission.command, typed);
  assert.equal(commandTextForHost(splitCommandText(typed), typed), typed);
});

test('LOADFAMILY and LOADFAMILYTYPE belong to the BIM domain only', () => {
  for (const command of ['LOADFAMILY', 'LOADFAMILYTYPE']) {
    assert.deepEqual(commandOwnerDomains(command), ['bim'], command);
    assert.equal(commandAllowedInDomain(command, 'bim'), true, command);
    for (const other of ['cad2d', 'concept', 'mechanical']) {
      assert.equal(commandAllowedInDomain(command, other), false, `${command} ${other}`);
      const text = command === 'LOADFAMILY' ? 'LOADFAMILY a.rfa' : 'LOADFAMILYTYPE a.rfa Type';
      const refusal = admitCommandText(text, { status: loaded, domain: other });
      assert.equal(refusal.kind, 'unsupported', `${command} ${other}`);
      assert.equal(refusal.reasonKey, 'command.domain', `${command} ${other}`);
    }
  }
});

test('the catalog advertises both family commands with the existing bilingual copy', async () => {
  assert.deepEqual(
    { ...COMMAND_CATALOG.find(command => command.id === 'LOADFAMILY') },
    { id: 'LOADFAMILY', labelKey: 'bim.item.load_family', icon: 'open', group: 'draw' },
  );
  assert.deepEqual(
    { ...COMMAND_CATALOG.find(command => command.id === 'LOADFAMILYTYPE') },
    { id: 'LOADFAMILYTYPE', labelKey: 'bim.item.load_family_type', icon: 'copy', group: 'draw' },
  );
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['bim.item.load_family'], '载入族');
  assert.equal(en['bim.item.load_family'], 'Load Family');
  assert.equal(zh['bim.item.load_family_type'], '载入族类型');
  assert.equal(en['bim.item.load_family_type'], 'Load Family Types');
});
