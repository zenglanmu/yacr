// Round-17 BIM registry contracts: `KEYNOTELEADER` and `SPOTELEVATION` are
// host-admitted, catalogued, BIM-owned, covered by the local argument grammars,
// and preserve user-entered key case for the host. The view filters panel now
// also references the two optional parameter-condition labels, and every new
// key is translated in both catalogs.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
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
  { command: 'KEYNOTELEADER', labelKey: 'bim.item.keynote_leader', icon: 'bimLeader' },
  { command: 'SPOTELEVATION', labelKey: 'bim.item.spot_elevation', icon: 'bimElevation' },
] as const;

const NEW_KEYS = {
  'bim.viewfilters.parameter': { zh: '参数（可选）', en: 'Parameter (optional)' },
  'bim.viewfilters.value': { zh: '值（可选）', en: 'Value (optional)' },
  'bim.item.keynote_leader': { zh: '带引线注释标记', en: 'Keynote with Leader' },
  'bim.item.spot_elevation': { zh: '标高符号', en: 'Spot Elevation' },
} as const;

const ACCEPTED = {
  KEYNOTELEADER: [
    '1 2 3 4 A1',
    '-1.5 +2 3.25 4 EW-1',
    '0 0 0 0 Aa-9_2',
    '1000000 -1000000 1000000 1000000 K',
  ],
  SPOTELEVATION: ['1 2', '-1.5 +2', '0 0', '1000000 -1000000'],
} as const;

const REFUSED = {
  KEYNOTELEADER: [
    '',
    '1 2 3 4',
    '1 2 3',
    '1 2 3 4 A B',
    '1 2 3 4 A1 extra',
    'x 2 3 4 A1',
    '1 y 3 4 A1',
    '1 2 x 4 A1',
    '1 2 3 y A1',
    'NaN 2 3 4 A1',
    '1 2 3 4 K\u0007',
  ],
  SPOTELEVATION: ['', '1', '1 2 3', 'x 2', '1 y', 'NaN 2', '1 2x', '1.5.2 3'],
} as const;

function parse(command: string, argument: string): boolean {
  const spec = ARCHITECTURE_ARGUMENT_COMMANDS[command];
  assert.ok(spec, `${command} is registered in the architecture grammar`);
  return spec.parse(argument);
}

test('the two round-17 commands are host-admitted, catalogued, BIM-owned and in the argument tables', () => {
  for (const row of ROWS) {
    assert.ok(HOST_NAMES.includes(row.command), `${row.command} in the host mirror`);
    assert.equal(isSupportedCommand(row.command), true, `${row.command} admitted`);
    assert.equal(
      COMMAND_CATALOG.filter(entry => entry.id === row.command).length,
      1,
      `${row.command} appears exactly once`,
    );
    assert.deepEqual(
      { ...COMMAND_CATALOG.find(entry => entry.id === row.command) },
      { id: row.command, labelKey: row.labelKey, icon: row.icon, group: 'draw' },
      `${row.command} catalog row`,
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
  assert.equal(Object.keys(ARGUMENT_COMMANDS).length, 446, 'the argument table now has 433 entries');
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

test('round-17 typed lines are admitted in the BIM domain only', () => {
  const lines = [
    'KEYNOTELEADER 1 2 3 4 A1',
    'KEYNOTELEADER -1.5 +2 3.25 4 EW-1',
    'SPOTELEVATION 1 2',
    'SPOTELEVATION -1.5 +2',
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
  for (const bad of [
    'KEYNOTELEADER',
    'KEYNOTELEADER 1 2 3 4',
    'KEYNOTELEADER 1 2 3 4 A B',
    'KEYNOTELEADER x 2 3 4 A1',
    'SPOTELEVATION',
    'SPOTELEVATION 1',
    'SPOTELEVATION 1 2 3',
    'SPOTELEVATION x 2',
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
});

test('the round-17 grammars match the host line shapes', () => {
  for (const [command, cases] of Object.entries(ACCEPTED)) {
    for (const argument of cases) {
      assert.equal(parse(command, argument), true, `${command} ${JSON.stringify(argument)}`);
    }
  }
  for (const [command, cases] of Object.entries(REFUSED)) {
    for (const argument of cases) {
      assert.equal(parse(command, argument), false, `${command} ${JSON.stringify(argument)}`);
    }
  }
  // A 65-character key is still a syntactically valid token: the host owns the
  // 1..=64 bound and answers `keynoteleader.key`.
  assert.equal(parse('KEYNOTELEADER', `0 0 0 0 ${'K'.repeat(65)}`), true);
});

test('KEYNOTELEADER keeps the typed case of its key and SPOTELEVATION upper-cases only the selector', () => {
  for (const [typed, expected] of [
    ['keynoteleader 1 2 3 4 EW-1', 'KEYNOTELEADER 1 2 3 4 EW-1'],
    ['keynoteleader -1.5 +2 3.25 4 Aa1', 'KEYNOTELEADER -1.5 +2 3.25 4 Aa1'],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
    const admission = admitCommandText(typed, { status: loaded, domain: 'bim' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.command, expected, typed);
  }
  for (const [typed, expected] of [
    ['spotelevation -1.5 +2', 'SPOTELEVATION -1.5 +2'],
    ['SPOTELEVATION 10 20', 'SPOTELEVATION 10 20'],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
  }
});

test('the round-17 icons resolve in the icon map', async () => {
  const source = await readModule('icons.tsx');
  const map = /const P = \{([\s\S]*?)\n\};/.exec(source);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  const body = map[1];
  for (const icon of ['bimLeader', 'bimElevation']) {
    assert.match(body, new RegExp(`\\n  ${icon}:`), `${icon} must be a key of the Icon map`);
  }
});

test('the four new keys exist in both catalogs with the exact contracted copy', async () => {
  assert.equal(Object.keys(NEW_KEYS).length, 4, 'the round adds exactly 4 keys');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, 11572, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11572, 'en key count');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'catalogs stay in step');
  const product = /revit|autocad|autodesk|solidworks|sketchup|archicad|yacr/i;
  const dev = /尚未实现|未实现|未建模|未接线|宿主|本构建|本宿主|本版本|待定|占位|\bpending\b|not implemented|not modeled|not modelled|not wired|\bhost\b|\bADR\b|this build|this host|placeholder/i;
  for (const [key, copy] of Object.entries(NEW_KEYS)) {
    assert.equal(zh[key], copy.zh, `zh-CN ${key}`);
    assert.equal(en[key], copy.en, `en ${key}`);
    assert.doesNotMatch(copy.zh, product, `zh-CN ${key} names no product`);
    assert.doesNotMatch(copy.en, product, `en ${key} names no product`);
    assert.doesNotMatch(copy.zh, dev, `zh-CN ${key} uses no development wording`);
    assert.doesNotMatch(copy.en, dev, `en ${key} uses no development wording`);
  }
});

test('the view filters panel and model reference the eleven body keys, including parameter and value', async () => {
  const files = [
    'domains/bim/BimViewFilters.tsx',
    'domains/bim/view-filters-model.ts',
  ];
  const referenced = new Set();
  for (const file of files) {
    const source = await readModule(file);
    for (const match of source.matchAll(/bim\.viewfilters\.[a-z0-9_]+/g)) {
      referenced.add(match[0]);
    }
  }
  assert.ok(referenced.has('bim.viewfilters.parameter'), 'panel references parameter');
  assert.ok(referenced.has('bim.viewfilters.value'), 'panel references value');
  const expected = [
    'bim.viewfilters.add',
    'bim.viewfilters.apply',
    'bim.viewfilters.category',
    'bim.viewfilters.clear',
    'bim.viewfilters.delete',
    'bim.viewfilters.empty',
    'bim.viewfilters.hint',
    'bim.viewfilters.invalid',
    'bim.viewfilters.name',
    'bim.viewfilters.parameter',
    'bim.viewfilters.value',
  ];
  assert.deepEqual([...referenced].sort(), expected.sort());
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of referenced) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
  }
});
