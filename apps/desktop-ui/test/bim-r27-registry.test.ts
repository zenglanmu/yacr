// Round-27 BIM registry contracts: `ASSEMBLYDELETE <name...>` and
// `ASSEMBLYLIST` are host-admitted, catalogued, BIM-owned, covered by the local
// argument grammar and keep the typed case and inner spaces of the name. The
// assembly panel's list/delete actions reference the three new keys and the
// fixture keeps no pending tool.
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
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { isAssemblies } from '../src/cad/cad-status-parse-assemblies.ts';
import { assemblyRows } from '../src/domains/bim/assembly-tools-model.ts';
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
  { id: 'ASSEMBLYDELETE', labelKey: 'bim.assembly.delete', icon: 'bimErase' },
  { id: 'ASSEMBLYLIST', labelKey: 'bim.assembly.title', icon: 'bimBlock' },
] as const;

const NEW_KEYS = {
  'bim.assembly.delete': { zh: '删除装配', en: 'Delete Assembly' },
  'bim.assembly.empty': { zh: '暂无装配', en: 'No assemblies' },
  'bim.assembly.members': { zh: '{count} 个成员', en: '{count} members' },
} as const;

const BASE_STATUS = {
  documentLabel: null, entityCount: null, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: false, canPlot: false,
  canFit: false, backend: null, adapter: null, camera: null, importCount: 0,
  frameCount: 0, cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

const ACCEPTED = [
  'Tower A',
  'Curtain Wall Assembly',
  '  Wall   Assembly  ',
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

test('both round-27 commands are host-admitted, catalogued, BIM-owned and in the argument tables', async () => {
  for (const row of ROWS) {
    assert.ok(HOST_NAMES.includes(row.id), `${row.id} in the host mirror`);
    assert.equal(isSupportedCommand(row.id), true, `${row.id} admitted`);
    assert.equal(
      COMMAND_CATALOG.filter(entry => entry.id === row.id).length,
      1,
      `${row.id} appears exactly once`,
    );
    assert.deepEqual(
      { ...COMMAND_CATALOG.find(entry => entry.id === row.id) },
      { id: row.id, labelKey: row.labelKey, icon: row.icon, group: 'draw' },
      `${row.id} catalog row`,
    );
    assert.deepEqual(commandOwnerDomains(row.id), ['bim'], `${row.id} BIM-owned`);
    assert.equal(commandAllowedInDomain(row.id, 'bim'), true, `${row.id} allowed in bim`);
    for (const other of ['cad2d', 'concept', 'mechanical']) {
      assert.equal(commandAllowedInDomain(row.id, other), false, `${row.id} not ${other}`);
    }
    assert.ok(AGENT_DOMAIN_COMMANDS.bim.has(row.id), `${row.id} plugin mirror`);
    assert.ok(ARGUMENT_COMMANDS[row.id], `${row.id} in ARGUMENT_COMMANDS`);
    assert.equal(
      ARGUMENT_COMMANDS[row.id],
      ARCHITECTURE_ARGUMENT_COMMANDS[row.id],
      `${row.id} shares the architecture grammar row`,
    );
  }
  assert.equal(
    ARGUMENT_COMMANDS.ASSEMBLYDELETE.requiresArgument,
    true,
    'ASSEMBLYDELETE requires an argument',
  );
  assert.notEqual(
    ARGUMENT_COMMANDS.ASSEMBLYLIST.requiresArgument,
    true,
    'ASSEMBLYLIST is a no-argument command',
  );
  assert.equal(Object.keys(ARGUMENT_COMMANDS).length, 439, 'the argument table now has 433 entries');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-6), 'ASSEMBLYLIST');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-7), 'ASSEMBLYDELETE');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-8), 'ASSEMBLY');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-5), 'ASSEMBLYRENAME');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-4), 'MULLION');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-3), 'MULLIONH');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-9), 'PROJECTINFO');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-10), 'FAMILYTYPE');
  const icons = await readModule('icons.tsx');
  assert.ok(icons.includes('bimErase:'), 'bimErase is an existing colored icon');
  assert.ok(icons.includes('bimBlock:'), 'bimBlock is an existing colored icon');
});

test('round-27 grammar matches the host name shape and the no-argument list', () => {
  const parseDelete = ARCHITECTURE_ARGUMENT_COMMANDS.ASSEMBLYDELETE.parse;
  for (const argument of ACCEPTED) {
    assert.equal(parseDelete(argument), true, JSON.stringify(argument));
  }
  for (const argument of REFUSED) {
    assert.equal(parseDelete(argument), false, JSON.stringify(argument));
  }
  const parseList = ARCHITECTURE_ARGUMENT_COMMANDS.ASSEMBLYLIST.parse;
  assert.equal(parseList(''), true);
  assert.equal(parseList('   '), true);
  for (const argument of ['foo', 'LIST', '1', 'foo bar', 'x\u0000y', 'A'.repeat(65)]) {
    assert.equal(parseList(argument), false, JSON.stringify(argument));
  }
});

test('round-27 typed lines are admitted in the BIM domain only', () => {
  for (const typed of [
    'ASSEMBLYDELETE Tower A',
    'assemblydelete Curtain Wall',
    'ASSEMBLYDELETE As-Built',
    'ASSEMBLYDELETE 图元 装配',
    'ASSEMBLYDELETE "Acme" "Tower"',
    `ASSEMBLYDELETE ${'A'.repeat(64)}`,
    'ASSEMBLYLIST',
    'assemblylist',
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
    'ASSEMBLYDELETE',
    'ASSEMBLYDELETE   ',
    `ASSEMBLYDELETE ${'A'.repeat(65)}`,
    'ASSEMBLYDELETE A\u0000B',
    'ASSEMBLYDELETE A\u0007B',
    'ASSEMBLYDELETE A\u007fB',
    'ASSEMBLYDELETE A\u009fB',
    'ASSEMBLYLIST foo',
    'ASSEMBLYLIST LIST',
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
});

test('ASSEMBLYDELETE keeps the typed case and inner spaces of its name', () => {
  for (const [typed, expected] of [
    ['assemblydelete Curtain Wall', 'ASSEMBLYDELETE Curtain Wall'],
    ['ASSEMBLYDELETE 图元 装配', 'ASSEMBLYDELETE 图元 装配'],
    ['ASSEMBLYDELETE As-Built', 'ASSEMBLYDELETE As-Built'],
    ['assemblydelete   Curtain  Wall', 'ASSEMBLYDELETE   Curtain  Wall'],
    ['ASSEMBLYDELETE myAssembly', 'ASSEMBLYDELETE myAssembly'],
    ['ASSEMBLYDELETE "Acme" "Tower"', 'ASSEMBLYDELETE "Acme" "Tower"'],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
  }
});

test('round-27 commands are suggested by prefix and marked supported', () => {
  for (const query of ['ASSEMBLYDELETE', 'ASSEMBLYDEL', 'ASSEMBLY', 'ASSEMBL', 'ASS']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'ASSEMBLYDELETE');
    assert.ok(row, `ASSEMBLYDELETE is suggested for ${query}`);
    assert.equal(row.supported, true, `ASSEMBLYDELETE is supported for ${query}`);
  }
  for (const query of ['ASSEMBLYLIST', 'ASSEMBLYL', 'ASSEMBLY', 'ASSEMBL', 'ASS']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'ASSEMBLYLIST');
    assert.ok(row, `ASSEMBLYLIST is suggested for ${query}`);
    assert.equal(row.supported, true, `ASSEMBLYLIST is supported for ${query}`);
  }
});

test('the three round-27 keys exist in both catalogs with the exact contracted copy', async () => {
  assert.equal(Object.keys(NEW_KEYS).length, 3, 'the round adds exactly three new keys');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, 11550, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11550, 'en key count');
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
  assert.match(zh['bim.assembly.members'], /\{count\}/, 'zh-CN member template keeps the placeholder');
  assert.match(en['bim.assembly.members'], /\{count\}/, 'en member template keeps the placeholder');
});

test('the assembly panel, list projection and fixture reference the round-27 copy and stay compatible', async () => {
  const panel = await readModule('domains/bim/BimAssemblyTools.tsx');
  const model = await readModule('domains/bim/assembly-tools-model.ts');
  for (const key of Object.keys(NEW_KEYS)) {
    assert.ok(
      panel.includes(key) || model.includes(key),
      `the assembly panel or model references ${key}`,
    );
  }
  assert.match(panel, /assemblyRows\(shell\.status\?\.assemblies\)/, 'the panel reads the host list projection');
  assert.match(panel, /t\('bim\.assembly\.delete'\)/, 'the panel labels the delete action');
  assert.match(panel, /t\('bim\.assembly\.empty'\)/, 'the panel shows the empty copy');
  assert.match(panel, /t\('bim\.assembly\.members'/, 'the panel renders the member template');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of Object.keys(NEW_KEYS)) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is not empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is not empty`);
  }
  // `cad_status.assemblies` stays optional for an older host and compatible
  // with the panel's `assemblyRows` coercion.
  const older = parseCadStatus({ ...BASE_STATUS });
  assert.equal(older.assemblies, undefined);
  assert.deepEqual(assemblyRows(older.assemblies), []);
  const rows = [{ name: 'Tower A', memberCount: 3 }, { name: 'Curtain Wall Assembly', memberCount: 0 }];
  const parsed = parseCadStatus({ ...BASE_STATUS, assemblies: rows });
  assert.deepEqual(parsed.assemblies, rows);
  assert.equal(isAssemblies([]), true);
  assert.equal(isAssemblies(rows), true);
  assert.equal(isAssemblies([{ name: 'Bad', memberCount: -1 }]), false);
  assert.deepEqual(assemblyRows(parsed.assemblies), rows);
  // The fixture keeps no pending tool.
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  ) as { tray: string[]; pendingTools: string[] };
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
});
