// `LOADFAMILYGEOM <path.rfa|.rvt>`: the BIM family real-geometry loader's
// command-line admission, domain ownership and catalog copy.
//
// The host owns the file read, the RVT decode, every document-semantic refusal
// (including a metadata-only family with no drawable geometry) and the one-
// revision local-block write. This suite pins only the shared frontend
// contract: the local path grammar, BIM-only admission, the case-preserving
// path tail and the reused bilingual catalog copy.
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

test('LOADFAMILYGEOM is an admitted BIM argument command with the .rfa/.rvt path grammar', () => {
  assert.ok(HOST_NAMES.includes('LOADFAMILYGEOM'), 'host vocabulary mirror');
  assert.ok('LOADFAMILYGEOM' in ARGUMENT_COMMANDS);
  assert.ok(ARGUMENT_COMMANDS.LOADFAMILYGEOM);
  const parse = ARGUMENT_COMMANDS.LOADFAMILYGEOM.parse;
  for (const ok of ['family.rfa', '/tmp/My Family.rvt', 'C:\\Work\\Door.RFA', 'a b/c.RVT']) {
    assert.equal(parse(ok), true, ok);
  }
  for (const bad of [
    '',
    '   ',
    'family.rft',
    'family.ifc',
    'family',
    'family.rfa.bak',
    'a\nb.rfa',
    'a\u0000.rvt',
  ]) {
    assert.equal(parse(bad), false, JSON.stringify(bad));
  }
  const typed = 'LOADFAMILYGEOM /tmp/My Family.RFA';
  const admission = admitCommandText(typed, { status: loaded, domain: 'bim' });
  assert.equal(admission.kind, 'admitted');
  assert.equal(admission.reasonKey, null);
  assert.equal(admission.command, typed);
  assert.equal(
    commandTextForHost(splitCommandText(typed), typed),
    typed,
    'the path tail keeps its typed case and spaces',
  );
  assert.equal(ARGUMENT_COMMANDS.LOADFAMILYGEOM.requiresArgument, undefined);
  const bare = admitCommandText('LOADFAMILYGEOM', { status: loaded, domain: 'bim' });
  assert.equal(bare.kind, 'admitted');
  assert.equal(bare.command, 'LOADFAMILYGEOM');
});

test('LOADFAMILYGEOM belongs to the BIM domain only', () => {
  assert.deepEqual(commandOwnerDomains('LOADFAMILYGEOM'), ['bim']);
  assert.deepEqual(commandOwnerDomains('LOADFAMILYGEOM /tmp/Family.rvt'), ['bim']);
  assert.equal(commandAllowedInDomain('LOADFAMILYGEOM', 'bim'), true);
  assert.equal(commandAllowedInDomain('loadfamilygeom', 'bim'), true, 'case-insensitive');
  assert.equal(commandAllowedInDomain('LOADFAMILYGEOM', null), true);
  for (const other of ['cad2d', 'concept', 'mechanical']) {
    assert.equal(commandAllowedInDomain('LOADFAMILYGEOM', other), false, other);
    const refusal = admitCommandText('LOADFAMILYGEOM family.rvt', { status: loaded, domain: other });
    assert.equal(refusal.kind, 'unsupported', other);
    assert.equal(refusal.reasonKey, 'command.domain', other);
  }
});

test('the catalog advertises LOADFAMILYGEOM with the existing family copy and icon', async () => {
  const entry = COMMAND_CATALOG.find(command => command.id === 'LOADFAMILYGEOM');
  assert.deepEqual(
    { ...entry },
    { id: 'LOADFAMILYGEOM', labelKey: 'bim.item.load_family', icon: 'bimLoadFamily', group: 'draw' },
  );
  assert.equal(
    COMMAND_CATALOG.filter(command => command.id === 'LOADFAMILYGEOM').length,
    1,
    'one catalog row',
  );
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['bim.item.load_family'], '载入族');
  assert.equal(en['bim.item.load_family'], 'Load Family');
});
