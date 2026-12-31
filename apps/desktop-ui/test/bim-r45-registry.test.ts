// Round-45/47 BIM registry contracts: `CURTAINGRID <x> <y> <z> <width> <height>
// <spacing> <mullion> <depth> [PANEL <thickness>]` is a host-admitted,
// catalogued, BIM-owned, Work-only curtain-wall grid of mullion solids with
// eight signed decimals plus an optional positive panel thickness and no name.
// The curtain-grid panel exposes the nine contracted fields (eight required
// values plus the optional panel thickness, reusing the shared mullion labels
// and the new spacing/panel labels), the Massing Model by Face panel carries
// its fifth row, and the fixture keeps no pending tool.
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
import { CURTAIN_GRID_FIELDS } from '../src/domains/bim/curtaingrid-tools-model.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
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
  id: 'CURTAINGRID',
  labelKey: 'bim.curtaingrid.title',
  icon: 'bimCurtainByFace',
} as const;

const NEW_KEYS = {
  'bim.curtaingrid.title': { zh: '幕墙网格', en: 'Curtain Grid' },
  'bim.curtaingrid.hint': {
    zh: '输入网格原点、范围、间距与竖梃尺寸以创建幕墙网格；可选嵌板厚度填充网格。',
    en: 'Enter the grid origin, extents, spacing and mullion size to create a curtain grid; an optional panel thickness fills the grid.',
  },
  'bim.curtaingrid.spacing': { zh: '间距', en: 'Spacing' },
  'bim.curtaingrid.create': { zh: '创建幕墙网格', en: 'Create Curtain Grid' },
  'bim.curtaingrid.invalid': {
    zh: '请输入有效的幕墙网格原点、尺寸、间距与竖梃。',
    en: 'Enter valid curtain grid origin, sizes, spacing and mullion.',
  },
  'bim.curtaingrid.panel': { zh: '嵌板厚度', en: 'Panel Thickness' },
} as const;

const ACCEPTED = [
  '1 2 3 4 5 6 7 8',
  '0 0 0 0.1 0.1 0.1 0.05 0.1',
  '-1 +2 3.5 4 5 6 0.5 0.25',
  '0001.50 -0 +0.25 1 2 3 4 5',
  '1000000 -1000000 0 1000000 1000000 1000000 1000000 1000000',
  '  1   2  3   4  5   6  7   8   ',
  '1 2 3 4 5 6 7 8 PANEL 0.05',
  '1 2 3 4 5 6 7 8 panel 12',
  '1 2 3 4 5 6 7 8 Panel 0.025',
  '-1 +2 3.5 4 5 6 0.5 0.25 PANEL +0.05',
  '  1   2  3   4  5   6  7   8   PANEL   0.05  ',
] as const;

const REFUSED = [
  '',
  '   ',
  '1',
  '1 2 3 4 5 6 7',
  '1 2 3 4 5 6 7 8 9',
  '1 2 3 4 5 6 7 8 Post',
  'bad 2 3 4 5 6 7 8',
  '1 bad 3 4 5 6 7 8',
  '1 2 bad 4 5 6 7 8',
  '1 2 3 bad 5 6 7 8',
  '1 2 3 4 bad 6 7 8',
  '1 2 3 4 5 bad 7 8',
  '1 2 3 4 5 6 bad 8',
  '1 2 3 4 5 6 7 bad',
  '1e3 2 3 4 5 6 7 8',
  '1 2 3 4 5 6 7 1E3',
  '.5 2 3 4 5 6 7 8',
  '5. 2 3 4 5 6 7 8',
  'NaN 2 3 4 5 6 7 8',
  'Infinity 2 3 4 5 6 7 8',
  '1,5 2 3 4 5 6 7 8',
  '--1 2 3 4 5 6 7 8',
  '1\u0000 2 3 4 5 6 7 8',
  '1 2 3 4 5 6 7 8\u0007',
  `${'9'.repeat(400)} 2 3 4 5 6 7 8`,
  '1 2 3 4 5 6 7 8 PANEL',
  '1 2 3 4 5 6 7 8 PANEL 0',
  '1 2 3 4 5 6 7 8 PANEL -1',
  '1 2 3 4 5 6 7 8 PANEL 0.05 0.1',
  '1 2 3 4 5 6 7 8 PANEL 0.05 PANEL 0.1',
  '1 2 3 4 5 6 7 8 PANEL PANEL',
  '1 2 3 4 5 6 7 8 PANEL x',
  '1 2 3 4 5 6 7 8 PANEL 1e3',
  '1 2 3 4 5 6 7 8 PANEL .5',
  '1 2 3 4 5 6 7 8 PANEL 5.',
  '1 2 3 4 5 6 7 8 PANEL NaN',
  '1 2 3 4 5 6 7 8 PANEL Infinity',
  '1 2 3 4 5 6 7 8 BANEL 0.05',
  '1 2 3 4 5 6 7 8 9 PANEL',
  '1 2 3 4 5 6 7 8 PANEL 0.05\u0000',
] as const;

test('round-45 curtain grid is host-admitted, catalogued, BIM-owned and in the argument tables', async () => {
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
  assert.equal(ARGUMENT_COMMANDS.CURTAINGRID.requiresArgument, true, 'CURTAINGRID requires an argument');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).length, 427, 'the argument table now has 427 entries');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-1), 'CURTAINGRID');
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

test('round-45 grammar takes eight signed decimals plus an optional PANEL thickness', () => {
  const parse = ARCHITECTURE_ARGUMENT_COMMANDS.CURTAINGRID.parse;
  for (const argument of ACCEPTED) {
    assert.equal(parse(argument), true, JSON.stringify(argument));
  }
  for (const argument of REFUSED) {
    assert.equal(parse(argument), false, JSON.stringify(argument));
  }
  // Negative/positive sign shapes and the host extent bounds are local-shape
  // legal; the host owns the coordinate/size refusals.
  for (const argument of [
    '-1 -2 -3 -4 -5 -6 -7 -8',
    '+1 +2 +3 +4 +5 +6 +7 +8',
    '-0 +0 0 0.0001 1000000 0.5 0.05 0.1',
  ]) {
    assert.equal(parse(argument), true, argument);
  }
  // The panel keyword is ASCII case-insensitive and the thickness is a plain
  // finite positive decimal (an explicit `+` sign is legal); zero, negative
  // and malformed shapes are refused locally.
  for (const argument of [
    '1 2 3 4 5 6 7 8 PANEL 1',
    '1 2 3 4 5 6 7 8 panel 0.5',
    '1 2 3 4 5 6 7 8 PaNeL 1000000',
    '1 2 3 4 5 6 7 8 PANEL +0.05',
    '1 2 3 4 5 6 7 8 PANEL 0.0001',
  ]) {
    assert.equal(parse(argument), true, argument);
  }
  for (const argument of [
    '1 2 3 4 5 6 7 8 PANEL 0',
    '1 2 3 4 5 6 7 8 PANEL -0.05',
    '1 2 3 4 5 6 7 8 PANEL +0',
    '1 2 3 4 5 6 7 8 PANEL',
    '1 2 3 4 5 6 7 8 PANEL 0.05 extra',
    '1 2 3 4 5 6 7 8 PANEL 0.05 PANEL 0.1',
    '1 2 3 4 5 6 7 8 PANEL x',
    '1 2 3 4 5 6 7 8 BANEL 0.05',
  ]) {
    assert.equal(parse(argument), false, argument);
  }
});

test('CURTAINGRID is admitted in BIM only and refused in other domains', () => {
  for (const typed of [
    'CURTAINGRID 1 2 3 4 5 6 7 8',
    'curtaingrid -1 +2 3.5 4 5 6 0.5 0.25',
    'CURTAINGRID 0 0 0 0.1 0.1 0.1 0.05 0.1',
    'CURTAINGRID 1000000 -1000000 0 1000000 1000000 1000000 1000000 1000000',
    '  curtaingrid   1 2 3 4 5 6 7 8  ',
    'CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0.05',
    'curtaingrid 1 2 3 4 5 6 7 8 panel 12',
    'CurtainGrid 1 2 3 4 5 6 7 8 Panel 0.025',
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
    'CURTAINGRID',
    'CURTAINGRID   ',
    'CURTAINGRID 1 2 3 4 5 6 7',
    'CURTAINGRID 1 2 3 4 5 6 7 8 9',
    'CURTAINGRID 1 2 3 4 5 6 7 8 Post',
    'CURTAINGRID bad 2 3 4 5 6 7 8',
    'CURTAINGRID 1 2 3 4 5 6 7 1e3',
    'CURTAINGRID 1 2 3 4 5 6 7 8\u0000',
    'CURTAINGRID 1 2 3 4 5 6 7 8 PANEL',
    'CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0',
    'CURTAINGRID 1 2 3 4 5 6 7 8 PANEL -0.05',
    'CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0.05 0.1',
    'CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0.05 PANEL 0.1',
    'CURTAINGRID 1 2 3 4 5 6 7 8 BANEL 0.05',
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
});

test('CURTAINGRID keeps the typed numeric tail and upper-cases the selector', () => {
  for (const [typed, expected] of [
    ['curtaingrid 1 2 3 4 5 6 7 8', 'CURTAINGRID 1 2 3 4 5 6 7 8'],
    ['CurtainGrid -1 +2 3.5 4 5 6 0.05 0.1', 'CURTAINGRID -1 +2 3.5 4 5 6 0.05 0.1'],
    ['curtaingrid   1   2  3   4  5   6  7   8', 'CURTAINGRID   1   2  3   4  5   6  7   8'],
    ['  curtaingrid 1 2 3 4 5 6 7 8  ', 'CURTAINGRID 1 2 3 4 5 6 7 8'],
    [
      'curtaingrid 1 2 3 4 5 6 7 8 panel 0.05',
      'CURTAINGRID 1 2 3 4 5 6 7 8 panel 0.05',
    ],
    [
      'CurtainGrid 1 2 3 4 5 6 7 8 PANEL 0.05',
      'CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0.05',
    ],
    [
      'curtaingrid  1  2  3  4  5  6  7  8  PaNeL  0.05 ',
      'CURTAINGRID  1  2  3  4  5  6  7  8  PaNeL  0.05',
    ],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
  }
  assert.equal(
    splitCommandText('curtaingrid 1 2 3 4 5 6 7 8').name,
    'CURTAINGRID',
    'the split name is canonical',
  );
});

test('CURTAINGRID is suggested by the CUR/CURTAIN prefixes and marked supported', () => {
  for (const query of ['CURTAINGRID', 'CURTAINGRI', 'CURTAING', 'CURTAIN', 'CURT', 'CUR']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'CURTAINGRID');
    assert.ok(row, `CURTAINGRID is suggested for ${query}`);
    assert.equal(row.supported, true, `CURTAINGRID is supported for ${query}`);
  }
});

test('the five round-45 keys plus the round-47 panel key exist with exact copy and count 11517', async () => {
  assert.equal(Object.keys(NEW_KEYS).length, 6, 'the round adds exactly six keys in total');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, 11517, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11517, 'en key count');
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

test('the curtain grid panel exposes the nine fields, reuses mullion labels and references the new keys', async () => {
  assert.equal(CURTAIN_GRID_FIELDS.length, 9);
  assert.deepEqual(
    CURTAIN_GRID_FIELDS.map(field => field.key),
    ['x', 'y', 'z', 'width', 'height', 'spacing', 'mullion', 'depth', 'panel'],
  );
  assert.deepEqual(
    CURTAIN_GRID_FIELDS.map(field => field.labelKey),
    [
      'bim.mullion.x',
      'bim.mullion.y',
      'bim.mullion.z',
      'bim.mullion.width',
      'bim.mullion.height',
      'bim.curtaingrid.spacing',
      'bim.mullion.title',
      'bim.mullion.depth',
      'bim.curtaingrid.panel',
    ],
  );
  assert.deepEqual(
    CURTAIN_GRID_FIELDS.map(field => field.kind),
    [
      'coordinate',
      'coordinate',
      'coordinate',
      'positive-length',
      'positive-length',
      'positive-length',
      'positive-length',
      'positive-length',
      'positive-length',
    ],
  );
  assert.deepEqual(
    CURTAIN_GRID_FIELDS.map(field => field.optional),
    [false, false, false, false, false, false, false, false, true],
    'only the panel thickness is optional',
  );
  const panel = await readModule('domains/bim/BimCurtainGridTools.tsx');
  assert.ok(panel.includes('bim-curtaingrid'), 'the root class');
  assert.match(panel, /t\('bim\.curtaingrid\.hint'\)/);
  assert.match(panel, /t\('bim\.curtaingrid\.create'\)/);
  assert.match(panel, /t\('bim\.curtaingrid\.invalid'\)/);
  const model = await readModule('domains/bim/curtaingrid-tools-model.ts');
  assert.ok(model.includes("'bim.curtaingrid.spacing'"), 'the new spacing label');
  assert.ok(model.includes("'bim.curtaingrid.invalid'"), 'the new invalid message key');
  assert.ok(model.includes("'bim.curtaingrid.panel'"), 'the new panel label');
  for (const key of [
    'bim.mullion.x',
    'bim.mullion.y',
    'bim.mullion.z',
    'bim.mullion.width',
    'bim.mullion.height',
    'bim.mullion.title',
    'bim.mullion.depth',
  ]) {
    assert.ok(model.includes(`'${key}'`), `model reuses ${key}`);
  }
});

test('the Massing curtain grid row appends as the fifth Model by Face item and focuses its tray panel', async () => {
  const tab = BIM_RIBBON_TABS.find(entry => entry.id === 'bim.massing');
  assert.ok(tab, 'bim.massing tab');
  const panel = tab.panels.find(entry => entry.id === 'bim.model_by_face');
  assert.ok(panel, 'bim.model_by_face panel');
  assert.deepEqual(
    panel.items.map(item => item.id),
    ['bim.wall_by_face', 'bim.roof_by_face', 'bim.curtain_by_face', 'bim.mullion', 'bim.curtaingrid'],
    'the Model by Face panel carries five rows',
  );
  const row = panel.items[4];
  assert.equal(row.labelKey, 'bim.curtaingrid.title');
  assert.equal(row.icon, 'bimCurtainByFace');
  assert.equal(row.action, SHELL_ACTIONS.curtainGrid);
  assert.equal(row.command, undefined, 'the row opens a panel, not a bare command');
  assert.equal(SHELL_ACTIONS.curtainGrid, 'curtainGrid');
  assert.equal(typeof PANEL_ACTIONS.curtainGrid, 'function');
  assert.equal(PANEL_ACTIONS[SHELL_ACTIONS.curtainGrid], PANEL_ACTIONS.curtainGrid);
  resetDomainStore();
  try {
    PANEL_ACTIONS[SHELL_ACTIONS.curtainGrid]();
    const snapshot = domainStoreSnapshot();
    assert.equal(snapshot.focusedPanel, 'bim.curtaingrid');
    assert.equal(snapshot.trayHidden, false);
  } finally {
    resetDomainStore();
  }
  const matches = BIM_TRAY.filter(entry => entry.id === 'bim.curtaingrid');
  assert.equal(matches.length, 1, 'bim.curtaingrid tray panel appears once');
  assert.equal(matches[0].kind, 'bimCurtainGrid');
  assert.equal(matches[0].titleKey, 'bim.curtaingrid.title');
  const ids = BIM_TRAY.map(entry => entry.id);
  assert.equal(ids.indexOf('bim.curtaingrid'), ids.indexOf('bim.mullion') + 1);
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  );
  assert.deepEqual(fixture.tray, ids, 'fixture tray follows BIM_TRAY');
  assert.ok(fixture.tray.includes('bim.curtaingrid'));
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
});
