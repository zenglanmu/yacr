// Sixth batch of user-visible copy cleanup: the mechanical ribbon/menu/heads-up/
// status command hints (chamfer, fillet, shell, mass properties, status and
// viewports) plus the remaining ribbon pending sentences. The catalogs must
// state the real limits without development wording (internal hosts, ADRs,
// "not implemented in this build", named refusals, carriers/modelers).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog } from './helpers.ts';

const DRAW_HINTS = [
  'draw.kind.chamferedge.hint',
  'draw.kind.filletedge.hint',
  'draw.kind.massprop.hint',
  'draw.kind.shell.hint',
  'draw.kind.status.hint',
  'draw.kind.vports.hint',
] as const;

const RIBBON_KEYS = [
  'ribbon.panel_pending',
  'ribbon.parametric.autoconstrain.pending',
  'ribbon.parametric.collinear.pending',
  'ribbon.parametric.fix.pending',
  'ribbon.parametric.tangent.pending',
  'ribbon.parametric.smooth.pending',
  'ribbon.parametric.symmetric.pending',
  'ribbon.parametric.dimensional.pending',
  'ribbon.parametric.convert.pending',
  'ribbon.share.shared_views.pending',
  'ribbon.dimension.pending.text_position',
  'ribbon.dimension.pending.justify',
  'ribbon.dimension.pending.text_home',
  'ribbon.dimension.pending.text_angle',
  'ribbon.dimension.pending.text_oblique',
  'ribbon.dimension.pending.edit_home',
  'ribbon.dimension.pending.rotate',
  'ribbon.dimension.pending.edit_oblique',
] as const;

const KEYS = [...DRAW_HINTS, ...RIBBON_KEYS];

const DEV_COPY =
  /尚未实现|未实现|未建模|未接线|宿主|本构建|本宿主|本版本|\bpending\b|not implemented|not modeled|not modelled|not wired|\bhost\b|\bADR\b|this build|具名拒绝|refused by name|载体|内核|注入|\bkernel\b|\bcarrier\b|\binjected\b|\bstub\b/i;

test('the batch-6 keys exist in both catalogs and never expose development wording', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(KEYS.length, 24);
  for (const key of KEYS) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key} must exist`);
    assert.equal(typeof en[key], 'string', `en ${key} must exist`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} must not be empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} must not be empty`);
    assert.doesNotMatch(zh[key], DEV_COPY, `zh-CN ${key} uses development wording`);
    assert.doesNotMatch(en[key], DEV_COPY, `en ${key} uses development wording`);
  }
});

test('both catalogs declare the same key set and matching placeholders', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const placeholder = /(?<!\\)\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
  for (const key of KEYS) {
    const a = [...zh[key].matchAll(placeholder)].map(match => match[1]).sort();
    const b = [...en[key].matchAll(placeholder)].map(match => match[1]).sort();
    assert.deepEqual(a, b, `placeholders differ for ${key}`);
  }
});

test('mechanical hint copy keeps the real solid, measure, status and viewport limits', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');

  assert.match(zh['draw.kind.chamferedge.hint'], /倒角/);
  assert.match(zh['draw.kind.chamferedge.hint'], /chamferDistanceA\/B/);
  assert.match(zh['draw.kind.chamferedge.hint'], /平面边/);
  assert.match(zh['draw.kind.chamferedge.hint'], /不绘制.*预览/);
  assert.match(en['draw.kind.chamferedge.hint'], /chamfer/i);
  assert.match(en['draw.kind.chamferedge.hint'], /chamferDistanceA\/B/);
  assert.match(en['draw.kind.chamferedge.hint'], /planar/i);
  assert.match(en['draw.kind.chamferedge.hint'], /no edge highlight or preview/i);

  assert.match(zh['draw.kind.filletedge.hint'], /圆角/);
  assert.match(zh['draw.kind.filletedge.hint'], /filletRadius/);
  assert.match(zh['draw.kind.filletedge.hint'], /大于 0/);
  assert.match(zh['draw.kind.filletedge.hint'], /边链/);
  assert.match(zh['draw.kind.filletedge.hint'], /不绘制.*预览/);
  assert.match(en['draw.kind.filletedge.hint'], /round/i);
  assert.match(en['draw.kind.filletedge.hint'], /filletRadius/);
  assert.match(en['draw.kind.filletedge.hint'], /greater than 0/i);
  assert.match(en['draw.kind.filletedge.hint'], /chains/i);
  assert.match(en['draw.kind.filletedge.hint'], /no edge highlight or preview/i);

  assert.match(zh['draw.kind.shell.hint'], /轴对齐长方体/);
  assert.match(zh['draw.kind.shell.hint'], /10%/);
  assert.match(zh['draw.kind.shell.hint'], /壁厚/);
  assert.match(zh['draw.kind.shell.hint'], /其它形状.*暂不支持/);
  assert.match(en['draw.kind.shell.hint'], /axis-aligned box/i);
  assert.match(en['draw.kind.shell.hint'], /10%/);
  assert.match(en['draw.kind.shell.hint'], /wall/i);
  assert.match(en['draw.kind.shell.hint'], /Other shapes are not supported/i);

  assert.match(zh['draw.kind.massprop.hint'], /MASSPROP/);
  assert.match(zh['draw.kind.massprop.hint'], /Body3d/);
  assert.match(zh['draw.kind.massprop.hint'], /惯性矩/);
  assert.match(zh['draw.kind.massprop.hint'], /Add\/Subtract/);
  assert.match(zh['draw.kind.massprop.hint'], /\.mpr/);
  assert.match(zh['draw.kind.massprop.hint'], /暂不支持/);
  assert.match(en['draw.kind.massprop.hint'], /MASSPROP/);
  assert.match(en['draw.kind.massprop.hint'], /Body3d/);
  assert.match(en['draw.kind.massprop.hint'], /inertia/i);
  assert.match(en['draw.kind.massprop.hint'], /Add\/Subtract/);
  assert.match(en['draw.kind.massprop.hint'], /\.mpr/);
  assert.match(en['draw.kind.massprop.hint'], /not available/i);

  assert.match(zh['draw.kind.status.hint'], /STATUS/);
  assert.match(zh['draw.kind.status.hint'], /图形统计/);
  assert.match(zh['draw.kind.status.hint'], /模式/);
  assert.match(zh['draw.kind.status.hint'], /模型空间范围/);
  assert.match(zh['draw.kind.status.hint'], /内存/);
  assert.match(en['draw.kind.status.hint'], /STATUS/);
  assert.match(en['draw.kind.status.hint'], /drawing statistics/i);
  assert.match(en['draw.kind.status.hint'], /modes/i);
  assert.match(en['draw.kind.status.hint'], /model-space extent/i);
  assert.match(en['draw.kind.status.hint'], /memory/i);

  assert.match(zh['draw.kind.vports.hint'], /rows x columns/);
  assert.match(zh['draw.kind.vports.hint'], /视口网格/);
  assert.match(zh['draw.kind.vports.hint'], /一步撤销/);
  assert.match(zh['draw.kind.vports.hint'], /暂不支持/);
  assert.match(en['draw.kind.vports.hint'], /rows x columns/);
  assert.match(en['draw.kind.vports.hint'], /viewport grid/i);
  assert.match(en['draw.kind.vports.hint'], /one undo step/i);
  assert.match(en['draw.kind.vports.hint'], /not supported/i);
});

test('ribbon pending copy states availability and the command-line path in user language', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');

  assert.match(zh['ribbon.panel_pending'], /暂不可用/);
  assert.match(en['ribbon.panel_pending'], /not available/i);

  assert.match(zh['ribbon.parametric.autoconstrain.pending'], /自动约束/);
  assert.match(zh['ribbon.parametric.autoconstrain.pending'], /GEOMCONSTRAINT/);
  assert.match(en['ribbon.parametric.autoconstrain.pending'], /AutoConstrain/);
  assert.match(en['ribbon.parametric.autoconstrain.pending'], /GEOMCONSTRAINT/);
  const relationKeys = [
    ['ribbon.parametric.collinear.pending', 'COLLINEAR'],
    ['ribbon.parametric.fix.pending', 'FIX'],
    ['ribbon.parametric.tangent.pending', 'TANGENT'],
    ['ribbon.parametric.smooth.pending', 'SMOOTH'],
    ['ribbon.parametric.symmetric.pending', 'SYMMETRIC'],
  ] as const;
  for (const [key, token] of relationKeys) {
    assert.match(zh[key], new RegExp(token), `zh-CN ${key} keeps ${token}`);
    assert.match(zh[key], /不提供/, `zh-CN ${key} states unavailability`);
    assert.match(zh[key], /不会添加任何约束/, `zh-CN ${key} promises no change`);
    assert.match(en[key], new RegExp(token), `en ${key} keeps ${token}`);
    assert.match(en[key], /not available/i, `en ${key} states unavailability`);
    assert.match(en[key], /no constraint is added/i, `en ${key} promises no change`);
  }

  assert.match(zh['ribbon.parametric.dimensional.pending'], /DIMCONSTRAINT/);
  assert.match(zh['ribbon.parametric.dimensional.pending'], /没有对应的按钮/);
  assert.match(zh['ribbon.parametric.dimensional.pending'], /命令行/);
  assert.match(zh['ribbon.parametric.dimensional.pending'], /不会自动填入数值/);
  assert.match(en['ribbon.parametric.dimensional.pending'], /DIMCONSTRAINT/);
  assert.match(en['ribbon.parametric.dimensional.pending'], /command line/i);
  assert.match(en['ribbon.parametric.dimensional.pending'], /no value is filled in automatically/i);

  assert.match(zh['ribbon.parametric.convert.pending'], /DCCONVERT/);
  assert.match(zh['ribbon.parametric.convert.pending'], /当前不支持/);
  assert.match(zh['ribbon.parametric.convert.pending'], /不会转换任何尺寸/);
  assert.match(en['ribbon.parametric.convert.pending'], /DCCONVERT/);
  assert.match(en['ribbon.parametric.convert.pending'], /not available/i);
  assert.match(en['ribbon.parametric.convert.pending'], /no dimension is converted/i);

  assert.match(zh['ribbon.share.shared_views.pending'], /共享视图/);
  assert.match(zh['ribbon.share.shared_views.pending'], /不会发送任何命令/);
  assert.match(en['ribbon.share.shared_views.pending'], /Shared Views/);
  assert.match(en['ribbon.share.shared_views.pending'], /no command is sent/i);
});

test('contextual dimension pending copy keeps each edit boundary and points to the command line', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');

  assert.match(zh['ribbon.dimension.pending.text_position'], /X\/Y/);
  assert.match(zh['ribbon.dimension.pending.text_position'], /DIMTEDIT MOVE <x> <y>/);
  assert.match(zh['ribbon.dimension.pending.text_position'], /命令行/);
  assert.match(en['ribbon.dimension.pending.text_position'], /X\/Y/);
  assert.match(en['ribbon.dimension.pending.text_position'], /DIMTEDIT MOVE <x> <y>/);
  assert.match(en['ribbon.dimension.pending.text_position'], /command line/i);

  assert.match(zh['ribbon.dimension.pending.text_angle'], /角度/);
  assert.match(zh['ribbon.dimension.pending.text_angle'], /DIMTEDIT ANGLE/);
  assert.match(zh['ribbon.dimension.pending.text_angle'], /命令行/);
  assert.match(en['ribbon.dimension.pending.text_angle'], /degrees/i);
  assert.match(en['ribbon.dimension.pending.text_angle'], /DIMTEDIT ANGLE/);
  assert.match(en['ribbon.dimension.pending.text_angle'], /command line/i);

  assert.match(zh['ribbon.dimension.pending.rotate'], /角度/);
  assert.match(zh['ribbon.dimension.pending.rotate'], /DIMEDIT ROTATE/);
  assert.match(zh['ribbon.dimension.pending.rotate'], /命令行/);
  assert.match(en['ribbon.dimension.pending.rotate'], /degrees/i);
  assert.match(en['ribbon.dimension.pending.rotate'], /DIMEDIT ROTATE/);
  assert.match(en['ribbon.dimension.pending.rotate'], /command line/i);

  assert.match(zh['ribbon.dimension.pending.justify'], /DIMTEDIT LEFT\/RIGHT\/CENTER/);
  assert.match(zh['ribbon.dimension.pending.justify'], /对正/);
  assert.match(en['ribbon.dimension.pending.justify'], /DIMTEDIT LEFT\/RIGHT\/CENTER/);
  assert.match(en['ribbon.dimension.pending.justify'], /justify/i);

  assert.match(zh['ribbon.dimension.pending.text_home'], /DIMTEDIT HOME/);
  assert.match(zh['ribbon.dimension.pending.text_home'], /文字位置/);
  assert.match(en['ribbon.dimension.pending.text_home'], /DIMTEDIT HOME/);
  assert.match(en['ribbon.dimension.pending.text_home'], /text position/i);

  assert.match(zh['ribbon.dimension.pending.edit_home'], /DIMEDIT HOME/);
  assert.match(zh['ribbon.dimension.pending.edit_home'], /文字位置/);
  assert.match(en['ribbon.dimension.pending.edit_home'], /DIMEDIT HOME/);
  assert.match(en['ribbon.dimension.pending.edit_home'], /text position/i);

  for (const [key, token] of [
    ['ribbon.dimension.pending.text_oblique', 'DIMTEDIT OBLIQUE'],
    ['ribbon.dimension.pending.edit_oblique', 'DIMEDIT OBLIQUE'],
  ] as const) {
    assert.match(zh[key], /当前不提供/);
    assert.match(zh[key], new RegExp(token));
    assert.match(zh[key], /命令不会修改标注/);
    assert.match(en[key], /not available/i);
    assert.match(en[key], new RegExp(token));
    assert.match(en[key], /changes nothing/i);
  }
});
