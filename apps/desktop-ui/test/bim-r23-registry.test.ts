// Round-23 BIM registry contracts: `FAMILYTYPE DELETE <family> <type>` and
// `FAMILYTYPE RENAME <family> <type> <new-type>` are host-admitted, catalogued,
// BIM-owned, covered by the local argument grammar and keep the typed case,
// spaces and quotes of the names. The Families panel references the three new
// management keys and the placement-tables panel references the three new
// legend-refresh keys; all six are translated in both catalogs, the catalog
// label/icon reuse existing entries, and the fixture keeps no pending tool.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { admitCommandText, filterCommandSuggestions, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { ARCHITECTURE_ARGUMENT_COMMANDS } from '../src/commands/argument-architecture-grammar.ts';
import { isSupportedCommand } from '../src/commands/command-support.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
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
  command: 'FAMILYTYPE',
  labelKey: 'bim.dock.tabs.families',
  icon: 'bimLoadFamilyType',
} as const;

const NEW_KEYS = {
  'bim.placement.tables.legend_refresh_name': { zh: '图例名称', en: 'Legend name' },
  'bim.placement.tables.legend_refresh': { zh: '刷新图例', en: 'Refresh Legend' },
  'bim.placement.tables.legend_refresh_invalid': {
    zh: '请输入有效的图例名称。',
    en: 'Enter a valid legend name.',
  },
  'bim.families.new_type_name': { zh: '新类型名称', en: 'New type name' },
  'bim.families.rename_type': { zh: '重命名类型', en: 'Rename Type' },
  'bim.families.delete_type': { zh: '删除类型', en: 'Delete Type' },
} as const;

const ACCEPTED = [
  'DELETE FamilyA TypeA',
  'delete FamilyA TypeA',
  'DELETE "Family A" "Type A"',
  'DELETE "Fam \\"A\\"" "Type\\\\1"',
  'DELETE 图例 类型',
  'DELETE  FamilyA   TypeA  ',
  `DELETE ${'F'.repeat(64)} ${'T'.repeat(64)}`,
  'RENAME FamilyA TypeA NewType',
  'rename FamilyA TypeA NewType',
  'RENAME "Family A" "Type A" "New Type"',
  'RENAME "Fam \\"A\\"" "Type\\\\1" "New \\"Type\\"\\\\"',
  `RENAME ${'F'.repeat(64)} ${'T'.repeat(64)} ${'N'.repeat(64)}`,
] as const;

const REFUSED = [
  '',
  '   ',
  'DELETE',
  'DELETE FamilyA',
  'DELETE FamilyA TypeA Extra',
  'DELETE FamilyA TypeA Extra Extra',
  'RENAME',
  'RENAME FamilyA TypeA',
  'RENAME FamilyA TypeA NewType Extra',
  'BOGUS FamilyA TypeA',
  'delete FamilyA TypeA Extra',
  'rename FamilyA TypeA',
  'DELETE "Family A TypeA',
  'RENAME "Family A" "Type A" "New Type',
  'DELETE "Family A"x "Type A"',
  'DELETE FamilyA TypeA\u0007',
  'DELETE FamilyA Type\u007fA',
  'DELETE\tFamilyA TypeA',
  'DELETE "" TypeA',
  'DELETE FamilyA "   "',
  'RENAME FamilyA TypeA ""',
  `DELETE ${'N'.repeat(65)} TypeA`,
  `RENAME FamilyA TypeA ${'N'.repeat(65)}`,
] as const;

function parse(argument: string): boolean {
  const spec = ARCHITECTURE_ARGUMENT_COMMANDS.FAMILYTYPE;
  assert.ok(spec, 'FAMILYTYPE is registered in the architecture grammar');
  return spec.parse(argument);
}

test('the round-23 command is host-admitted, catalogued, BIM-owned and in the argument tables', async () => {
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
  assert.equal(
    ARGUMENT_COMMANDS[ROW.command],
    ARCHITECTURE_ARGUMENT_COMMANDS[ROW.command],
    `${ROW.command} shares the architecture grammar row`,
  );
  assert.equal(Object.keys(ARGUMENT_COMMANDS).length, 430, 'the argument table now has 430 entries');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-9), 'PROJECTINFO');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-8), 'ASSEMBLY');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-10), 'FAMILYTYPE');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-11), 'LEGENDREFRESH');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-12), 'SCHEDULEREFRESH');
  const icons = await readModule('icons.tsx');
  assert.ok(icons.includes(`${ROW.icon}:`), `${ROW.icon} is an existing colored icon`);
});

test('round-23 typed lines are admitted in the BIM domain only', () => {
  for (const typed of [
    'FAMILYTYPE DELETE FamilyA TypeA',
    'familytype delete "Family A" "Type A"',
    'FAMILYTYPE rename FamilyA TypeA NewType',
    `FAMILYTYPE DELETE ${'F'.repeat(64)} ${'T'.repeat(64)}`,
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
    'FAMILYTYPE',
    'FAMILYTYPE DELETE',
    'FAMILYTYPE DELETE FamilyA',
    'FAMILYTYPE BOGUS FamilyA TypeA',
    'FAMILYTYPE DELETE FamilyA TypeA Extra',
    'FAMILYTYPE RENAME FamilyA TypeA',
    'FAMILYTYPE DELETE "Family A TypeA',
    'FAMILYTYPE DELETE FamilyA TypeA\u0007',
    `FAMILYTYPE DELETE ${'N'.repeat(65)} TypeA`,
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
});

test('the round-23 grammar matches the host DELETE/RENAME shape', () => {
  for (const argument of ACCEPTED) {
    assert.equal(parse(argument), true, JSON.stringify(argument));
  }
  for (const argument of REFUSED) {
    assert.equal(parse(argument), false, JSON.stringify(argument));
  }
});

test('FAMILYTYPE keeps the typed case, spaces and quotes of its names', () => {
  for (const [typed, expected] of [
    ['familytype delete FamilyA TypeA', 'FAMILYTYPE delete FamilyA TypeA'],
    ['FAMILYTYPE DELETE "Family A" "Type A"', 'FAMILYTYPE DELETE "Family A" "Type A"'],
    ['FAMILYTYPE rename FamilyA TypeA NewType', 'FAMILYTYPE rename FamilyA TypeA NewType'],
    [
      'FAMILYTYPE RENAME "Family A" "Type A" "New Type"',
      'FAMILYTYPE RENAME "Family A" "Type A" "New Type"',
    ],
    ['FAMILYTYPE DELETE  FamilyA   TypeA', 'FAMILYTYPE DELETE  FamilyA   TypeA'],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
  }
});

test('FAMILYTYPE is suggested by prefix and marked supported', () => {
  for (const query of ['FAMILYTYPE', 'FAMILY', 'FAM']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'FAMILYTYPE');
    assert.ok(row, `FAMILYTYPE is suggested for ${query}`);
    assert.equal(row.supported, true, `FAMILYTYPE is supported for ${query}`);
  }
});

test('the six round-23 keys exist in both catalogs with the exact contracted copy', async () => {
  assert.equal(Object.keys(NEW_KEYS).length, 6, 'the round adds exactly six new keys');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, 11526, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11526, 'en key count');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'catalogs stay in step');
  assert.equal(zh[ROW.labelKey], '族', 'the reused zh-CN families label');
  assert.equal(en[ROW.labelKey], 'Families', 'the reused en families label');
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

test('the Families and placement-tables panels reference the six new keys, all defined', async () => {
  const files = [
    'domains/bim/BimFamilies.tsx',
    'domains/bim/family-edit-model.ts',
    'domains/bim/BimPlacementTables.tsx',
    'domains/bim/placement-tables-model.ts',
  ];
  const referenced = new Set();
  for (const file of files) {
    const source = await readModule(file);
    for (const match of source.matchAll(/bim\.(?:families|placement\.tables)\.[a-z0-9_]+/g)) {
      referenced.add(match[0]);
    }
  }
  for (const key of Object.keys(NEW_KEYS)) {
    assert.ok(referenced.has(key), `${key} is referenced by the panels`);
  }
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of referenced) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is not empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is not empty`);
  }
});

test('the BIM tray fixture keeps no pending tool', async () => {
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  ) as { tray: string[]; pendingTools: string[] };
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
  assert.deepEqual(fixture.tray, BIM_TRAY.map(panel => panel.id), 'fixture tray follows BIM_TRAY');
});
