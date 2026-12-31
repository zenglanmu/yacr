// Round-28 BIM registry contracts: `ASSEMBLYRENAME <old> <new>` is a
// host-admitted, catalogued, BIM-owned, Work-only command covered by the local
// two-field grammar and keeps the typed case, spaces and quotes of both names.
// The assembly panel's inline rename references the two new copy keys plus the
// shared cancel key and the fixture keeps no pending tool.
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

const ROW = { id: 'ASSEMBLYRENAME', labelKey: 'bim.assembly.rename', icon: 'bimBedit' } as const;

const NEW_KEYS = {
  'bim.assembly.rename': { zh: '重命名装配', en: 'Rename Assembly' },
  'bim.assembly.rename_apply': { zh: '确定', en: 'OK' },
} as const;

const ACCEPTED = [
  'Old New',
  '  Old   New  ',
  'Curtain Renamed',
  '"Curtain Wall" "Core Renamed"',
  'As-Built Renamed',
  'myOld myNew',
  '图元装配 图元装配2',
  '"  padded  " "x y"',
  '"Old \\"A\\"" "New \\\\B"',
  'Old"Name New',
  `${'A'.repeat(64)} ${'B'.repeat(64)}`,
] as const;

const REFUSED = [
  '',
  '   ',
  'OnlyOne',
  'A B C',
  '"" "New"',
  '"   " "New"',
  '"Old" ""',
  '"Old Name',
  '"Old Name"x New',
  '"Old Name" "New Name" extra',
  'Old\tNew',
  'A\u0000B New',
  'A\u0007B New',
  'A\u007fB New',
  'A\u009fB New',
  `${'A'.repeat(65)} New`,
  `Old ${'B'.repeat(65)}`,
] as const;

test('round-28 command is host-admitted, catalogued, BIM-owned and in the argument tables', async () => {
  assert.ok(HOST_NAMES.includes(ROW.id), `${ROW.id} in the host mirror`);
  assert.equal(isSupportedCommand(ROW.id), true, `${ROW.id} admitted`);
  assert.equal(
    COMMAND_CATALOG.filter(entry => entry.id === ROW.id).length,
    1,
    `${ROW.id} appears exactly once`,
  );
  assert.deepEqual(
    { ...COMMAND_CATALOG.find(entry => entry.id === ROW.id) },
    { id: ROW.id, labelKey: ROW.labelKey, icon: ROW.icon, group: 'draw' },
    `${ROW.id} catalog row`,
  );
  assert.deepEqual(commandOwnerDomains(ROW.id), ['bim'], `${ROW.id} BIM-owned`);
  assert.equal(commandAllowedInDomain(ROW.id, 'bim'), true, `${ROW.id} allowed in bim`);
  for (const other of ['cad2d', 'concept', 'mechanical']) {
    assert.equal(commandAllowedInDomain(ROW.id, other), false, `${ROW.id} not ${other}`);
  }
  assert.ok(AGENT_DOMAIN_COMMANDS.bim.has(ROW.id), `${ROW.id} plugin mirror`);
  assert.ok(ARGUMENT_COMMANDS[ROW.id], `${ROW.id} in ARGUMENT_COMMANDS`);
  assert.equal(
    ARGUMENT_COMMANDS[ROW.id],
    ARCHITECTURE_ARGUMENT_COMMANDS[ROW.id],
    `${ROW.id} shares the architecture grammar row`,
  );
  assert.equal(
    ARGUMENT_COMMANDS.ASSEMBLYRENAME.requiresArgument,
    true,
    'ASSEMBLYRENAME requires an argument',
  );
  assert.equal(Object.keys(ARGUMENT_COMMANDS).length, 428, 'the argument table now has 428 entries');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-5), 'ASSEMBLYRENAME');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-4), 'MULLION');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-3), 'MULLIONH');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-6), 'ASSEMBLYLIST');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-7), 'ASSEMBLYDELETE');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-8), 'ASSEMBLY');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-9), 'PROJECTINFO');
  const icons = await readModule('icons.tsx');
  assert.ok(icons.includes('bimBedit:'), 'bimBedit is an existing colored icon');
});

test('round-28 grammar matches the two-field quoted parser rules', () => {
  const parse = ARCHITECTURE_ARGUMENT_COMMANDS.ASSEMBLYRENAME.parse;
  for (const argument of ACCEPTED) {
    assert.equal(parse(argument), true, JSON.stringify(argument));
  }
  for (const argument of REFUSED) {
    assert.equal(parse(argument), false, JSON.stringify(argument));
  }
});

test('round-28 typed lines are admitted in the BIM domain only', () => {
  for (const typed of [
    'ASSEMBLYRENAME Old New',
    'assemblyrename Curtain Wall',
    'ASSEMBLYRENAME "Curtain Wall" "Core Renamed"',
    'ASSEMBLYRENAME 图元装配 图元装配2',
    'ASSEMBLYRENAME Old"Name New',
    `ASSEMBLYRENAME ${'A'.repeat(64)} ${'B'.repeat(64)}`,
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
    'ASSEMBLYRENAME',
    'ASSEMBLYRENAME   ',
    'ASSEMBLYRENAME OnlyOne',
    'ASSEMBLYRENAME A B C',
    'ASSEMBLYRENAME "Old Name',
    'ASSEMBLYRENAME "Old Name"x New',
    'ASSEMBLYRENAME A\u0000B New',
    'ASSEMBLYRENAME A\u0007B New',
    'ASSEMBLYRENAME A\u007fB New',
    'ASSEMBLYRENAME A\u009fB New',
    `ASSEMBLYRENAME ${'A'.repeat(65)} New`,
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
});

test('ASSEMBLYRENAME keeps the typed case, spaces and quotes of both names', () => {
  for (const [typed, expected] of [
    ['assemblyrename Old New', 'ASSEMBLYRENAME Old New'],
    ['ASSEMBLYRENAME 图元装配 图元装配2', 'ASSEMBLYRENAME 图元装配 图元装配2'],
    ['ASSEMBLYRENAME As-Built Renamed', 'ASSEMBLYRENAME As-Built Renamed'],
    ['assemblyrename   Old   New', 'ASSEMBLYRENAME   Old   New'],
    ['ASSEMBLYRENAME "Curtain Wall" "Core Renamed"', 'ASSEMBLYRENAME "Curtain Wall" "Core Renamed"'],
    ['assemblyrename Old"Name New', 'ASSEMBLYRENAME Old"Name New'],
    ['ASSEMBLYRENAME "Old \\"A\\"" "New \\\\B"', 'ASSEMBLYRENAME "Old \\"A\\"" "New \\\\B"'],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
  }
});

test('round-28 command is suggested by prefix and marked supported', () => {
  for (const query of ['ASSEMBLYRENAME', 'ASSEMBLYREN', 'ASSEMBLYR', 'ASSEMBLY', 'ASSEMBL', 'ASS']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'ASSEMBLYRENAME');
    assert.ok(row, `ASSEMBLYRENAME is suggested for ${query}`);
    assert.equal(row.supported, true, `ASSEMBLYRENAME is supported for ${query}`);
  }
});

test('the two round-28 keys exist in both catalogs with the exact contracted copy', async () => {
  assert.equal(Object.keys(NEW_KEYS).length, 2, 'the round adds exactly two new keys');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, 11526, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11526, 'en key count');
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

test('the assembly panel references the round-28 copy and the fixture keeps no pending tool', async () => {
  const panel = await readModule('domains/bim/BimAssemblyTools.tsx');
  const model = await readModule('domains/bim/assembly-tools-model.ts');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of ['bim.assembly.rename', 'bim.assembly.rename_apply', 'tool.cancel']) {
    assert.ok(
      panel.includes(key) || model.includes(key),
      `the assembly panel or model references ${key}`,
    );
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is not empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is not empty`);
  }
  // The fixture keeps no pending tool.
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  ) as { tray: string[]; pendingTools: string[] };
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
});
