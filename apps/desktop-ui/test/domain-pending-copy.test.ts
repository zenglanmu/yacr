// Three-domain pending and hint copy must state the real remaining gaps.
//
// The rows stay pending (they still cannot run), but their shared sentence must
// not deny capability the kernel already has: BIM walls/doors/windows/floors/
// roofs/rooms/family library, the 2D sketch constraint solver (all supported
// relations, including pierce, are real commands now), assembly components/mates
// (New Part only is pending), and exact
// Body3d mass properties through the injected modeler. Region boundaries and
// the still-unavailable Add/Subtract and .mpr paths stay explicit, and the copy
// names no reference product or release year.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog } from './helpers.ts';

const KEYS = [
  'bim.pending.kernel',
  'mechanical.pending.assembly',
  'draw.kind.massprop.hint',
  'drawing.symbols.hint',
  'concept.components.replace_hint',
  'mechanical.item.interference.hint',
  'bim.item.opening.hint',
] as const;

const PRODUCT_NAME = /AutoCAD|2024|SolidWorks|SketchUp|Revit/i;

test('domain pending copy is non-empty, bilingual and free of reference product names', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const locale of [zh, en]) {
    for (const key of KEYS) {
      assert.equal(typeof locale[key], 'string', `${key} must exist`);
      assert.ok(locale[key].length > 0, `${key} must not be empty`);
      assert.doesNotMatch(locale[key], PRODUCT_NAME, `${key} names a reference product`);
    }
  }
});

test('bim.pending.kernel names what stays unimplemented instead of denying live BIM commands', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.match(zh['bim.pending.kernel'], /墙体、门窗、矩形洞口、楼板、屋顶、房间与族库浏览已有可用命令/);
  assert.match(zh['bim.pending.kernel'], /栏杆、桁架、条形基础与桩基础、钢筋/);
  assert.match(zh['bim.pending.kernel'], /机械设备、卫浴洁具、电气设备、灯具、风管管件、管道管件、标记与符号也可用/);
  assert.match(zh['bim.pending.kernel'], /族几何加载暂不可用/);
  assert.doesNotMatch(zh['bim.pending.kernel'], /图例数据|独立明细表对象/);
  assert.doesNotMatch(zh['bim.pending.kernel'], /非矩形\/独立洞口|族类型编辑/);
  assert.match(zh['bim.pending.kernel'], /暂不可用/);
  assert.match(zh['bim.pending.kernel'], /矩形洞口可开在墙、楼板与屋顶上/);
  assert.match(
    en['bim.pending.kernel'],
    /walls, doors\/windows, rectangular openings, floors, roofs, rooms and family-library browse\/select have working commands/i,
  );
  assert.match(en['bim.pending.kernel'], /rectangular openings can be cut in walls, floors and roofs/i);
  assert.match(en['bim.pending.kernel'], /railings, trusses, wall and pile foundations, rebar/i);
  assert.match(
    en['bim.pending.kernel'],
    /mechanical equipment, plumbing fixtures, electrical equipment, lighting fixtures, duct fittings, pipe fittings, tags and symbols also work/i,
  );
  assert.match(
    en['bim.pending.kernel'],
    /family geometry loading is not available yet/i,
  );
  assert.doesNotMatch(
    en['bim.pending.kernel'],
    /legend data|independent schedule objects/i,
  );
  assert.doesNotMatch(en['bim.pending.kernel'], /non-rectangular\/freestanding|family type editing/i);
  assert.match(en['bim.pending.kernel'], /are not available yet/i);
  assert.match(en['bim.pending.kernel'], /the Schedules panel and BIMEXPORT <path\.csv> also work/i);
  assert.match(zh['bim.pending.kernel'], /Schedules 面板与 BIMEXPORT <path\.csv> 也可用/);
  assert.match(
    zh['bim.pending.kernel'],
    /视图标注与复制视图、地形与建筑地坪、分区与空调分区、体量、材质标记与颜色填充图例也可用/,
  );
  assert.match(
    en['bim.pending.kernel'],
    /callouts and duplicate views, toposurfaces and building pads, zones and HVAC zones, in-place mass, material tags and color-fill legends also work/i,
  );
  assert.doesNotMatch(zh['bim.pending.kernel'], /图例、分区与体量|地形与场地|视图复制\/标注/);
  assert.doesNotMatch(
    en['bim.pending.kernel'],
    /zones and massing|toposurfaces and site tools|view duplication\/annotation/i,
  );
  assert.match(zh['bim.pending.mep'], /更多系统工具尚不可用/);
  assert.match(zh['bim.pending.kernel'], /钢板、螺栓、焊缝可创建，系统浏览器与检查系统可报告/);
  assert.match(en['bim.pending.kernel'], /steel plates, bolts and welds can be created/i);
  assert.match(en['bim.pending.kernel'], /system browser\/check reports are available/i);
  assert.doesNotMatch(zh['bim.pending.kernel'], /钢筋保护层/);
  assert.doesNotMatch(en['bim.pending.kernel'], /rebar cover/i);
  // Curtain systems by face and phasing are live now: the pending sentence
  // must not list them among the unsupported operations.
  const zhUnavailable = zh['bim.pending.kernel']
    .split('。')
    .find(sentence => sentence.includes('族几何加载') && sentence.includes('暂不可用')) ?? '';
  const enUnavailable = en['bim.pending.kernel']
    .split('.')
    .find(sentence => sentence.includes('Family geometry loading') && sentence.includes('not available yet')) ?? '';
  assert.ok(zhUnavailable.length > 0, 'zh pending sentence is present');
  assert.ok(enUnavailable.length > 0, 'en pending sentence is present');
  assert.doesNotMatch(zhUnavailable, /按面建幕墙/);
  assert.doesNotMatch(zhUnavailable, /阶段/);
  assert.doesNotMatch(enUnavailable, /face-based curtains/i);
  assert.doesNotMatch(enUnavailable, /phasing/i);
  // Link-model commands and worksharing (worksets, sync, reload latest) are
  // live now: neither may be listed among the unavailable operations.
  assert.doesNotMatch(zhUnavailable, /链接|工作共享/);
  assert.doesNotMatch(enUnavailable, /links|worksharing/i);
  // Color schemes, connections, copy/monitor and coordination review are live
  // now: none of them may be listed among the unsupported operations.
  assert.doesNotMatch(zhUnavailable, /颜色方案|连接|复制监视|协调审查/);
  assert.doesNotMatch(enUnavailable, /color schemes|connections|copy\/monitor|coordination review/i);
  assert.doesNotMatch(zh['bim.pending.kernel'], /按面建墙\/屋顶/);
  assert.doesNotMatch(en['bim.pending.kernel'], /face-based walls\/roofs/i);
  // Family metadata loading (LOADFAMILY/LOADFAMILYTYPE) and the family type
  // parameter edit (FAMILYTYPEEDIT) are live now: the pending sentence may
  // only list family geometry loading.
  assert.match(zh['bim.pending.kernel'], /族几何加载/);
  assert.match(en['bim.pending.kernel'], /family geometry loading/i);
  assert.doesNotMatch(zh['bim.pending.kernel'], /族加载/);
  assert.doesNotMatch(en['bim.pending.kernel'], /family loading/i);
  assert.doesNotMatch(zh['bim.pending.mep'], /分区/);
  assert.doesNotMatch(en['bim.pending.mep'], /\bzones\b/i);
  assert.doesNotMatch(en['bim.pending.kernel'], /tags\/legends\/schedules/i);
  assert.doesNotMatch(zh['bim.pending.kernel'], /标记\/图例\/明细/);
  assert.doesNotMatch(
    en['bim.pending.kernel'],
    /the BIM element kernel \(walls, doors\/windows, families, rebar, rooms, worksharing\) is not implemented/i,
  );
  assert.doesNotMatch(zh['bim.pending.kernel'], /墙体、门窗、族、钢筋、房间与工作共享等 BIM 构件内核尚未实现/);
});

test('the opening hint names the wall and slab host syntaxes in both languages', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const [locale, hint] of [['zh-CN', zh['bim.item.opening.hint']], ['en', en['bim.item.opening.hint']]] as const) {
    assert.match(hint, /OPENING <offset> <width> <height> <sill>/, `${locale} wall syntax`);
    assert.match(hint, /OPENING FLOOR <x> <y> <width> <depth>/, `${locale} floor syntax`);
    assert.match(hint, /OPENING ROOF <x> <y> <width> <depth>/, `${locale} roof syntax`);
    assert.match(hint, /OPENING/, `${locale} opening command`);
  }
  assert.match(zh['bim.item.opening.hint'], /墙体、楼板或屋顶/);
  assert.match(en['bim.item.opening.hint'], /wall, floor or roof/i);
});

test('mechanical pending copy keeps the remaining assembly gap explicit', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['mechanical.pending.constraint'], undefined);
  assert.equal(en['mechanical.pending.constraint'], undefined);

  assert.match(zh['mechanical.pending.assembly'], /装配/);
  assert.match(zh['mechanical.pending.assembly'], /零部件与配合/);
  assert.match(zh['mechanical.pending.assembly'], /替换组件/);
  assert.match(zh['mechanical.pending.assembly'], /独立零件文档/);
  assert.match(zh['mechanical.pending.assembly'], /块引用/);
  assert.match(zh['mechanical.pending.assembly'], /当前不能创建独立零件文档/);
  assert.match(en['mechanical.pending.assembly'], /components and mates/i);
  assert.match(en['mechanical.pending.assembly'], /replacing components/i);
  assert.match(en['mechanical.pending.assembly'], /part document cannot be created/i);
  assert.match(en['mechanical.pending.assembly'], /block references/i);
  assert.doesNotMatch(en['mechanical.pending.assembly'], /no assembly model/i);
  assert.doesNotMatch(zh['mechanical.pending.assembly'], /没有装配模型/);
  assert.doesNotMatch(zh['mechanical.pending.assembly'], /尚未建模|未建模|宿主/);
  assert.doesNotMatch(en['mechanical.pending.assembly'], /not modelled|not modeled|\bhost\b/i);
});

test('massprop hint keeps region boundaries while promising exact Body3d properties', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.match(zh['draw.kind.massprop.hint'], /精确 Body3d 实体/);
  assert.match(zh['draw.kind.massprop.hint'], /体积、表面积、形心与 3D 惯性张量/);
  assert.match(zh['draw.kind.massprop.hint'], /区域仍无体积、质量、密度与 3D 惯性矩/);
  assert.match(zh['draw.kind.massprop.hint'], /暂不支持 Add\/Subtract 区域组合与 \.mpr 输出/);
  assert.match(en['draw.kind.massprop.hint'], /exact Body3d solid/i);
  assert.match(en['draw.kind.massprop.hint'], /volume, surface area, centroid and the 3D inertia tensor/i);
  assert.match(en['draw.kind.massprop.hint'], /regions still have no volume, mass, density or 3D inertia/i);
  assert.match(en['draw.kind.massprop.hint'], /Add\/Subtract region composition and \.mpr output are not available/i);
  assert.doesNotMatch(
    en['draw.kind.massprop.hint'],
    /Volume, mass, density, 3D inertia, Add\/Subtract and \.mpr files are not modelled\./i,
  );
  assert.match(en['draw.kind.massprop.hint'], /moments of inertia|inertia/i);
});

test('interference hint promises exact B-Rep volume while keeping named fallbacks and no temp entity', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.match(zh['mechanical.item.interference.hint'], /精确闭合实体/);
  assert.match(zh['mechanical.item.interference.hint'], /精确布尔求交/);
  assert.match(zh['mechanical.item.interference.hint'], /相交体积、表面积与形心/);
  assert.match(zh['mechanical.item.interference.hint'], /内核请求精度估计，非证明界/);
  assert.match(zh['mechanical.item.interference.hint'], /不创建临时实体/);
  assert.match(zh['mechanical.item.interference.hint'], /具名候选并附原因/);
  assert.match(zh['mechanical.item.interference.hint'], /受限同步读/);
  assert.match(zh['mechanical.item.interference.hint'], /不提供批处理进度/);
  assert.match(en['mechanical.item.interference.hint'], /exact closed solids/i);
  assert.match(en['mechanical.item.interference.hint'], /exact boolean/i);
  assert.match(en['mechanical.item.interference.hint'], /volume, surface area and centroid/i);
  assert.match(en['mechanical.item.interference.hint'], /kernel estimate at its requested accuracy, not a proved bound/i);
  assert.match(en['mechanical.item.interference.hint'], /without creating temporary entities/i);
  assert.match(en['mechanical.item.interference.hint'], /named candidate with the reason/i);
  assert.match(en['mechanical.item.interference.hint'], /bounded synchronous read/i);
  assert.match(en['mechanical.item.interference.hint'], /exposes no batch progress/i);
  assert.doesNotMatch(
    en['mechanical.item.interference.hint'],
    /exact boolean interference is not implemented/i,
  );
});
