// Round-26 BIM registry contracts: `ASSEMBLY <name...>` is host-admitted,
// catalogued, BIM-owned, covered by the local argument grammar and keeps the
// typed case and inner spaces of the name. The assembly panel, tray entry and
// fixture reference the eleven assembly keys (create inputs, invalid/empty
// states, the member-count template, delete, the inline rename and the view
// action); all are translated in both catalogs with the contracted copy, and
// the fixture keeps no pending tool.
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
  command: 'ASSEMBLY',
  labelKey: 'bim.assembly.title',
  icon: 'bimBlock',
} as const;

const NEW_KEYS = {
  'bim.assembly.title': { zh: '装配', en: 'Assembly' },
  'bim.assembly.hint': {
    zh: '选择 BIM 图元并输入名称以创建装配。',
    en: 'Select BIM elements and enter a name to create an assembly.',
  },
  'bim.assembly.name': { zh: '装配名称', en: 'Assembly name' },
  'bim.assembly.create': { zh: '创建装配', en: 'Create Assembly' },
  'bim.assembly.invalid': {
    zh: '请输入有效的装配名称。',
    en: 'Enter a valid assembly name.',
  },
  'bim.assembly.delete': { zh: '删除装配', en: 'Delete Assembly' },
  'bim.assembly.empty': { zh: '暂无装配', en: 'No assemblies' },
  'bim.assembly.members': { zh: '{count} 个成员', en: '{count} members' },
  'bim.assembly.rename': { zh: '重命名装配', en: 'Rename Assembly' },
  'bim.assembly.rename_apply': { zh: '确定', en: 'OK' },
  'bim.assembly.view': { zh: '创建视图', en: 'Create View' },
} as const;

const ACCEPTED = [
  'Assembly 1',
  'Curtain Wall Assembly',
  '  Assembly  1  ',
  'As-Built',
  'myAssembly',
  '图元 装配',
  '"Acme" "Tower"',
  'A-1 / B.2',
  'A'.repeat(64),
] as const;

const REFUSED = [
  '',
  '   ',
  'A'.repeat(65),
  'A\u0000B',
  'A\u0007B',
  'A\u007fB',
  'A\u009fB',
] as const;

function parse(argument: string): boolean {
  const spec = ARCHITECTURE_ARGUMENT_COMMANDS.ASSEMBLY;
  assert.ok(spec, 'ASSEMBLY is registered in the architecture grammar');
  return spec.parse(argument);
}

test('the round-26 command is host-admitted, catalogued, BIM-owned and in the argument tables', async () => {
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
  assert.equal(Object.keys(ARGUMENT_COMMANDS).length, 436, 'the argument table now has 433 entries');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-8), 'ASSEMBLY');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-9), 'PROJECTINFO');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-10), 'FAMILYTYPE');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-11), 'LEGENDREFRESH');
  const icons = await readModule('icons.tsx');
  assert.ok(icons.includes(`${ROW.icon}:`), `${ROW.icon} is an existing colored icon`);
});

test('round-26 typed lines are admitted in the BIM domain only', () => {
  for (const typed of [
    'ASSEMBLY Curtain Wall',
    'assembly Assembly 1',
    'ASSEMBLY As-Built',
    'ASSEMBLY 图元 装配',
    'ASSEMBLY "Acme" "Tower"',
    `ASSEMBLY ${'A'.repeat(64)}`,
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
    'ASSEMBLY',
    'ASSEMBLY   ',
    `ASSEMBLY ${'A'.repeat(65)}`,
    'ASSEMBLY A\u0000B',
    'ASSEMBLY A\u0007B',
    'ASSEMBLY A\u007fB',
    'ASSEMBLY A\u009fB',
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
});

test('the round-26 grammar matches the host name shape', () => {
  for (const argument of ACCEPTED) {
    assert.equal(parse(argument), true, JSON.stringify(argument));
  }
  for (const argument of REFUSED) {
    assert.equal(parse(argument), false, JSON.stringify(argument));
  }
});

test('ASSEMBLY keeps the typed case and inner spaces of its name', () => {
  for (const [typed, expected] of [
    ['assembly Curtain Wall', 'ASSEMBLY Curtain Wall'],
    ['ASSEMBLY 图元 装配', 'ASSEMBLY 图元 装配'],
    ['ASSEMBLY As-Built', 'ASSEMBLY As-Built'],
    ['assembly   Curtain  Wall', 'ASSEMBLY   Curtain  Wall'],
    ['ASSEMBLY myAssembly', 'ASSEMBLY myAssembly'],
    ['ASSEMBLY "Acme" "Tower"', 'ASSEMBLY "Acme" "Tower"'],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
  }
});

test('ASSEMBLY is suggested by prefix and marked supported', () => {
  for (const query of ['ASSEMBLY', 'ASSEMBL', 'ASS']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'ASSEMBLY');
    assert.ok(row, `ASSEMBLY is suggested for ${query}`);
    assert.equal(row.supported, true, `ASSEMBLY is supported for ${query}`);
  }
});

test('the eleven assembly keys exist in both catalogs with the exact contracted copy', async () => {
  assert.equal(Object.keys(NEW_KEYS).length, 11, 'the assembly panel owns exactly eleven keys');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, 11549, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11549, 'en key count');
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

test('the assembly panel, tray entry and registry reference the eleven assembly keys', async () => {
  const files = [
    'domains/bim/BimAssemblyTools.tsx',
    'domains/bim/assembly-tools-model.ts',
    'domains/bim/tray.ts',
  ];
  const referenced = new Set();
  for (const file of files) {
    const source = await readModule(file);
    for (const match of source.matchAll(/bim\.assembly\.[a-z0-9_]+/g)) {
      referenced.add(match[0]);
    }
  }
  assert.deepEqual(
    [...referenced].sort(),
    Object.keys(NEW_KEYS).sort(),
    'the panel, model and tray reference the eleven assembly keys',
  );
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of referenced) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is not empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is not empty`);
  }
  const panel = BIM_TRAY.filter(entry => entry.id === 'bim.assembly');
  assert.equal(panel.length, 1, 'one assembly tray entry');
  assert.equal(panel[0].titleKey, 'bim.assembly.title', 'tray entry title key');
  assert.equal(panel[0].kind, 'bimAssembly', 'tray entry body kind');
  assert.equal(panel[0].pendingKey, undefined, 'the panel is live, not pending');
  const registry = await readModule('domains/ui/registry.ts');
  const slots = await readModule('domains/ui/slots.ts');
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.ok(registry.includes("'bimAssembly'"), 'registry admits the bimAssembly body kind');
  assert.ok(slots.includes("'bimAssembly'"), 'the tray slot union includes bimAssembly');
  assert.ok(body.includes("case 'bimAssembly':"), 'the tray body renders the assembly panel');
});

test('the BIM tray fixture keeps no pending tool', async () => {
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  ) as { tray: string[]; pendingTools: string[] };
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
  assert.deepEqual(fixture.tray, BIM_TRAY.map(panel => panel.id), 'fixture tray follows BIM_TRAY');
});
