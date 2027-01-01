// Round-50 BIM registry contracts for the optional curtain-grid material:
// `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>
// [PANEL <thickness>] [XPOS <x>...] [ZPOS <z>...] [MATERIAL <material...>]
// [NAME <name...>]`.
//
// `MATERIAL` sits between `ZPOS` and `NAME`, ASCII case-insensitive, and its
// tokens collect until a standalone `NAME` keyword or the end (at least one).
// Tokens that look like PANEL/XPOS/ZPOS/MATERIAL stay material text; a
// standalone `NAME` ends the material run and starts the group name, so
// `MATERIAL Glass NAME Corner` means material `Glass` + name `Corner` and a
// material token cannot contain the standalone `NAME` keyword. The joined
// material is refused locally when empty, containing control characters or
// longer than 64 code points; the host owns `curtaingrid.material` and the
// panel model validates it too (including refusing material when panel is
// absent, which the grammar still admits). The catalogs add
// `bim.curtaingrid.material` with the extended hint (11554 keys in both
// catalogs). This file covers the grammar matrix, BIM-domain admission, wire
// text and catalog contracts; the panel helper's `curtainGridCommand` output
// is covered by the UI agent's panel tests.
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

test('round-50 grammar admits the optional MATERIAL tail in the fixed order', () => {
  for (const argument of [
    '1 2 3 4 5 6 7 8 MATERIAL Glass',
    '1 2 3 4 5 6 7 8 material Glass',
    '1 2 3 4 5 6 7 8 Material Glass',
    '1 2 3 4 5 6 7 8 mAtErIaL Glass',
    '1 2 3 4 5 6 7 8 MATERIAL Tempered Glass',
    '1 2 3 4 5 6 7 8 MATERIAL 3 4',
    '1 2 3 4 5 6 7 8 MATERIAL 玻璃 幕墙',
    '  1   2  3   4  5   6  7   8   MATERIAL   Tempered    Glass  ',
    // Keyword-looking tokens stay material text.
    '1 2 3 4 5 6 7 8 MATERIAL PANEL XPOS ZPOS MATERIAL',
    '1 2 3 4 5 6 7 8 MATERIAL Glass PANEL 0.05',
    '1 2 3 4 5 6 7 8 MATERIAL Glass XPOS 1 2',
    '1 2 3 4 5 6 7 8 MATERIAL Glass ZPOS 3',
    // A standalone NAME ends the material run and starts the group name.
    '1 2 3 4 5 6 7 8 MATERIAL Glass NAME Corner',
    '1 2 3 4 5 6 7 8 material Tempered Glass name Lobby West',
    '1 2 3 4 5 6 7 8 MATERIAL Glass NAME PANEL XPOS ZPOS MATERIAL NAME',
    // Material composes with the earlier optional tails in their fixed order.
    '1 2 3 4 5 6 7 8 PANEL 0.05 MATERIAL Glass',
    '1 2 3 4 5 6 7 8 XPOS 1 2 MATERIAL Glass',
    '1 2 3 4 5 6 7 8 ZPOS 3 MATERIAL Glass',
    '1 2 3 4 5 6 7 8 XPOS 1 2 ZPOS 3 4 MATERIAL Glass',
    '1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 MATERIAL Glass NAME Lobby West',
    '1 2 3 4 5 6 7 8 MATERIAL Glass NAME Corner',
    // 64 code points is the local shape limit; the host owns the semantic
    // `curtaingrid.material` validation.
    `1 2 3 4 5 6 7 8 MATERIAL ${'x'.repeat(64)}`,
    // The grammar admits MATERIAL without PANEL; the host/panel reject it as
    // `curtaingrid.material`/invalid.
    '1 2 3 4 5 6 7 8 MATERIAL Glass',
    // Old no-MATERIAL forms are unchanged.
    '1 2 3 4 5 6 7 8',
    '1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2',
    '1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 NAME Lobby',
    '1 2 3 4 5 6 7 8 NAME Corner MATERIAL Glass',
  ]) {
    assert.equal(parse(argument), true, JSON.stringify(argument));
  }
});

test('round-50 grammar refuses missing, malformed and oversized MATERIAL tails', () => {
  for (const argument of [
    // MATERIAL with no material token.
    '1 2 3 4 5 6 7 8 MATERIAL',
    '1 2 3 4 5 6 7 8 MATERIAL   ',
    '1 2 3 4 5 6 7 8 PANEL 0.05 MATERIAL',
    '1 2 3 4 5 6 7 8 XPOS 1 ZPOS 2 MATERIAL',
    // A standalone NAME ends the material run before any token.
    '1 2 3 4 5 6 7 8 MATERIAL NAME',
    '1 2 3 4 5 6 7 8 MATERIAL NAME Corner',
    '1 2 3 4 5 6 7 8 MATERIAL name Corner',
    // NAME after the material still needs a name token.
    '1 2 3 4 5 6 7 8 MATERIAL Glass NAME',
    '1 2 3 4 5 6 7 8 MATERIAL Glass NAME   ',
    // Raw control characters (C0 and C1) in the material or name.
    '1 2 3 4 5 6 7 8 MATERIAL Glass\u0000',
    '1 2 3 4 5 6 7 8 MATERIAL Glass\u0007',
    '1 2 3 4 5 6 7 8 MATERIAL Glass\u009f',
    '1 2 3 4 5 6 7 8 MATERIAL\u0009Glass',
    '1 2 3 4 5 6 7 8 MATERIAL Glass NAME Lobby\u0000',
    '1 2 3 4 5 6 7 8 MATERIAL Glass NAME Lobby\u009f',
    // More than 64 code points.
    `1 2 3 4 5 6 7 8 MATERIAL ${'x'.repeat(65)}`,
    `1 2 3 4 5 6 7 8 MATERIAL ${'x'.repeat(64)} y`,
    // MATERIAL cannot stand in for a required numeric value.
    'MATERIAL Glass 3 4 5 6 7 8',
    '1 2 3 4 5 6 MATERIAL 8',
    '1 2 3 4 5 6 7 MATERIAL',
    // Duplicate and out-of-order earlier keywords stay refused.
    '1 2 3 4 5 6 7 8 PANEL 0.05 PANEL 0.1 MATERIAL Glass',
    '1 2 3 4 5 6 7 8 XPOS 1 XPOS 2 MATERIAL Glass',
    '1 2 3 4 5 6 7 8 ZPOS 1 ZPOS 2 MATERIAL Glass',
    '1 2 3 4 5 6 7 8 ZPOS 1 XPOS 2 MATERIAL Glass',
    '1 2 3 4 5 6 7 8 XPOS 1 PANEL 0.05 MATERIAL Glass',
    '1 2 3 4 5 6 7 8 ZPOS 1 PANEL 0.05 MATERIAL Glass',
    '1 2 3 4 5 6 7 8 XPOS MATERIAL Glass',
    '1 2 3 4 5 6 7 8 ZPOS MATERIAL Glass',
    '1 2 3 4 5 6 7 8 PANEL MATERIAL Glass',
    // Unknown keywords before MATERIAL stay refused.
    '1 2 3 4 5 6 7 8 FOO 1 MATERIAL Glass',
    '1 2 3 4 5 6 7 8 XPOS 1 FOO 2 MATERIAL Glass',
    '1 2 3 4 5 6 7 8 ZPOS 1 BAR 2 MATERIAL Glass',
  ]) {
    assert.equal(parse(argument), false, JSON.stringify(argument));
  }
});

test('round-50 MATERIAL lines are admitted in BIM only', () => {
  for (const typed of [
    'CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL Glass',
    'curtaingrid 1 2 3 4 5 6 7 8 material Tempered Glass',
    'CurtainGrid 1 2 3 4 5 6 7 8 Material Glass',
    'CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL Glass NAME Corner',
    'curtaingrid 1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 material Glass name Lobby',
    'CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL PANEL XPOS ZPOS MATERIAL',
    'CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL 玻璃 幕墙',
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
    'CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL',
    'CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL NAME Corner',
    'CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL Glass NAME',
    'CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL Glass\u0000',
    `CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL ${'x'.repeat(65)}`,
    'CURTAINGRID 1 2 3 4 5 6 7 8 XPOS MATERIAL Glass',
    'CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0.05 PANEL 0.1 MATERIAL Glass',
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
});

test('round-50 MATERIAL tail keeps typed keyword, material and name case on the wire', () => {
  for (const [typed, expected] of [
    [
      'curtaingrid 1 2 3 4 5 6 7 8 material Tempered Glass',
      'CURTAINGRID 1 2 3 4 5 6 7 8 material Tempered Glass',
    ],
    [
      'CurtainGrid 1 2 3 4 5 6 7 8 Material Glass NAME Corner',
      'CURTAINGRID 1 2 3 4 5 6 7 8 Material Glass NAME Corner',
    ],
    [
      'curtaingrid 1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 material Glass name Lobby West',
      'CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 material Glass name Lobby West',
    ],
    [
      'curtaingrid  1  2  3  4  5  6  7  8  MATERIAL  Tempered   Glass  NAME  Lobby  West ',
      'CURTAINGRID  1  2  3  4  5  6  7  8  MATERIAL  Tempered   Glass  NAME  Lobby  West',
    ],
    [
      'CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL PANEL XPOS ZPOS MATERIAL',
      'CURTAINGRID 1 2 3 4 5 6 7 8 MATERIAL PANEL XPOS ZPOS MATERIAL',
    ],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
  }
  assert.equal(
    splitCommandText('curtaingrid 1 2 3 4 5 6 7 8 MATERIAL Glass').name,
    'CURTAINGRID',
    'the split name is canonical',
  );
});

test('the round-50 material key and extended hint carry exact bilingual copy with 11554 keys', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, 11554, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11554, 'en key count');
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
