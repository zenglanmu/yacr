// Round-45/47/48/49/50 BIM registry contracts: `CURTAINGRID <x> <y> <z>
// <width> <height> <spacing> <mullion> <depth> [PANEL <thickness>]
// [XPOS <x>...] [ZPOS <z>...] [MATERIAL <material...>] [NAME <name...>]` is a
// host-admitted, catalogued, BIM-owned, Work-only curtain-wall grid of mullion
// solids with eight signed decimals plus an optional positive panel
// thickness, optional custom grid-line position groups, an optional material
// and an optional group name. The curtain-grid panel exposes the thirteen
// contracted fields (the eight required values, the optional panel thickness,
// the two optional position groups, the optional material and the optional
// group name, reusing the shared mullion labels and the
// spacing/panel/xpos/zpos/material/name labels), the Massing Model by Face
// panel carries its fifth row, and the fixture keeps no pending tool.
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
    zh: '输入网格原点、范围、间距与竖梃尺寸以创建幕墙网格；可选嵌板厚度填充网格（可指定嵌板材料），X/Z 偏移可用空格或逗号分列自定义网格线，组名称标记整组。',
    en: 'Enter the grid origin, extents, spacing and mullion size to create a curtain grid; an optional panel thickness fills the grid (with an optional panel material), X/Z positions may list custom grid lines separated by spaces or commas, and a group name labels the whole grid.',
  },
  'bim.curtaingrid.spacing': { zh: '间距', en: 'Spacing' },
  'bim.curtaingrid.create': { zh: '创建幕墙网格', en: 'Create Curtain Grid' },
  'bim.curtaingrid.invalid': {
    zh: '请输入有效的幕墙网格原点、尺寸、间距与竖梃。',
    en: 'Enter valid curtain grid origin, sizes, spacing and mullion.',
  },
  'bim.curtaingrid.panel': { zh: '嵌板厚度', en: 'Panel Thickness' },
  'bim.curtaingrid.xpos': { zh: '网格线 X 偏移', en: 'X Grid Positions' },
  'bim.curtaingrid.zpos': { zh: '网格线 Z 偏移', en: 'Z Grid Positions' },
  'bim.curtaingrid.material': { zh: '嵌板材料（可选）', en: 'Panel Material (optional)' },
  'bim.curtaingrid.name': { zh: '组名称（可选）', en: 'Group Name (optional)' },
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
  '1 2 3 4 5 6 7 8 XPOS 1 2 3',
  '1 2 3 4 5 6 7 8 xpos 0 -1 2.5',
  '1 2 3 4 5 6 7 8 ZPOS 3.5',
  '1 2 3 4 5 6 7 8 XPOS 1 2 ZPOS 3 4',
  '1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 3',
  '-1 +2 3.5 4 5 6 0.5 0.25 PANEL 0.05 xpos +1 -2 zpos +3 -4',
  '1 2 3 4 5 6 7 8 NAME Lobby',
  '1 2 3 4 5 6 7 8 name Lobby West',
  '1 2 3 4 5 6 7 8 PANEL 0.05 NAME Lobby',
  '1 2 3 4 5 6 7 8 XPOS 1 2 ZPOS 3 NAME Lobby',
  '1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 NAME Lobby West',
  '1 2 3 4 5 6 7 8 NAME PANEL XPOS ZPOS NAME',
  '  1   2  3   4  5   6  7   8   NAME   Lobby   West  ',
  '1 2 3 4 5 6 7 8 MATERIAL Glass',
  '1 2 3 4 5 6 7 8 material Tempered Glass',
  '1 2 3 4 5 6 7 8 Material Glass',
  '1 2 3 4 5 6 7 8 MATERIAL PANEL XPOS ZPOS MATERIAL',
  '1 2 3 4 5 6 7 8 MATERIAL Glass NAME Corner',
  '1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 MATERIAL Glass NAME Lobby West',
  '1 2 3 4 5 6 7 8 XPOS 1 MATERIAL Glass',
  '  1   2  3   4  5   6  7   8   MATERIAL   Tempered    Glass  ',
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
  '1 2 3 4 5 6 7 8 XPOS',
  '1 2 3 4 5 6 7 8 ZPOS',
  '1 2 3 4 5 6 7 8 PANEL 0.05 XPOS',
  '1 2 3 4 5 6 7 8 PANEL 0.05 ZPOS',
  '1 2 3 4 5 6 7 8 XPOS ZPOS 1',
  '1 2 3 4 5 6 7 8 XPOS XPOS 1',
  '1 2 3 4 5 6 7 8 ZPOS ZPOS 1',
  '1 2 3 4 5 6 7 8 ZPOS XPOS 1',
  '1 2 3 4 5 6 7 8 XPOS 1 XPOS 2',
  '1 2 3 4 5 6 7 8 ZPOS 1 ZPOS 2',
  '1 2 3 4 5 6 7 8 XPOS 1 PANEL 0.05',
  '1 2 3 4 5 6 7 8 ZPOS 1 PANEL 0.05',
  '1 2 3 4 5 6 7 8 XPOS 1 ZPOS 2 XPOS 3',
  '1 2 3 4 5 6 7 8 XPOS 1 ZPOS 2 PANEL 0.05',
  '1 2 3 4 5 6 7 8 FOO 1',
  '1 2 3 4 5 6 7 8 XPOS 1 FOO 2',
  '1 2 3 4 5 6 7 8 XPOS x',
  '1 2 3 4 5 6 7 8 XPOS 1 x',
  '1 2 3 4 5 6 7 8 XPOS 1e3',
  '1 2 3 4 5 6 7 8 XPOS .5',
  '1 2 3 4 5 6 7 8 XPOS 5.',
  '1 2 3 4 5 6 7 8 XPOS NaN',
  '1 2 3 4 5 6 7 8 XPOS Infinity',
  '1 2 3 4 5 6 7 8 XPOS 1,2',
  '1 2 3 4 5 6 7 8 ZPOS 1 bad',
  '1 2 3 4 5 6 7 8 XPOS 1\u0000',
  '1 2 3 4 5 6 7 8 ZPOS 1\u0007',
  '1 2 3 4 5 6 7 8 NAME',
  '1 2 3 4 5 6 7 8 NAME   ',
  '1 2 3 4 5 6 7 8 PANEL 0.05 NAME',
  '1 2 3 4 5 6 7 8 XPOS 1 NAME',
  '1 2 3 4 5 6 7 8 ZPOS 1 NAME',
  '1 2 3 4 5 6 7 8 XPOS NAME Lobby',
  '1 2 3 4 5 6 7 8 ZPOS NAME Lobby',
  '1 2 3 4 5 6 7 8 NAME Lobby\u0000',
  '1 2 3 4 5 6 7 8 NAME Lobby\u0007',
  `1 2 3 4 5 6 7 8 NAME ${'x'.repeat(65)}`,
  '1 2 3 4 5 6 7 8 MATERIAL',
  '1 2 3 4 5 6 7 8 MATERIAL NAME Corner',
  '1 2 3 4 5 6 7 8 MATERIAL NAME',
  '1 2 3 4 5 6 7 8 MATERIAL Glass NAME',
  '1 2 3 4 5 6 7 8 MATERIAL Glass\u0000',
  '1 2 3 4 5 6 7 8 MATERIAL Glass\u0007',
  `1 2 3 4 5 6 7 8 MATERIAL ${'x'.repeat(65)}`,
  '1 2 3 4 5 6 7 8 XPOS MATERIAL Glass',
  '1 2 3 4 5 6 7 8 PANEL 0.05 PANEL 0.1 MATERIAL Glass',
  '1 2 3 4 5 6 7 8 XPOS 1 XPOS 2 MATERIAL Glass',
  '1 2 3 4 5 6 7 8 ZPOS 1 XPOS 2 MATERIAL Glass',
  '1 2 3 4 5 6 7 8 XPOS 1 PANEL 0.05 MATERIAL Glass',
  '1 2 3 4 5 6 7 8 FOO 1 MATERIAL Glass',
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
  assert.equal(Object.keys(ARGUMENT_COMMANDS).length, 432, 'the argument table now has 432 entries');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-1), 'ASSEMBLYVIEW');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-2), 'CURTAINGRID');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-3), 'MULLIONH');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-4), 'MULLION');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-5), 'ASSEMBLYRENAME');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-6), 'ASSEMBLYLIST');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-7), 'ASSEMBLYDELETE');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-8), 'ASSEMBLY');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-9), 'PROJECTINFO');
  const icons = await readModule('icons.tsx');
  assert.ok(icons.includes('bimCurtainByFace:'), 'bimCurtainByFace is an existing colored icon');
});

test('round-45 grammar takes eight signed decimals plus optional PANEL, XPOS, ZPOS, MATERIAL and NAME tails', () => {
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
  // XPOS/ZPOS keywords are ASCII case-insensitive and each group needs at
  // least one signed decimal position; zero and negative positions keep their
  // shape locally (the panel model and host own the range/order/count checks).
  for (const argument of [
    '1 2 3 4 5 6 7 8 XPOS 1',
    '1 2 3 4 5 6 7 8 xpos 0 -1 +2.5',
    '1 2 3 4 5 6 7 8 ZPOS 3.5',
    '1 2 3 4 5 6 7 8 zpos -3 0',
    '1 2 3 4 5 6 7 8 XPOS 1 2 ZPOS 3 4',
    '1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 3',
    '1 2 3 4 5 6 7 8 panel 1 xpos 2 zpos 3',
    '  1   2  3   4  5   6  7   8   XPOS   1   2   ZPOS   3  ',
  ]) {
    assert.equal(parse(argument), true, argument);
  }
  for (const argument of [
    '1 2 3 4 5 6 7 8 XPOS',
    '1 2 3 4 5 6 7 8 ZPOS',
    '1 2 3 4 5 6 7 8 XPOS ZPOS 1',
    '1 2 3 4 5 6 7 8 XPOS XPOS 1',
    '1 2 3 4 5 6 7 8 ZPOS ZPOS 1',
    '1 2 3 4 5 6 7 8 ZPOS XPOS 1',
    '1 2 3 4 5 6 7 8 XPOS 1 PANEL 0.05',
    '1 2 3 4 5 6 7 8 XPOS 1 ZPOS 2 PANEL 0.05',
    '1 2 3 4 5 6 7 8 XPOS 1 ZPOS 2 XPOS 3',
    '1 2 3 4 5 6 7 8 XPOS x',
    '1 2 3 4 5 6 7 8 ZPOS 1 bad',
    '1 2 3 4 5 6 7 8 FOO 1',
  ]) {
    assert.equal(parse(argument), false, argument);
  }
  // NAME is the last keyword, ASCII case-insensitive, and the remaining
  // tokens join into a 1..=64-code-point name; tokens that look like keywords
  // after NAME stay name text.
  for (const argument of [
    '1 2 3 4 5 6 7 8 NAME Lobby',
    '1 2 3 4 5 6 7 8 name Lobby West',
    '1 2 3 4 5 6 7 8 Name Group 2',
    '1 2 3 4 5 6 7 8 nAmE Lobby',
    '1 2 3 4 5 6 7 8 PANEL 0.05 NAME Lobby',
    '1 2 3 4 5 6 7 8 XPOS 1 2 ZPOS 3 NAME Lobby',
    '1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 NAME Lobby West',
    '1 2 3 4 5 6 7 8 NAME PANEL XPOS ZPOS NAME',
    '1 2 3 4 5 6 7 8 NAME Suite 101 XPOS 2',
    `1 2 3 4 5 6 7 8 NAME ${'x'.repeat(64)}`,
    '  1   2  3   4  5   6  7   8   NAME   Lobby   West  ',
  ]) {
    assert.equal(parse(argument), true, argument);
  }
  for (const argument of [
    '1 2 3 4 5 6 7 8 NAME',
    '1 2 3 4 5 6 7 8 NAME   ',
    '1 2 3 4 5 6 7 8 PANEL 0.05 NAME',
    '1 2 3 4 5 6 7 8 XPOS 1 NAME',
    '1 2 3 4 5 6 7 8 ZPOS 1 NAME',
    '1 2 3 4 5 6 7 8 XPOS NAME Lobby',
    '1 2 3 4 5 6 7 8 ZPOS NAME Lobby',
    '1 2 3 4 5 6 7 8 NAME Lobby\u0000',
    '1 2 3 4 5 6 7 8 NAME Lobby\u0007',
    `1 2 3 4 5 6 7 8 NAME ${'x'.repeat(65)}`,
  ]) {
    assert.equal(parse(argument), false, argument);
  }
  // MATERIAL collects tokens until a standalone NAME or the end (at least
  // one token); keyword-looking tokens stay material text, and a standalone
  // NAME ends the material run and starts the group name.
  for (const argument of [
    '1 2 3 4 5 6 7 8 MATERIAL Glass',
    '1 2 3 4 5 6 7 8 material Tempered Glass',
    '1 2 3 4 5 6 7 8 Material Glass',
    '1 2 3 4 5 6 7 8 MATERIAL PANEL XPOS ZPOS MATERIAL',
    '1 2 3 4 5 6 7 8 MATERIAL Glass PANEL 0.05',
    '1 2 3 4 5 6 7 8 MATERIAL Glass NAME Corner',
    '1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 MATERIAL Glass NAME Lobby West',
    '1 2 3 4 5 6 7 8 NAME Corner MATERIAL Glass',
    `1 2 3 4 5 6 7 8 MATERIAL ${'x'.repeat(64)}`,
  ]) {
    assert.equal(parse(argument), true, argument);
  }
  for (const argument of [
    '1 2 3 4 5 6 7 8 MATERIAL',
    '1 2 3 4 5 6 7 8 MATERIAL NAME Corner',
    '1 2 3 4 5 6 7 8 MATERIAL Glass NAME',
    '1 2 3 4 5 6 7 8 MATERIAL Glass\u0000',
    `1 2 3 4 5 6 7 8 MATERIAL ${'x'.repeat(65)}`,
    '1 2 3 4 5 6 7 8 XPOS MATERIAL Glass',
    '1 2 3 4 5 6 7 8 PANEL 0.05 PANEL 0.1 MATERIAL Glass',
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
    'CURTAINGRID 1 2 3 4 5 6 7 8 XPOS 1 2 3',
    'curtaingrid 1 2 3 4 5 6 7 8 xpos 0 -1 zpos 2',
    'CurtainGrid 1 2 3 4 5 6 7 8 PANEL 0.05 Xpos 1 Zpos 2',
    'CURTAINGRID 1 2 3 4 5 6 7 8 NAME Lobby',
    'curtaingrid 1 2 3 4 5 6 7 8 name Lobby West',
    'CurtainGrid 1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 Name Lobby',
    'CURTAINGRID 1 2 3 4 5 6 7 8 NAME PANEL XPOS',
    'CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL Glass',
    'curtaingrid 1 2 3 4 5 6 7 8 material Tempered Glass',
    'CurtainGrid 1 2 3 4 5 6 7 8 MATERIAL Glass NAME Corner',
    'CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 MATERIAL Glass NAME Lobby',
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
    'CURTAINGRID 1 2 3 4 5 6 7 8 XPOS',
    'CURTAINGRID 1 2 3 4 5 6 7 8 ZPOS 1 XPOS 2',
    'CURTAINGRID 1 2 3 4 5 6 7 8 XPOS 1 PANEL 0.05',
    'CURTAINGRID 1 2 3 4 5 6 7 8 XPOS x',
    'CURTAINGRID 1 2 3 4 5 6 7 8 NAME',
    'CURTAINGRID 1 2 3 4 5 6 7 8 XPOS NAME Lobby',
    'CURTAINGRID 1 2 3 4 5 6 7 8 NAME Lobby\u0000',
    `CURTAINGRID 1 2 3 4 5 6 7 8 NAME ${'x'.repeat(65)}`,
    'CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL',
    'CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL NAME Corner',
    'CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL Glass\u0000',
    `CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL ${'x'.repeat(65)}`,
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
    [
      'curtaingrid 1 2 3 4 5 6 7 8 xpos 1 2 zpos 3',
      'CURTAINGRID 1 2 3 4 5 6 7 8 xpos 1 2 zpos 3',
    ],
    [
      'CurtainGrid 1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2',
      'CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2',
    ],
    [
      'curtaingrid  1  2  3  4  5  6  7  8  PaNeL  0.05  XpOs  1 2  zPoS  3 ',
      'CURTAINGRID  1  2  3  4  5  6  7  8  PaNeL  0.05  XpOs  1 2  zPoS  3',
    ],
    [
      'curtaingrid 1 2 3 4 5 6 7 8 name Lobby West',
      'CURTAINGRID 1 2 3 4 5 6 7 8 name Lobby West',
    ],
    [
      'CurtainGrid 1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 Name Lobby West',
      'CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 Name Lobby West',
    ],
    [
      'curtaingrid  1  2  3  4  5  6  7  8  NAME  Lobby   West ',
      'CURTAINGRID  1  2  3  4  5  6  7  8  NAME  Lobby   West',
    ],
    [
      'curtaingrid 1 2 3 4 5 6 7 8 material Tempered Glass',
      'CURTAINGRID 1 2 3 4 5 6 7 8 material Tempered Glass',
    ],
    [
      'CurtainGrid 1 2 3 4 5 6 7 8 Material Glass Name Corner',
      'CURTAINGRID 1 2 3 4 5 6 7 8 Material Glass Name Corner',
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

test('the round-45/47/48/49/50 curtain grid keys exist with exact copy and count 11526', async () => {
  assert.equal(Object.keys(NEW_KEYS).length, 10, 'the rounds add exactly ten keys in total');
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

test('the curtain grid panel exposes the thirteen fields, reuses mullion labels and references the new keys', async () => {
  assert.equal(CURTAIN_GRID_FIELDS.length, 13);
  assert.deepEqual(
    CURTAIN_GRID_FIELDS.map(field => field.key),
    [
      'x', 'y', 'z', 'width', 'height', 'spacing', 'mullion', 'depth', 'panel',
      'xpos', 'zpos', 'material', 'name',
    ],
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
      'bim.curtaingrid.xpos',
      'bim.curtaingrid.zpos',
      'bim.curtaingrid.material',
      'bim.curtaingrid.name',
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
      'positions',
      'positions',
      'material',
      'name',
    ],
  );
  assert.deepEqual(
    CURTAIN_GRID_FIELDS.map(field => field.optional),
    [false, false, false, false, false, false, false, false, true, true, true, true, true],
    'only the panel thickness, the two grid-line position groups, the material and the group name are optional',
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
  assert.ok(model.includes("'bim.curtaingrid.xpos'"), 'the new X position label');
  assert.ok(model.includes("'bim.curtaingrid.zpos'"), 'the new Z position label');
  assert.ok(model.includes("'bim.curtaingrid.material'"), 'the new material label');
  assert.ok(model.includes("'bim.curtaingrid.name'"), 'the new group name label');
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
