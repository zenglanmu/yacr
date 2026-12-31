// Round-31 BIM registry contracts: `MULLION <x> <y> <z> <height> <width>
// <depth> [name...]` is a host-admitted, catalogued, BIM-owned, Work-only
// command covered by the local six-decimal-plus-optional-name grammar and keeps
// the typed case and inner spaces of the name. The mullion panel, tray entry
// and Massing ribbon row reference the eleven new copy keys, and the fixture
// keeps no pending tool.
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
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { offeredPanels } from '../src/ribbon/ribbon-model.ts';
import {
  bimTabRibbonMetrics,
  panelsWidth,
} from './helpers-bim-ribbon.ts';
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

const ROW = { id: 'MULLION', labelKey: 'bim.mullion.title', icon: 'bimCurtainByFace' } as const;

const NEW_KEYS = {
  'bim.mullion.title': { zh: '竖梃', en: 'Mullion' },
  'bim.mullion.hint': {
    zh: '输入位置与截面尺寸以创建竖直或水平竖梃。',
    en: 'Enter the position and section size to create a vertical or horizontal mullion.',
  },
  'bim.mullion.x': { zh: 'X', en: 'X' },
  'bim.mullion.y': { zh: 'Y', en: 'Y' },
  'bim.mullion.z': { zh: 'Z', en: 'Z' },
  'bim.mullion.height': { zh: '高度', en: 'Height' },
  'bim.mullion.width': { zh: '宽度', en: 'Width' },
  'bim.mullion.depth': { zh: '深度', en: 'Depth' },
  'bim.mullion.name': { zh: '名称（可选）', en: 'Name (optional)' },
  'bim.mullion.create': { zh: '创建竖梃', en: 'Create Mullion' },
  'bim.mullion.invalid': {
    zh: '请输入有效的竖梃坐标、尺寸与名称。',
    en: 'Enter valid mullion coordinates, sizes and name.',
  },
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

test('round-31 command is host-admitted, catalogued, BIM-owned and in the argument tables', async () => {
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
    ARGUMENT_COMMANDS.MULLION.requiresArgument,
    true,
    'MULLION requires an argument',
  );
  assert.equal(Object.keys(ARGUMENT_COMMANDS).length, 432, 'the argument table now has 432 entries');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-4), 'MULLION');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-3), 'MULLIONH');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-5), 'ASSEMBLYRENAME');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-6), 'ASSEMBLYLIST');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-7), 'ASSEMBLYDELETE');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-8), 'ASSEMBLY');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-9), 'PROJECTINFO');
  const icons = await readModule('icons.tsx');
  assert.ok(icons.includes('bimCurtainByFace:'), 'bimCurtainByFace is an existing colored icon');
});

test('round-31 grammar matches the six-decimal plus optional-name rules', () => {
  const parse = ARCHITECTURE_ARGUMENT_COMMANDS.MULLION.parse;
  for (const argument of ACCEPTED) {
    assert.equal(parse(argument), true, JSON.stringify(argument));
  }
  for (const argument of REFUSED) {
    assert.equal(parse(argument), false, JSON.stringify(argument));
  }
});

test('round-31 typed lines are admitted in the BIM domain only', () => {
  for (const typed of [
    'MULLION 1 2 3 4 5 6',
    'mullion -1 +2 3.5 4 0.5 0.25',
    'MULLION 1 2 3 4 5 6 Post A',
    'MULLION 1 2 3 4 5 6 图元 竖梃',
    `MULLION 1 2 3 4 5 6 ${'A'.repeat(64)}`,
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
    'MULLION',
    'MULLION   ',
    'MULLION 1 2 3 4 5',
    'MULLION bad 2 3 4 5 6',
    'MULLION 1 2 3 4 5 1e3',
    'MULLION 1 2 3 4 5 6 A\tB',
    'MULLION 1 2 3 4 5 6 A\u0000B',
    `MULLION 1 2 3 4 5 6 ${'A'.repeat(65)}`,
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
});

test('MULLION keeps the typed case and inner spaces of the optional name', () => {
  for (const [typed, expected] of [
    ['mullion 1 2 3 4 5 6', 'MULLION 1 2 3 4 5 6'],
    ['MULLION 1 2 3 4 5 6 Post A', 'MULLION 1 2 3 4 5 6 Post A'],
    ['mullion 1 2 3 4 5 6  Corner   Post', 'MULLION 1 2 3 4 5 6  Corner   Post'],
    ['mullion 1 2 3 4 5 6 图元 竖梃', 'MULLION 1 2 3 4 5 6 图元 竖梃'],
    ['mullion -1 +2 3.5 4 0.5 0.25 As-Built', 'MULLION -1 +2 3.5 4 0.5 0.25 As-Built'],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
  }
});

test('round-31 command is suggested by the MUL prefix and marked supported', () => {
  for (const query of ['MULLION', 'MULLIO', 'MULLI', 'MULL', 'MUL']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'MULLION');
    assert.ok(row, `MULLION is suggested for ${query}`);
    assert.equal(row.supported, true, `MULLION is supported for ${query}`);
  }
});

test('the eleven round-31 keys exist in both catalogs with the exact contracted copy', async () => {
  assert.equal(Object.keys(NEW_KEYS).length, 11, 'the round adds exactly eleven new keys');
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

test('the mullion panel, tray and Massing row reference copy keys that resolve', async () => {
  const panel = await readModule('domains/bim/BimMullionTools.tsx');
  const model = await readModule('domains/bim/mullion-tools-model.ts');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of [
    'bim.mullion.hint',
    'bim.mullion.x',
    'bim.mullion.y',
    'bim.mullion.z',
    'bim.mullion.orientation',
    'bim.mullion.vertical',
    'bim.mullion.horizontal',
    'bim.mullion.height',
    'bim.mullion.width',
    'bim.mullion.length',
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
  assert.equal(typeof zh[row.labelKey], 'string');
  assert.equal(typeof en[row.labelKey], 'string');
  // The fixture keeps no pending tool and follows the tray order.
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  ) as { tray: string[]; pendingTools: string[] };
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
  assert.ok(fixture.tray.includes('bim.mullion'), 'fixture tray keeps the mullion panel');
});

test('the Massing tab width includes the mullion and curtain-grid rows', async () => {
  const tab = BIM_RIBBON_TABS.find(entry => entry.id === 'bim.massing');
  assert.ok(tab);
  const panels = offeredPanels(tab.panels, true);
  const metrics = await bimTabRibbonMetrics('bim.massing');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
    const { total } = panelsWidth(panels, catalog, metrics);
    const expected = locale === 'zh-CN' ? 783.5 : 798.0;
    assert.ok(
      Math.abs(total - expected) <= 0.05,
      `${locale} Massing width moved: ${total}px (expected ${expected}px)`,
    );
    assert.ok(total <= 1920, `${locale} Massing tab needs ${total}px at 1920`);
    assert.ok(1920 - total >= 100, `${locale} Massing tab keeps ${1920 - total}px of margin`);
  }
});
