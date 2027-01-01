// Round-22 BIM registry contracts: `LEGENDREFRESH` is host-admitted,
// catalogued, BIM-owned, covered by the local argument grammar and preserves
// the typed case/spaces of the legend name. No new i18n key is added: the
// catalog label reuses the existing `bim.dock.tabs.legends` copy and the
// icon reuses the existing `bimColorFillLegend` glyph.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog } from './helpers.ts';
import { admitCommandText, filterCommandSuggestions, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { ARCHITECTURE_ARGUMENT_COMMANDS } from '../src/commands/argument-architecture-grammar.ts';
import { isSupportedCommand } from '../src/commands/command-support.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { AGENT_DOMAIN_COMMANDS } from '../../../plugins/ai-agent/src/domains/command-ownership.ts';

setCommandCatalog(HOST_NAMES);

const loaded = {
  documentLabel: 'fixture.ymodel',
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

const ROW = {
  command: 'LEGENDREFRESH',
  labelKey: 'bim.dock.tabs.legends',
  icon: 'bimColorFillLegend',
} as const;

const ACCEPTED = [
  'Legend 1',
  '  Legend 1  ',
  'Room Types',
  'Wall   Legend',
  'myLegend',
  'Room Summary & Counts',
  'N'.repeat(64),
  '图例 1',
] as const;

const REFUSED = [
  '',
  '   ',
  'A\u0007B',
  'A\u007fB',
  'N'.repeat(65),
] as const;

function parse(argument: string): boolean {
  const spec = ARCHITECTURE_ARGUMENT_COMMANDS.LEGENDREFRESH;
  assert.ok(spec, 'LEGENDREFRESH is registered in the architecture grammar');
  return spec.parse(argument);
}

test('the round-22 command is host-admitted, catalogued, BIM-owned and in the argument tables', () => {
  assert.ok(HOST_NAMES.includes(ROW.command), `${ROW.command} in the host mirror`);
  assert.equal(isSupportedCommand(ROW.command), true, `${ROW.command} admitted`);
  assert.equal(
    COMMAND_CATALOG.filter(entry => entry.id === ROW.command).length,
    1,
    `${ROW.command} appears exactly once`,
  );
  assert.deepEqual(
    { ...COMMAND_CATALOG.find(entry => entry.id === ROW.command) },
    { id: ROW.command, labelKey: ROW.labelKey, icon: ROW.icon, group: 'draw' },
    `${ROW.command} catalog row`,
  );
  assert.deepEqual(commandOwnerDomains(ROW.command), ['bim'], `${ROW.command} BIM-owned`);
  assert.equal(commandAllowedInDomain(ROW.command, 'bim'), true, `${ROW.command} allowed in bim`);
  for (const other of ['cad2d', 'concept', 'mechanical']) {
    assert.equal(commandAllowedInDomain(ROW.command, other), false, `${ROW.command} not ${other}`);
  }
  assert.ok(AGENT_DOMAIN_COMMANDS.bim.has(ROW.command), `${ROW.command} plugin mirror`);
  assert.ok(ARGUMENT_COMMANDS[ROW.command], `${ROW.command} in ARGUMENT_COMMANDS`);
  assert.equal(ARGUMENT_COMMANDS[ROW.command].requiresArgument, true, `${ROW.command} requires an argument`);
  assert.ok(ARCHITECTURE_ARGUMENT_COMMANDS[ROW.command], `${ROW.command} architecture grammar`);
  assert.equal(Object.keys(ARGUMENT_COMMANDS).length, 438, 'the argument table now has 433 entries');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-9), 'PROJECTINFO');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-8), 'ASSEMBLY');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-11), 'LEGENDREFRESH');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-10), 'FAMILYTYPE');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-12), 'SCHEDULEREFRESH');
});

test('round-22 typed lines are admitted in the BIM domain only', () => {
  for (const typed of [
    'LEGENDREFRESH Legend 1',
    'legendrefresh Room Types',
    'LEGENDREFRESH Wall   Legend',
    `LEGENDREFRESH ${'N'.repeat(64)}`,
  ]) {
    const admission = admitCommandText(typed, { status: loaded, domain: 'bim' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.reasonKey, null, typed);
    for (const other of ['cad2d', 'concept', 'mechanical']) {
      const refusal = admitCommandText(typed, { status: loaded, domain: other });
      assert.equal(refusal.kind, 'unsupported', `${typed} ${other}`);
      assert.equal(refusal.reasonKey, 'command.domain', `${typed} ${other}`);
    }
  }
  for (const bad of [
    'LEGENDREFRESH',
    'LEGENDREFRESH   ',
    'LEGENDREFRESH A\u0007B',
    'LEGENDREFRESH A\u007fB',
    `LEGENDREFRESH ${'N'.repeat(65)}`,
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
});

test('the round-22 grammar matches the host name shape', () => {
  for (const argument of ACCEPTED) {
    assert.equal(parse(argument), true, JSON.stringify(argument));
  }
  for (const argument of REFUSED) {
    assert.equal(parse(argument), false, JSON.stringify(argument));
  }
});

test('LEGENDREFRESH keeps the typed case and spaces of the legend name', () => {
  for (const [typed, expected] of [
    ['legendrefresh Legend 1', 'LEGENDREFRESH Legend 1'],
    ['LEGENDREFRESH Room Types', 'LEGENDREFRESH Room Types'],
    ['legendrefresh myLegend', 'LEGENDREFRESH myLegend'],
    ['LEGENDREFRESH Wall   Legend', 'LEGENDREFRESH Wall   Legend'],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
  }
});

test('LEGENDREFRESH is suggested by prefix and marked supported', () => {
  for (const query of ['LEGENDREFRESH', 'LEGENDR', 'LEG']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'LEGENDREFRESH');
    assert.ok(row, `LEGENDREFRESH is suggested for ${query}`);
    assert.equal(row.supported, true, `LEGENDREFRESH is supported for ${query}`);
  }
});

test('the round-22 label reuses an existing key and adds no catalog entries', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, 11545, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11545, 'en key count');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'catalogs stay in step');
  assert.equal(zh[ROW.labelKey], '图例', 'the reused zh-CN legend label');
  assert.equal(en[ROW.labelKey], 'Legends', 'the reused en legend label');
});
