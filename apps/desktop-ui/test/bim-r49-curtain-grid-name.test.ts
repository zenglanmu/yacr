// Round-49 BIM registry contracts for the optional curtain-grid group name:
// `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>
// [PANEL <thickness>] [XPOS <x>...] [ZPOS <z>...] [MATERIAL <material...>]
// [NAME <name...>]`.
//
// `NAME` is the last keyword, ASCII case-insensitive, and the remaining
// tokens (at least one) join with one space into a `1..=64`-code-point name
// without control characters. Once `NAME` is seen every remaining token is
// name text, so tokens that look like PANEL/XPOS/ZPOS/MATERIAL/NAME stay in
// the name.
// The name is refused locally when empty, containing control characters or
// longer than 64 code points; the host owns `curtaingrid.name` and the panel
// model validates it too. The catalogs add `bim.curtaingrid.name` and the
// extended hint (round 50 adds `bim.curtaingrid.material`, 11526 keys in both
// catalogs). This file covers the grammar,
// BIM-domain admission, wire text and catalog contracts; the panel helper's
// `curtainGridCommand` output is covered by the UI agent's panel tests.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARCHITECTURE_ARGUMENT_COMMANDS } from '../src/commands/argument-architecture-grammar.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';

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

const parse = ARCHITECTURE_ARGUMENT_COMMANDS.CURTAINGRID.parse;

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

test('round-49 grammar admits an optional final NAME group', () => {
  for (const argument of [
    '1 2 3 4 5 6 7 8 NAME Lobby',
    '1 2 3 4 5 6 7 8 name Lobby West',
    '1 2 3 4 5 6 7 8 Name Group 2',
    '1 2 3 4 5 6 7 8 nAmE Lobby',
    '1 2 3 4 5 6 7 8 NAME 1 2 3',
    '1 2 3 4 5 6 7 8 NAME Lobby 西区',
    // Keyword-looking tokens after NAME are name text.
    '1 2 3 4 5 6 7 8 NAME PANEL XPOS ZPOS NAME',
    '1 2 3 4 5 6 7 8 NAME Suite 101 XPOS 2',
    // NAME composes with the earlier optional tails in their fixed order.
    '1 2 3 4 5 6 7 8 PANEL 0.05 NAME Lobby',
    '1 2 3 4 5 6 7 8 XPOS 1 2 NAME Lobby',
    '1 2 3 4 5 6 7 8 ZPOS 3 NAME Lobby',
    '1 2 3 4 5 6 7 8 XPOS 1 2 ZPOS 3 NAME Lobby',
    '1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 NAME Lobby West',
    '-1 +2 3.5 4 5 6 0.5 0.25 panel 0.05 xpos 1 zpos 2 name Lobby',
    // Whitespace runs are ignored and the name joins with single spaces.
    '  1   2  3   4  5   6  7   8   NAME   Lobby    West  ',
    // 64 code points is the local shape limit; the host owns the semantic
    // `curtaingrid.name` validation.
    `1 2 3 4 5 6 7 8 NAME ${'x'.repeat(64)}`,
    // Old no-NAME forms are unchanged.
    '1 2 3 4 5 6 7 8',
    '1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2',
  ]) {
    assert.equal(parse(argument), true, JSON.stringify(argument));
  }
});

test('round-49 grammar refuses missing, empty and malformed NAME groups', () => {
  for (const argument of [
    // NAME with no name token.
    '1 2 3 4 5 6 7 8 NAME',
    '1 2 3 4 5 6 7 8 NAME   ',
    '1 2 3 4 5 6 7 8 PANEL 0.05 NAME',
    '1 2 3 4 5 6 7 8 XPOS 1 NAME',
    '1 2 3 4 5 6 7 8 ZPOS 1 NAME',
    // NAME interrupts a position group before its first position/order.
    '1 2 3 4 5 6 7 8 XPOS NAME Lobby',
    '1 2 3 4 5 6 7 8 ZPOS NAME Lobby',
    '1 2 3 4 5 6 7 8 ZPOS 1 XPOS 2 NAME Lobby',
    '1 2 3 4 5 6 7 8 XPOS 1 PANEL 0.05 NAME Lobby',
    // Raw control characters (C0 and C1).
    '1 2 3 4 5 6 7 8 NAME Lobby\u0000',
    '1 2 3 4 5 6 7 8 NAME Lobby\u0007',
    '1 2 3 4 5 6 7 8 NAME Lobby\u009f',
    // More than 64 code points.
    `1 2 3 4 5 6 7 8 NAME ${'x'.repeat(65)}`,
    // NAME cannot replace a required numeric value.
    'NAME 2 3 4 5 6 7 8',
    '1 2 3 4 5 6 NAME 8',
  ]) {
    assert.equal(parse(argument), false, JSON.stringify(argument));
  }
});

test('round-49 NAME lines are admitted in BIM only', () => {
  for (const typed of [
    'CURTAINGRID 1 2 3 4 5 6 7 8 NAME Lobby',
    'curtaingrid 1 2 3 4 5 6 7 8 name Lobby West',
    'CurtainGrid 1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 Name Lobby',
    'CURTAINGRID 1 2 3 4 5 6 7 8 NAME PANEL XPOS',
    'CURTAINGRID 1 2 3 4 5 6 7 8 NAME Lobby 西区',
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
    'CURTAINGRID 1 2 3 4 5 6 7 8 NAME',
    'CURTAINGRID 1 2 3 4 5 6 7 8 XPOS 1 NAME',
    'CURTAINGRID 1 2 3 4 5 6 7 8 XPOS NAME Lobby',
    'CURTAINGRID 1 2 3 4 5 6 7 8 ZPOS 1 XPOS 2 NAME Lobby',
    'CURTAINGRID 1 2 3 4 5 6 7 8 NAME Lobby\u0000',
    'CURTAINGRID 1 2 3 4 5 6 7 8 NAME Lobby\u009f',
    `CURTAINGRID 1 2 3 4 5 6 7 8 NAME ${'x'.repeat(65)}`,
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
});

test('round-49 NAME tail keeps the typed keyword and name case on the wire', () => {
  for (const [typed, expected] of [
    [
      'curtaingrid 1 2 3 4 5 6 7 8 name Lobby West',
      'CURTAINGRID 1 2 3 4 5 6 7 8 name Lobby West',
    ],
    [
      'CurtainGrid 1 2 3 4 5 6 7 8 Name Lobby West',
      'CURTAINGRID 1 2 3 4 5 6 7 8 Name Lobby West',
    ],
    [
      'curtaingrid -1 +2 3.5 4 5 6 0.5 0.25 panel 0.05 xpos 1 zpos 2 name Lobby',
      'CURTAINGRID -1 +2 3.5 4 5 6 0.5 0.25 panel 0.05 xpos 1 zpos 2 name Lobby',
    ],
    [
      'CurtainGrid 1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 NAME Lobby West',
      'CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 NAME Lobby West',
    ],
    [
      'curtaingrid  1  2  3  4  5  6  7  8  NAME  Lobby   West ',
      'CURTAINGRID  1  2  3  4  5  6  7  8  NAME  Lobby   West',
    ],
    [
      'CURTAINGRID 1 2 3 4 5 6 7 8 NAME PANEL XPOS',
      'CURTAINGRID 1 2 3 4 5 6 7 8 NAME PANEL XPOS',
    ],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
  }
  assert.equal(
    splitCommandText('curtaingrid 1 2 3 4 5 6 7 8 NAME Lobby').name,
    'CURTAINGRID',
    'the split name is canonical',
  );
});

test('the round-49 name key and extended hint carry exact bilingual copy with 11526 keys', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, 11526, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11526, 'en key count');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'catalogs stay in step');
  assert.equal(
    Object.keys(zh).filter(key => key.startsWith('bim.curtaingrid.')).length,
    10,
    'exactly ten curtain-grid keys',
  );
  for (const [key, copy] of Object.entries(NEW_KEYS)) {
    assert.equal(zh[key], copy.zh, `zh-CN ${key}`);
    assert.equal(en[key], copy.en, `en ${key}`);
  }
});
