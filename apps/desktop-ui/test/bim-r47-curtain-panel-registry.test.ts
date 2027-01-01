// Round-47 BIM registry contracts: `CURTAINGRID <x> <y> <z> <width> <height>
// <spacing> <mullion> <depth> [PANEL <thickness>] [XPOS <x>...] [ZPOS <z>...]
// [MATERIAL <material...>] [NAME <name...>]` extends the eight-decimal
// curtain-grid line with an optional case-insensitive `PANEL` keyword and one
// positive decimal thickness, then optional custom grid-line position groups,
// an optional material and finally an optional group name. The panel helper
// emits the optional suffix verbatim, the wire text keeps the typed
// keyword/material/name case, and the catalogs carry the
// `bim.curtaingrid.panel`/`xpos`/`zpos`/`material`/`name` keys plus the
// extended hint (the round-50 MATERIAL key brings both catalogs to 11559
// keys).
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARCHITECTURE_ARGUMENT_COMMANDS } from '../src/commands/argument-architecture-grammar.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { curtainGridCommand } from '../src/domains/bim/curtaingrid-tools-model.ts';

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

const BASE = {
  x: '1',
  y: '-2',
  z: '3.5',
  width: '+5',
  height: '4',
  spacing: '600',
  mullion: '0.05',
  depth: '0.1',
} as const;

const parse = ARCHITECTURE_ARGUMENT_COMMANDS.CURTAINGRID.parse;

test('round-47 grammar admits the eight-decimal line and the optional PANEL suffix', () => {
  for (const argument of [
    '1 2 3 4 5 6 7 8',
    '-1 +2 3.5 4 5 6 0.5 0.25',
    '1 2 3 4 5 6 7 8 PANEL 0.05',
    '1 2 3 4 5 6 7 8 PANEL 1',
    '1 2 3 4 5 6 7 8 panel 0.5',
    '1 2 3 4 5 6 7 8 PaNeL 12.25',
    '1 2 3 4 5 6 7 8 PANEL +0.05',
    '1 2 3 4 5 6 7 8 PANEL 0.0001',
    '  1   2  3   4  5   6  7   8   PANEL   0.05  ',
  ]) {
    assert.equal(parse(argument), true, JSON.stringify(argument));
  }
});

test('round-47 grammar refuses PANEL suffixes with a missing, extra, malformed or non-positive value', () => {
  for (const argument of [
    '1 2 3 4 5 6 7 8 9',
    '1 2 3 4 5 6 7 8 Post',
    '1 2 3 4 5 6 7 8 PANEL',
    '1 2 3 4 5 6 7 8 PANEL 0',
    '1 2 3 4 5 6 7 8 PANEL -0.05',
    '1 2 3 4 5 6 7 8 PANEL +0',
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
    '1 2 3 4 5 6 7 8 PANEL 0.05\u0007',
  ]) {
    assert.equal(parse(argument), false, JSON.stringify(argument));
  }
});

test('round-47 PANEL lines are admitted in BIM only and keep the typed keyword case on the wire', () => {
  for (const typed of [
    'CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0.05',
    'curtaingrid -1 +2 3.5 4 5 6 0.5 0.25 panel 0.05',
    'CurtainGrid 0 0 0 0.1 0.1 0.1 0.05 0.1 Panel +0.05',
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
    'CURTAINGRID 1 2 3 4 5 6 7 8 PANEL',
    'CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0',
    'CURTAINGRID 1 2 3 4 5 6 7 8 PANEL -1',
    'CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0.05 0.1',
    'CURTAINGRID 1 2 3 4 5 6 7 8 PANEL 0.05 PANEL 0.1',
    'CURTAINGRID 1 2 3 4 5 6 7 8 PANEL x',
    'CURTAINGRID 1 2 3 4 5 6 7 8 BANEL 0.05',
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
  for (const [typed, expected] of [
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
});

test('curtainGridCommand emits the legacy eight-token line without a panel and appends PANEL when present', () => {
  const legacy = 'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1';
  assert.equal(curtainGridCommand(BASE), legacy);
  assert.equal(curtainGridCommand({ ...BASE, panel: '' }), legacy);
  assert.equal(curtainGridCommand({ ...BASE, panel: '   ' }), legacy);
  assert.equal(
    curtainGridCommand({ ...BASE, panel: '0.05' }),
    'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1 PANEL 0.05',
  );
  assert.equal(
    curtainGridCommand({ ...BASE, panel: ' 0.05 ' }),
    'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1 PANEL 0.05',
  );
  // MATERIAL is emitted after PANEL/XPOS/ZPOS and before NAME.
  assert.equal(
    curtainGridCommand({ ...BASE, panel: '0.05', material: 'Glass' }),
    'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1 PANEL 0.05 MATERIAL Glass',
  );
  assert.equal(
    curtainGridCommand({ ...BASE, panel: '0.05', material: '  Tempered   Glass  ' }),
    'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1 PANEL 0.05 MATERIAL Tempered Glass',
  );
  assert.equal(
    curtainGridCommand({
      ...BASE,
      panel: '0.05',
      xpos: '1 2',
      zpos: '3 4',
      material: 'Glass',
      name: 'Lobby West',
    }),
    'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1 PANEL 0.05 XPOS 1 2 ZPOS 3 4 MATERIAL Glass NAME Lobby West',
  );
});

test('the round-47 panel key and the extended hint carry exact bilingual copy with count 11559', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['bim.curtaingrid.panel'], '嵌板厚度');
  assert.equal(en['bim.curtaingrid.panel'], 'Panel Thickness');
  assert.equal(
    zh['bim.curtaingrid.hint'],
    '输入网格原点、范围、间距与竖梃尺寸以创建幕墙网格；可选嵌板厚度填充网格（可指定嵌板材料），X/Z 偏移可用空格或逗号分列自定义网格线，组名称标记整组。',
  );
  assert.equal(
    en['bim.curtaingrid.hint'],
    'Enter the grid origin, extents, spacing and mullion size to create a curtain grid; an optional panel thickness fills the grid (with an optional panel material), X/Z positions may list custom grid lines separated by spaces or commas, and a group name labels the whole grid.',
  );
  assert.equal(zh['bim.curtaingrid.material'], '嵌板材料（可选）');
  assert.equal(en['bim.curtaingrid.material'], 'Panel Material (optional)');
  assert.equal(Object.keys(zh).length, 11559, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11559, 'en key count');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'catalogs stay in step');
});
