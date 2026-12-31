// Round-48 BIM registry contracts for custom curtain-grid positions:
// `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>
// [PANEL <thickness>] [XPOS <x>...] [ZPOS <z>...] [MATERIAL <material...>]
// [NAME <name...>]`.
//
// The local grammar admits the optional tails in the fixed PANEL -> XPOS ->
// ZPOS -> MATERIAL -> NAME order with ASCII case-insensitive keywords, each
// position group needing one or more signed-decimal tokens. Zero and negative positions keep their
// shape locally (range/order/count checks belong to the panel model and host);
// the PANEL thickness stays one finite positive decimal refused locally when
// zero or negative. The catalogs add the `bim.curtaingrid.xpos`/`zpos`/`material`/`name`
// keys with the extended hint (11544 keys in both catalogs). The UI panel helper's
// `curtainGridCommand` output is covered by the UI agent's panel tests; this
// file covers the grammar, BIM-domain admission, wire text and catalog
// contracts.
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

test('round-48 grammar admits 8, 10 and 12+ token lines with XPOS/ZPOS groups in the fixed order', () => {
  for (const argument of [
    // 8 base tokens, optional PANEL (10 tokens), position groups (11+ tokens).
    '1 2 3 4 5 6 7 8',
    '1 2 3 4 5 6 7 8 PANEL 0.05',
    '1 2 3 4 5 6 7 8 XPOS 1',
    '1 2 3 4 5 6 7 8 XPOS 1 2 3',
    '1 2 3 4 5 6 7 8 XPOS 1 2 3 4 5 6 7 8 9',
    '1 2 3 4 5 6 7 8 ZPOS 3.5',
    '1 2 3 4 5 6 7 8 ZPOS 3.5 -0.25',
    '1 2 3 4 5 6 7 8 XPOS 1 2 ZPOS 3 4',
    '1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 3',
    '-1 +2 3.5 4 5 6 0.5 0.25 XPOS +1 -2 ZPOS -3 +4.5',
    // ASCII case-insensitive keywords.
    '1 2 3 4 5 6 7 8 xpos 1 2',
    '1 2 3 4 5 6 7 8 Xpos 1 2 zpos 3',
    '1 2 3 4 5 6 7 8 zpos 3',
    '1 2 3 4 5 6 7 8 panel 0.05 xpos 1 zpos 2',
    '1 2 3 4 5 6 7 8 PaNeL 0.05 XpOs 1 2 zPoS 3',
    // Whitespace runs are ignored.
    '  1   2  3   4  5   6  7   8   XPOS   1   2   ZPOS   3  ',
  ]) {
    assert.equal(parse(argument), true, JSON.stringify(argument));
  }
});

test('round-48 grammar refuses missing, duplicate, out-of-order, unknown and non-decimal position tails', () => {
  for (const argument of [
    // A keyword with no value or a keyword used as a value.
    '1 2 3 4 5 6 7 8 XPOS',
    '1 2 3 4 5 6 7 8 ZPOS',
    '1 2 3 4 5 6 7 8 PANEL 0.05 XPOS',
    '1 2 3 4 5 6 7 8 PANEL 0.05 ZPOS',
    '1 2 3 4 5 6 7 8 XPOS ZPOS 1',
    '1 2 3 4 5 6 7 8 XPOS 1 ZPOS',
    '1 2 3 4 5 6 7 8 XPOS XPOS 1',
    '1 2 3 4 5 6 7 8 ZPOS ZPOS 1',
    '1 2 3 4 5 6 7 8 ZPOS XPOS 1',
    '1 2 3 4 5 6 7 8 PANEL XPOS 1',
    '1 2 3 4 5 6 7 8 PANEL PANEL',
    '1 2 3 4 5 6 7 8 ZPOS PANEL 0.05',
    // Duplicate keywords.
    '1 2 3 4 5 6 7 8 XPOS 1 XPOS 2',
    '1 2 3 4 5 6 7 8 ZPOS 1 ZPOS 2',
    '1 2 3 4 5 6 7 8 XPOS 1 ZPOS 2 XPOS 3',
    '1 2 3 4 5 6 7 8 XPOS 1 ZPOS 2 ZPOS 3',
    '1 2 3 4 5 6 7 8 PANEL 0.05 PANEL 0.1',
    '1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 PANEL 0.1',
    '1 2 3 4 5 6 7 8 PANEL 0.05 ZPOS 1 PANEL 0.1',
    // Out of order: PANEL after a position group, XPOS after ZPOS.
    '1 2 3 4 5 6 7 8 XPOS 1 PANEL 0.05',
    '1 2 3 4 5 6 7 8 ZPOS 1 PANEL 0.05',
    '1 2 3 4 5 6 7 8 ZPOS 1 XPOS 2',
    '1 2 3 4 5 6 7 8 ZPOS 1 2 XPOS 3 4',
    '1 2 3 4 5 6 7 8 XPOS 1 ZPOS 2 PANEL 0.05',
    // Unknown keywords and extra tokens.
    '1 2 3 4 5 6 7 8 FOO 1',
    '1 2 3 4 5 6 7 8 XPOS 1 FOO 2',
    '1 2 3 4 5 6 7 8 ZPOS 1 BAR 2',
    '1 2 3 4 5 6 7 8 PANEL 0.05 0.1',
    '1 2 3 4 5 6 7 8 PANEL 0.05 1 2',
    // Non-decimal position values.
    '1 2 3 4 5 6 7 8 XPOS x',
    '1 2 3 4 5 6 7 8 XPOS 1 x',
    '1 2 3 4 5 6 7 8 XPOS 1e3',
    '1 2 3 4 5 6 7 8 XPOS .5',
    '1 2 3 4 5 6 7 8 XPOS 5.',
    '1 2 3 4 5 6 7 8 XPOS NaN',
    '1 2 3 4 5 6 7 8 XPOS Infinity',
    '1 2 3 4 5 6 7 8 XPOS 1,2',
    '1 2 3 4 5 6 7 8 ZPOS 1 bad',
    '1 2 3 4 5 6 7 8 ZPOS --1',
    // Raw control characters.
    '1 2 3 4 5 6 7 8 XPOS 1\u0000',
    '1 2 3 4 5 6 7 8 ZPOS 1\u0007',
    '1 2 3 4 5 6 7 8 PANEL 0.05\u0000 XPOS 1',
  ]) {
    assert.equal(parse(argument), false, JSON.stringify(argument));
  }
});

test('round-48 positions keep zero/negative shape while PANEL still refuses a non-positive thickness', () => {
  for (const argument of [
    '1 2 3 4 5 6 7 8 XPOS 0',
    '1 2 3 4 5 6 7 8 XPOS -1 +0.25 -0',
    '1 2 3 4 5 6 7 8 ZPOS 0 -2.5',
    '1 2 3 4 5 6 7 8 XPOS 0 -1 ZPOS +0 -2',
    '1 2 3 4 5 6 7 8 XPOS 1000001 -1000001',
    '1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 0 -1 ZPOS -2',
  ]) {
    assert.equal(parse(argument), true, argument);
  }
  for (const argument of [
    '1 2 3 4 5 6 7 8 PANEL 0',
    '1 2 3 4 5 6 7 8 PANEL -0.05',
    '1 2 3 4 5 6 7 8 PANEL +0',
    '1 2 3 4 5 6 7 8 PANEL 0 XPOS 1',
    '1 2 3 4 5 6 7 8 PANEL -1 XPOS 1 ZPOS 2',
  ]) {
    assert.equal(parse(argument), false, argument);
  }
});

test('round-48 XPOS/ZPOS lines are admitted in BIM only and keep the typed keyword case on the wire', () => {
  for (const typed of [
    'CURTAINGRID 1 2 3 4 5 6 7 8 XPOS 1 2 3',
    'curtaingrid -1 +2 3.5 4 5 6 0.5 0.25 xpos 0 -1 zpos 2',
    'CurtainGrid 1 2 3 4 5 6 7 8 PANEL 0.05 XPOS 1 ZPOS 2 3',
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
    'CURTAINGRID 1 2 3 4 5 6 7 8 XPOS',
    'CURTAINGRID 1 2 3 4 5 6 7 8 ZPOS 1 XPOS 2',
    'CURTAINGRID 1 2 3 4 5 6 7 8 XPOS 1 PANEL 0.05',
    'CURTAINGRID 1 2 3 4 5 6 7 8 XPOS x',
    'CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0 XPOS 1',
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
  for (const [typed, expected] of [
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
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
  }
});

test('the round-48 xpos/zpos keys and extended hint carry exact bilingual copy with 11544 keys', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, 11544, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11544, 'en key count');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'catalogs stay in step');
  assert.deepEqual(
    Object.keys(zh).filter(key => key.startsWith('bim.curtaingrid.')).sort(),
    [
      'bim.curtaingrid.create',
      'bim.curtaingrid.hint',
      'bim.curtaingrid.invalid',
      'bim.curtaingrid.material',
      'bim.curtaingrid.name',
      'bim.curtaingrid.panel',
      'bim.curtaingrid.spacing',
      'bim.curtaingrid.title',
      'bim.curtaingrid.xpos',
      'bim.curtaingrid.zpos',
    ],
    'exactly ten curtain-grid keys',
  );
  for (const [key, copy] of Object.entries(NEW_KEYS)) {
    assert.equal(zh[key], copy.zh, `zh-CN ${key}`);
    assert.equal(en[key], copy.en, `en ${key}`);
  }
});
