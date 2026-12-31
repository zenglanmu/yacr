// Round-36 BIM registry contracts: `MULLIONH <x> <y> <z> <length> <height>
// <depth> [name...]` is a host-admitted, catalogued, BIM-owned, Work-only
// horizontal mullion that shares the local six-decimal-plus-optional-name
// grammar and keeps the typed case and inner spaces of the name. The mullion
// panel gains the orientation select and the four new panel keys, the Massing
// row stays unchanged, and the fixture keeps no pending tool.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import {
  admitCommandText,
  filterCommandSuggestions,
  setCommandCatalog,
} from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { ARCHITECTURE_ARGUMENT_COMMANDS } from '../src/commands/argument-architecture-grammar.ts';
import { isSupportedCommand } from '../src/commands/command-support.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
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
  id: 'MULLIONH',
  labelKey: 'bim.mullion.horizontal_title',
  icon: 'bimCurtainByFace',
} as const;

const NEW_KEYS = {
  'bim.mullion.orientation': { zh: '方向', en: 'Orientation' },
  'bim.mullion.vertical': { zh: '竖直', en: 'Vertical' },
  'bim.mullion.horizontal': { zh: '水平', en: 'Horizontal' },
  'bim.mullion.length': { zh: '长度', en: 'Length' },
  'bim.mullion.horizontal_title': { zh: '水平竖梃', en: 'Horizontal Mullion' },
} as const;

const HINT = {
  zh: '输入位置与截面尺寸以创建竖直或水平竖梃。',
  en: 'Enter the position and section size to create a vertical or horizontal mullion.',
} as const;

const ACCEPTED = [
  '1 2 3 4 5 6',
  '0 0 0 0.1 0.1 0.1',
  '-1 +2 3.5 4 5 6',
  '0001.50 -0 +0.25 1 2 3',
  '1000000 -1000000 0 1000000 1000000 1000000',
  '1 2 3 4 5 6 Post',
  '1 2 3 4 5 6 Corner Post',
  '1 2 3 4 5 6 名称 A',
  '  1   2  3   4  5   6   ',
  '  1 2 3 4 5 6  Corner   Post  ',
  `1 2 3 4 5 6 ${'A'.repeat(64)}`,
] as const;

const REFUSED = [
  '',
  '   ',
  '1',
  '1 2 3 4 5',
  'bad 2 3 4 5 6',
  '1 bad 3 4 5 6',
  '1 2 bad 4 5 6',
  '1 2 3 bad 5 6',
  '1 2 3 4 bad 6',
  '1 2 3 4 5 bad',
  '1e3 2 3 4 5 6',
  '1 2 3 4 5 1E3',
  '.5 2 3 4 5 6',
  '5. 2 3 4 5 6',
  'NaN 2 3 4 5 6',
  'Infinity 2 3 4 5 6',
  '1,5 2 3 4 5 6',
  '--1 2 3 4 5 6',
  '1 2 3 4 5 6 A\tB',
  '1\t2 3 4 5 6',
  '1 2 3 4 5 6 A\u0000B',
  '1 2 3 4 5 6 A\u0007B',
  '1 2 3 4 5 6 A\u007fB',
  '1 2 3 4 5 6 A\u009fB',
  `1 2 3 4 5 6 ${'A'.repeat(65)}`,
  `1 2 3 4 5 6 ${'A'.repeat(64)} B`,
  '9'.repeat(400) + ' 2 3 4 5 6',
] as const;

test('round-36 horizontal mullion is host-admitted, catalogued, BIM-owned and in the argument tables', async () => {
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
    ARGUMENT_COMMANDS.MULLIONH.requiresArgument,
    true,
    'MULLIONH requires an argument',
  );
  assert.equal(Object.keys(ARGUMENT_COMMANDS).length, 427, 'the argument table now has 427 entries');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-2), 'MULLIONH');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-3), 'MULLION');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-4), 'ASSEMBLYRENAME');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-5), 'ASSEMBLYLIST');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-6), 'ASSEMBLYDELETE');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-7), 'ASSEMBLY');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-8), 'PROJECTINFO');
  const icons = await readModule('icons.tsx');
  assert.ok(icons.includes('bimCurtainByFace:'), 'bimCurtainByFace is an existing colored icon');
});

test('round-36 grammar matches the six-decimal plus optional-name rules', () => {
  const parse = ARCHITECTURE_ARGUMENT_COMMANDS.MULLIONH.parse;
  for (const argument of ACCEPTED) {
    assert.equal(parse(argument), true, JSON.stringify(argument));
  }
  for (const argument of REFUSED) {
    assert.equal(parse(argument), false, JSON.stringify(argument));
  }
});

test('MULLIONH is admitted in BIM only and refused in other domains', () => {
  for (const typed of [
    'MULLIONH 1 2 3 4 5 6',
    'MULLIONH 0 0 0 0.1 0.1 0.1',
    'mullionh -1 +2 3.5 4 5 6',
    'MULLIONH 1 2 3 4 5 6 Post A',
    'MULLIONH 1 2 3 4 5 6 Corner Post',
    'MULLIONH 1 2 3 4 5 6 名称 A',
    `MULLIONH 1 2 3 4 5 6 ${'A'.repeat(64)}`,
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
    'MULLIONH',
    'MULLIONH   ',
    'MULLIONH 1 2 3 4 5',
    'MULLIONH bad 2 3 4 5 6',
    'MULLIONH 1 2 3 4 5 1e3',
    'MULLIONH 1 2 3 4 5 6 A\tB',
    'MULLIONH 1 2 3 4 5 6 A\u0000B',
    `MULLIONH 1 2 3 4 5 6 ${'A'.repeat(65)}`,
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
});

test('MULLIONH keeps the typed case and inner spaces of the optional name', () => {
  for (const [typed, expected] of [
    ['mullionh 1 2 3 4 5 6', 'MULLIONH 1 2 3 4 5 6'],
    ['MULLIONH 1 2 3 4 5 6 Post A', 'MULLIONH 1 2 3 4 5 6 Post A'],
    ['mullionh 1 2 3 4 5 6  Corner   Post', 'MULLIONH 1 2 3 4 5 6  Corner   Post'],
    ['mullionh 1 2 3 4 5 6 图元 竖梃', 'MULLIONH 1 2 3 4 5 6 图元 竖梃'],
    ['mullionh -1 +2 3.5 4 0.5 0.25 As-Built', 'MULLIONH -1 +2 3.5 4 0.5 0.25 As-Built'],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
  }
});

test('round-36 horizontal mullion is suggested by its prefixes and marked supported', () => {
  for (const query of ['MULLIONH', 'MULLION', 'MULLIO', 'MULLI', 'MULL', 'MUL']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'MULLIONH');
    assert.ok(row, `MULLIONH is suggested for ${query}`);
    assert.equal(row.supported, true, `MULLIONH is supported for ${query}`);
  }
});

test('the five round-36 keys and the updated hint exist in both catalogs with the exact copy', async () => {
  assert.equal(Object.keys(NEW_KEYS).length, 5, 'the round adds exactly five new keys');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, 11516, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11516, 'en key count');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'catalogs stay in step');
  assert.equal(zh['bim.mullion.hint'], HINT.zh, 'zh-CN updated hint');
  assert.equal(en['bim.mullion.hint'], HINT.en, 'en updated hint');
  const product = /revit|autocad|autodesk|solidworks|sketchup|archicad|yacr/i;
  const dev = /尚未实现|未实现|未建模|未接线|宿主|本构建|本宿主|本版本|待定|占位|\bpending\b|not implemented|not modeled|not modelled|not wired|\bhost\b|\bADR\b|this build|this host|placeholder/i;
  for (const [key, copy] of Object.entries({ ...NEW_KEYS, 'bim.mullion.hint': HINT })) {
    assert.equal(zh[key], copy.zh, `zh-CN ${key}`);
    assert.equal(en[key], copy.en, `en ${key}`);
    assert.doesNotMatch(copy.zh, product, `zh-CN ${key} names no product`);
    assert.doesNotMatch(copy.en, product, `en ${key} names no product`);
    assert.doesNotMatch(copy.zh, dev, `zh-CN ${key} uses no development wording`);
    assert.doesNotMatch(copy.en, dev, `en ${key} uses no development wording`);
  }
});

test('the mullion panel exposes the orientation select and the new copy keys', async () => {
  const panel = await readModule('domains/bim/BimMullionTools.tsx');
  const model = await readModule('domains/bim/mullion-tools-model.ts');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.ok(panel.includes('bim-mullion__orientation'), 'the orientation select class');
  assert.ok(panel.includes('<select'), 'the orientation select element');
  assert.match(panel, /<option value="vertical">\{t\('bim\.mullion\.vertical'\)\}<\/option>/);
  assert.match(panel, /<option value="horizontal">\{t\('bim\.mullion\.horizontal'\)\}<\/option>/);
  for (const key of [
    'bim.mullion.hint',
    'bim.mullion.orientation',
    'bim.mullion.vertical',
    'bim.mullion.horizontal',
    'bim.mullion.length',
    'bim.mullion.x',
    'bim.mullion.y',
    'bim.mullion.z',
    'bim.mullion.height',
    'bim.mullion.width',
    'bim.mullion.depth',
    'bim.mullion.name',
    'bim.mullion.create',
    'bim.mullion.invalid',
  ]) {
    assert.ok(
      panel.includes(key) || model.includes(key),
      `the mullion panel or model references ${key}`,
    );
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is not empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is not empty`);
  }
  assert.ok(
    model.includes("orientation === 'horizontal'"),
    'the model maps orientation to its dimension set',
  );
});

test('the Massing mullion row and tray entry are unchanged by the orientation switch', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const tray = BIM_TRAY.filter(entry => entry.id === 'bim.mullion');
  assert.equal(tray.length, 1, 'bim.mullion tray panel appears once');
  assert.equal(tray[0].titleKey, 'bim.mullion.title');
  assert.equal(typeof zh['bim.mullion.title'], 'string');
  assert.equal(typeof en['bim.mullion.title'], 'string');
  const tab = BIM_RIBBON_TABS.find(entry => entry.id === 'bim.massing');
  assert.ok(tab, 'bim.massing tab');
  const face = tab.panels.find(entry => entry.id === 'bim.model_by_face');
  assert.ok(face, 'bim.model_by_face panel');
  const row = face.items.find(item => item.id === 'bim.mullion');
  assert.ok(row, 'the Massing Model by Face panel carries the mullion row');
  assert.equal(row.labelKey, 'bim.mullion.title');
  assert.equal(row.icon, 'bimCurtainByFace');
  assert.equal(face.items.some(item => item.id === 'MULLIONH'), false, 'no second Massing row');
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  ) as { tray: string[]; pendingTools: string[] };
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
  assert.ok(fixture.tray.includes('bim.mullion'), 'fixture tray keeps the mullion panel');
});
