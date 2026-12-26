// User-facing ViewCube, View Palette and mechanical copy must not expose
// development wording (internal hosts, ADR numbers, "not implemented" phrasing)
// while still stating the real capability limits.
//
// These six keys are the surface delivered by this round's copy cleanup. The
// catalogs must keep their key sets identical; round 114 removed the stale
// `mechanical.pending.constraint` sentence with the real PIERCE command row.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog } from './helpers.ts';

const KEYS = [
  'viewcube.orientation_unavailable',
  'viewcube.standard_only',
  'drawing.view_palette.hint',
  'mechanical.item.section_props.hint',
  'mechanical.pending.assembly',
  'parameters.solver_not_modeled',
] as const;

const DEV_COPY = /尚未实现|未实现|未建模|未接线|宿主|ADR-|ADR\b|\bstub\b|not implemented|not modelled|not modeled|\bhost\b/i;

test('the six keys exist in both catalogs and never expose development wording', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of KEYS) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key} must exist`);
    assert.equal(typeof en[key], 'string', `en ${key} must exist`);
    assert.ok(zh[key].length > 0, `zh-CN ${key} must not be empty`);
    assert.ok(en[key].length > 0, `en ${key} must not be empty`);
    assert.doesNotMatch(zh[key], DEV_COPY, `zh-CN ${key} uses development wording`);
    assert.doesNotMatch(en[key], DEV_COPY, `en ${key} uses development wording`);
  }
});

test('both catalogs declare the same keys', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
});

test('ViewCube limits stay honest without internal wording', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.match(zh['viewcube.orientation_unavailable'], /视图方向.*无法确定/);
  assert.match(zh['viewcube.orientation_unavailable'], /不能旋转/);
  assert.match(en['viewcube.orientation_unavailable'], /view orientation/i);
  assert.match(en['viewcube.orientation_unavailable'], /cannot rotate/i);
  assert.match(zh['viewcube.standard_only'], /拖动/);
  assert.match(zh['viewcube.standard_only'], /六个面与主页/);
  assert.doesNotMatch(zh['viewcube.standard_only'], /边与角|边和角/);
  assert.match(en['viewcube.standard_only'], /drag/i);
  assert.match(en['viewcube.standard_only'], /six faces and home/i);
  assert.doesNotMatch(en['viewcube.standard_only'], /edge|corner/i);
});

test('View Palette copy describes click placement at the default position only', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.match(zh['drawing.view_palette.hint'], /单击视图/);
  assert.match(zh['drawing.view_palette.hint'], /默认位置/);
  assert.doesNotMatch(zh['drawing.view_palette.hint'], /拖拽|拖放/);
  assert.match(en['drawing.view_palette.hint'], /click a view/i);
  assert.match(en['drawing.view_palette.hint'], /default position/i);
  assert.doesNotMatch(en['drawing.view_palette.hint'], /drag/i);
});

test('section properties copy lists the reported quantities and stays read-only', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const term of ['面积', '形心', '二阶矩', '主轴', '回转半径', '截面模量', '塑性模量', '只读']) {
    assert.ok(zh['mechanical.item.section_props.hint'].includes(term), `zh-CN section copy names ${term}`);
  }
  assert.match(zh['mechanical.item.section_props.hint'], /不修改模型/);
  for (const term of ['area', 'centroid', 'second moments', 'principal', 'gyration', 'section moduli', 'plastic moduli', 'Read-only']) {
    assert.ok(
      en['mechanical.item.section_props.hint'].includes(term),
      `en section copy names ${term}`,
    );
  }
  assert.match(en['mechanical.item.section_props.hint'], /model is not changed/i);
  assert.doesNotMatch(en['mechanical.item.section_props.hint'], /not implemented/i);
});

test('the stale constraint pending sentence is gone and pierce is a real command', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['mechanical.pending.constraint'], undefined);
  assert.equal(en['mechanical.pending.constraint'], undefined);
  assert.match(zh['draw.kind.geomconstraint.hint'], /PIERCE（穿透）/);
  assert.match(zh['draw.kind.geomconstraint.hint'], /LINE、CIRCLE、ARC 或 ELLIPSE/);
  assert.match(en['draw.kind.geomconstraint.hint'], /PIERCE puts one selected POINT/);
  assert.match(en['draw.kind.geomconstraint.hint'], /LINE, CIRCLE, ARC or ELLIPSE/);
  assert.match(zh['ribbon.parametric.geometric.hint'], /PIERCE（穿透）/);
  assert.match(zh['ribbon.parametric.geometric.hint'], /LINE、CIRCLE、ARC 或 ELLIPSE/);
  assert.match(en['ribbon.parametric.geometric.hint'], /PIERCE needs one selected POINT/);
  assert.match(en['ribbon.parametric.geometric.hint'], /LINE, CIRCLE, ARC or ELLIPSE/);
});

test('assembly copy keeps components, mates and the missing standalone part document', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.match(zh['mechanical.pending.assembly'], /零部件与配合/);
  assert.match(zh['mechanical.pending.assembly'], /替换组件/);
  assert.match(zh['mechanical.pending.assembly'], /当前不能创建独立零件文档/);
  assert.match(zh['mechanical.pending.assembly'], /块引用/);
  assert.doesNotMatch(zh['mechanical.pending.assembly'], /没有装配模型/);
  assert.match(en['mechanical.pending.assembly'], /components and mates/i);
  assert.match(en['mechanical.pending.assembly'], /replacing components/i);
  assert.match(en['mechanical.pending.assembly'], /standalone part document cannot be created/i);
  assert.match(en['mechanical.pending.assembly'], /block references/i);
  assert.doesNotMatch(en['mechanical.pending.assembly'], /no assembly model/i);
});

test('parameter manager copy limits itself to the user parameter table', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.match(zh['parameters.solver_not_modeled'], /约束求解器/);
  assert.match(zh['parameters.solver_not_modeled'], /仅管理用户参数表/);
  assert.doesNotMatch(zh['parameters.solver_not_modeled'], /未建模|本构建/);
  assert.match(en['parameters.solver_not_modeled'], /constraint solver/i);
  assert.match(en['parameters.solver_not_modeled'], /only the user-parameter table is managed here/i);
  assert.doesNotMatch(en['parameters.solver_not_modeled'], /not modeled|not modelled|this build/i);
});

test('symmetric copy also names two lines mirrored about an axis line', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.match(
    zh['draw.kind.geomconstraint.hint'],
    /两条 LINE 关于第三条 LINE（对称轴）/,
  );
  assert.match(
    en['draw.kind.geomconstraint.hint'],
    /two selected LINEs mirrored about a third selected LINE/,
  );
  assert.match(
    zh['ribbon.parametric.geometric.hint'],
    /两条 LINE 和一条对称轴 LINE/,
  );
  assert.match(
    en['ribbon.parametric.geometric.hint'],
    /two selected LINEs and one axis LINE/,
  );
});

test('symmetric copy also names two circles or arcs mirrored about an axis line', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.match(
    zh['draw.kind.geomconstraint.hint'],
    /两个 CIRCLE\/ARC 关于第三条 LINE（对称轴）/,
  );
  assert.match(
    en['draw.kind.geomconstraint.hint'],
    /two selected CIRCLE\/ARC entities mirrored about a third selected LINE/,
  );
  assert.match(
    zh['ribbon.parametric.geometric.hint'],
    /两个 CIRCLE\/ARC 和一条对称轴 LINE/,
  );
  assert.match(
    en['ribbon.parametric.geometric.hint'],
    /two selected CIRCLE\/ARC entities and one axis LINE/,
  );
});

test('tangent copy also names an ellipse curve', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.match(
    zh['draw.kind.geomconstraint.hint'],
    /一个 LINE 和一个 CIRCLE\/ARC 或 ELLIPSE 添加相切关系/,
  );
  assert.match(
    en['draw.kind.geomconstraint.hint'],
    /TANGENT to one selected LINE and one CIRCLE\/ARC or ELLIPSE/,
  );
  assert.match(
    zh['ribbon.parametric.geometric.hint'],
    /TANGENT（相切）需要选中一个 LINE 和一个 CIRCLE\/ARC 或 ELLIPSE/,
  );
  assert.match(
    en['ribbon.parametric.geometric.hint'],
    /TANGENT needs one selected LINE and one CIRCLE\/ARC or ELLIPSE/,
  );
});

test('midpoint copy names a line or an arc', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.match(
    zh['draw.kind.geomconstraint.hint'],
    /对一个 POINT 和一个 LINE 或 ARC 添加中点关系/,
  );
  assert.match(
    en['draw.kind.geomconstraint.hint'],
    /MIDPOINT to one selected POINT and one LINE or ARC/,
  );
  assert.match(
    zh['ribbon.parametric.geometric.hint'],
    /MIDPOINT（中点）需要选中一个 POINT 和一条 LINE 或 ARC/,
  );
  assert.match(
    en['ribbon.parametric.geometric.hint'],
    /MIDPOINT needs one selected POINT and one LINE or ARC/,
  );
});
