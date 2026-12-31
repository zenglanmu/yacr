// Round-10 BIM registry contracts: the three new commands (`OPENINGPROFILE`,
// `OPENINGFREE`, `FAMILYTYPEEDIT`) are host-admitted, catalogued, BIM-owned,
// translated through existing label keys, covered by the local argument
// grammar, and mirrored by the AI-agent plugin ownership table. The fixture
// still has no pending BIM tool left.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { HOST_NAMES, readCatalog } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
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

const ROWS = [
  { command: 'OPENINGPROFILE', labelKey: 'bim.item.opening', icon: 'bimOpening' },
  { command: 'OPENINGFREE', labelKey: 'bim.item.opening', icon: 'bimOpening' },
  { command: 'FAMILYTYPEEDIT', labelKey: 'bim.item.load_family_type', icon: 'bimLoadFamilyType' },
] as const;

function parse(selector: string, argument: string): boolean {
  const spec = ARCHITECTURE_ARGUMENT_COMMANDS[selector];
  assert.ok(spec, `${selector} is registered`);
  return spec.parse(argument);
}

test('round-10 commands are host-admitted, catalogued, BIM-owned and in the argument tables', () => {
  for (const row of ROWS) {
    assert.ok(HOST_NAMES.includes(row.command), `${row.command} in the host mirror`);
    assert.equal(isSupportedCommand(row.command), true, `${row.command} admitted`);
    assert.deepEqual(
      { ...COMMAND_CATALOG.find(entry => entry.id === row.command) },
      { id: row.command, labelKey: row.labelKey, icon: row.icon, group: 'draw' },
      `${row.command} catalog row`,
    );
    assert.equal(
      COMMAND_CATALOG.filter(entry => entry.id === row.command).length,
      1,
      `${row.command} appears exactly once`,
    );
    assert.deepEqual(commandOwnerDomains(row.command), ['bim'], `${row.command} BIM-owned`);
    assert.equal(commandAllowedInDomain(row.command, 'bim'), true, `${row.command} allowed in bim`);
    for (const other of ['cad2d', 'concept', 'mechanical']) {
      assert.equal(commandAllowedInDomain(row.command, other), false, `${row.command} not ${other}`);
    }
    assert.ok(AGENT_DOMAIN_COMMANDS.bim.has(row.command), `${row.command} plugin mirror`);
    assert.ok(ARGUMENT_COMMANDS[row.command], `${row.command} in ARGUMENT_COMMANDS`);
    assert.ok(ARCHITECTURE_ARGUMENT_COMMANDS[row.command], `${row.command} architecture grammar`);
  }
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-9), 'PROJECTINFO');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-8), 'ASSEMBLY');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-11), 'LEGENDREFRESH');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-10), 'FAMILYTYPE');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-12), 'SCHEDULEREFRESH');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-13), 'SPACETAG');
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-42, -38),
    ['RELOADLATEST', 'OPENINGPROFILE', 'OPENINGFREE', 'FAMILYTYPEEDIT'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-38, -35),
    ['OPENINGPROFILESLAB', 'SCHEDULE', 'LEGEND'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-33, -24),
    [
      'DESIGNOPTIONS', 'PROJECTBASEPOINT', 'SURVEYPOINT', 'SCOPEBOX',
      'VIEWFILTER', 'ROOMSEPARATOR', 'AREABOUNDARY', 'PROPERTYLINE', 'KEYNOTE',
    ],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-24, -20),
    ['GLOBALPARAM', 'SECTIONBOX', 'SCOPECROP', 'ROOMTAG'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-20, -18),
    ['KEYNOTELEADER', 'SPOTELEVATION'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-18, -15),
    ['KEYNOTEKEY', 'SETTYPE', 'SPOTCOORDINATE'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-15, -14),
    ['DETAIL'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-14, -12),
    ['AREATAG', 'SPACETAG'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-12, -11),
    ['SCHEDULEREFRESH'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-11, -10),
    ['LEGENDREFRESH'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-10, -9),
    ['FAMILYTYPE'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-9, -8),
    ['PROJECTINFO'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-8, -7),
    ['ASSEMBLY'],
  );
});

test('the reused labels exist in both catalogs and the fixture has no pending BIM tool', async () => {
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of ['bim.item.opening', 'bim.item.load_family_type']) {
      assert.equal(typeof catalog[key], 'string', `${locale} ${key}`);
      assert.ok(catalog[key].length > 0, `${locale} ${key}`);
    }
  }
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  ) as { pendingTools: string[] };
  assert.deepEqual(fixture.pendingTools, []);
});

test('OPENINGPROFILE takes four signed decimals and a case-insensitive shape', () => {
  for (const ok of [
    '1 2 3 4 CIRCLE',
    '-1.5 +2 3.25 0.5 ellipse',
    '0 0 1 0 arch',
    '1 1 1 1 Circle',
    '  -2   +0.5  3  0   ARCH  ',
  ]) {
    assert.equal(parse('OPENINGPROFILE', ok), true, JSON.stringify(ok));
  }
  for (const bad of [
    '',
    '1 2 3 4',
    '1 2 3 4 CIRCLE extra',
    '1 2 3 4 RECT',
    '1 2 3 4 PROFILE',
    '1 2 3 nope CIRCLE',
    '1 2 3 4 CIRCLE,',
    '1 2 3 4 5 CIRCLE',
  ]) {
    assert.equal(parse('OPENINGPROFILE', bad), false, JSON.stringify(bad));
  }
});

test('OPENINGFREE takes six signed decimals', () => {
  for (const ok of [
    '0 0 0 1 2 3',
    '-1 +2 3.5 4 5 -6',
    '  1.5  -2.5  0  10  20  30  ',
  ]) {
    assert.equal(parse('OPENINGFREE', ok), true, JSON.stringify(ok));
  }
  for (const bad of [
    '',
    '1 2 3 4 5',
    '1 2 3 4 5 6 7',
    '1 2 3 4 5 nope',
    '1 2 3 4 5 1e3',
    '1 2 3 4 5 .5',
  ]) {
    assert.equal(parse('OPENINGFREE', bad), false, JSON.stringify(bad));
  }
});

test('FAMILYTYPEEDIT accepts quoted/unquoted four-field arguments and refuses bad shapes', () => {
  for (const ok of [
    'FamilyA TypeA Width 12.5',
    '"Family A" "Type A" "Nominal Width" "12.5 mm"',
    '  "Family A"   "Type A"    Width    "12.5 mm"  ',
    '"Family A" "Type A" "Width" ""',
    '"" "" "Width" "1"',
    '"Fam\\"ily\\\\" "Type A" "Width" "1\\"2"',
    '"A\\nB" TypeA Width 1',
    'Fam"ily TypeA Width 1',
  ]) {
    assert.equal(parse('FAMILYTYPEEDIT', ok), true, JSON.stringify(ok));
  }
  for (const bad of [
    '',
    '   ',
    'FamilyA TypeA Width',
    'FamilyA TypeA',
    'FamilyA',
    'FamilyA TypeA Width 1 extra',
    'Family A TypeA Width 1',
    '"Family A" "Type A" "Width" "12.5',
    '"Family A"x "Type A" "Width" "12.5"',
    'FamilyA TypeA Width 1\u0000',
    'FamilyA TypeA Width "1\n2"',
    'FamilyA\tTypeA Width 1',
  ]) {
    assert.equal(parse('FAMILYTYPEEDIT', bad), false, JSON.stringify(bad));
  }
});

test('round-10 typed lines are admitted in the BIM domain only', () => {
  const lines = [
    'OPENINGPROFILE 1 2 0.5 0.5 CIRCLE',
    'OPENINGFREE 0 0 0 1 1 1',
    'FAMILYTYPEEDIT "Family A" "Type A" Width "12.5 mm"',
  ];
  for (const typed of lines) {
    const admission = admitCommandText(typed, { status: loaded, domain: 'bim' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.reasonKey, null, typed);
    for (const other of ['cad2d', 'concept', 'mechanical']) {
      const refusal = admitCommandText(typed, { status: loaded, domain: other });
      assert.equal(refusal.kind, 'unsupported', `${typed} ${other}`);
      assert.equal(refusal.reasonKey, 'command.domain', `${typed} ${other}`);
    }
  }
});

test('FAMILYTYPEEDIT keeps its typed field case and quotes for the host', () => {
  const typed = 'familytypeedit "Family A" "Type A" Width "12.5 mm"';
  assert.equal(
    commandTextForHost(splitCommandText(typed), typed),
    'FAMILYTYPEEDIT "Family A" "Type A" Width "12.5 mm"',
  );
  const admission = admitCommandText(typed, { status: loaded, domain: 'bim' });
  assert.equal(admission.kind, 'admitted');
  assert.equal(admission.command, 'FAMILYTYPEEDIT "Family A" "Type A" Width "12.5 mm"');
});
