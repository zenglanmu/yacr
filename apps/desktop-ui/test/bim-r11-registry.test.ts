// Round-11 BIM registry contracts: the three new commands
// (`OPENINGPROFILESLAB`, `SCHEDULE`, `LEGEND`) are host-admitted, catalogued,
// BIM-owned, translated through existing label keys, covered by the local
// argument grammar, and mirrored by the AI-agent plugin ownership table. The
// fixture still has no pending BIM tool left.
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
  { command: 'OPENINGPROFILESLAB', labelKey: 'bim.item.opening', icon: 'bimOpening' },
  { command: 'SCHEDULE', labelKey: 'bim.item.schedule', icon: 'bimSchedule' },
  { command: 'LEGEND', labelKey: 'bim.item.color_fill_legend', icon: 'bimColorFillLegend' },
] as const;

function parse(selector: string, argument: string): boolean {
  const spec = ARCHITECTURE_ARGUMENT_COMMANDS[selector];
  assert.ok(spec, `${selector} is registered`);
  return spec.parse(argument);
}

test('round-11 commands are host-admitted, catalogued, BIM-owned and in the argument tables', () => {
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
    for (const key of ['bim.item.opening', 'bim.item.schedule', 'bim.item.color_fill_legend']) {
      assert.equal(typeof catalog[key], 'string', `${locale} ${key}`);
      assert.ok(catalog[key].length > 0, `${locale} ${key}`);
    }
    assert.doesNotMatch(catalog['bim.pending.kernel'], /图例数据|独立明细表对象|legend data|independent schedule objects/i);
  }
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  ) as { pendingTools: string[] };
  assert.deepEqual(fixture.pendingTools, []);
});

test('OPENINGPROFILESLAB takes a host, four signed decimals and a shape', () => {
  for (const ok of [
    'FLOOR 1 2 3 4 CIRCLE',
    'floor -1.5 +2 3.25 0.5 ellipse',
    'ROOF 0 0 1 2 Circle',
    'roof 1 1 1 1 ELLIPSE',
    '  floor   -2   +0.5   3   0   circle  ',
  ]) {
    assert.equal(parse('OPENINGPROFILESLAB', ok), true, JSON.stringify(ok));
  }
  for (const bad of [
    '',
    'FLOOR 1 2 3 4',
    'FLOOR 1 2 3 4 CIRCLE extra',
    'WALL 1 2 3 4 CIRCLE',
    'FLOOR 1 2 3 4 RECT',
    'FLOOR 1 2 3 4 ARCH',
    'FLOOR 1 nope 3 4 CIRCLE',
    'FLOOR 1 2 3 4 5 CIRCLE',
    'FLOOR 1 2 3 4 CIRCLE,',
  ]) {
    assert.equal(parse('OPENINGPROFILESLAB', bad), false, JSON.stringify(bad));
  }
});

test('SCHEDULE and LEGEND take two coordinates and an optional free-text title', () => {
  for (const selector of ['SCHEDULE', 'LEGEND']) {
    for (const ok of [
      '0 0',
      '-1.5 +2',
      '0 0 Floor Plan A',
      '1.5 -2 My  Schedule  Title',
      '  1  -1   Title with spaces  ',
    ]) {
      assert.equal(parse(selector, ok), true, `${selector} ${JSON.stringify(ok)}`);
    }
    for (const bad of [
      '',
      '   ',
      '1',
      'nope 2',
      '1 nope',
      '1e3 2',
      '1 2e3 title',
    ]) {
      assert.equal(parse(selector, bad), false, `${selector} ${JSON.stringify(bad)}`);
    }
  }
});

test('round-11 typed lines are admitted in the BIM domain only', () => {
  const lines = [
    'OPENINGPROFILESLAB FLOOR 1 2 3 4 CIRCLE',
    'SCHEDULE 0 0 Floor Plan A',
    'LEGEND 0 0 Family Legend',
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

test('SCHEDULE and LEGEND keep their title case for the host', () => {
  for (const [typed, expected] of [
    ['schedule 0 0 Floor Plan A', 'SCHEDULE 0 0 Floor Plan A'],
    ['legend 1.5 -2 Family Legend', 'LEGEND 1.5 -2 Family Legend'],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
    const admission = admitCommandText(typed, { status: loaded, domain: 'bim' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.command, expected, typed);
  }
  // The profile-slab line is not case-preserving: the normal form upper-cases
  // it (the host parser also normalizes host/shape case-insensitively).
  assert.equal(
    commandTextForHost(
      splitCommandText('openingprofileslab floor 1 2 3 4 circle'),
      'openingprofileslab floor 1 2 3 4 circle',
    ),
    'OPENINGPROFILESLAB FLOOR 1 2 3 4 CIRCLE',
  );
});
