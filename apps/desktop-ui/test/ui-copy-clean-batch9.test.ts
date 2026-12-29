// Ninth batch of user-visible copy cleanup: the remaining status, dialog,
// BIM, measurement, mechanical-pending, command-menu, open-notice, tool
// parameter, view-gallery, point-style, table-cell, extraction and linetype
// messages. The catalogs must state the real limits in user language without
// development wording (internal hosts, "not modelled", "this build", pending
// placeholders, ADRs or named refusals). Keys and placeholder sets stay
// unchanged; `draw.kind.*` and `ribbon.*` are handled by other lanes.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog } from './helpers.ts';

const KEYS = [
  'agent.mcp.error.status',
  'agent.mcp.status.unsupported_body',
  'alias_editor.edit_confirm',
  'alias_editor.hint',
  'alias_editor.not_modelled',
  'alias_editor.note_edit',
  'alias_editor.note_immediate',
  'alias_editor.shell_pending',
  'android.save_unavailable',
  'assembly.mates.pending',
  'bim.dock.properties.type_pending',
  'bim.dock.properties.type_selector_pending',
  'bim.families.hint',
  'bim.item.opening.hint',
  'bim.pending.addins',
  'bim.pending.kernel',
  'bim.pending.mep',
  'bim.pending.precast',
  'bim.pending.steel',
  'bim.schedule.export_hint',
  'bim.schedule.export_unavailable',
  'bim.schedule.hint',
  'bim.schedule.table_hint',
  'bim.schedule.table_unavailable',
  'bim.schedule.waiting',
  'bim.viewbar.crop.pending',
  'bim.viewbar.detail.pending',
  'bim.viewbar.scale.pending',
  'bim.viewbar.visual_style.unreadable',
  'classicgroup.select_failed',
  'color.books.pending',
  'command.badge.unwired',
  'command.log.error.not_implemented',
  'command.menu.pending.clipboard_read',
  'command.menu.pending.prompt_history',
  'command.menu.pending.transparency',
  'data_extraction.error.not_admitted',
  'data_extraction.field.hint',
  'data_extraction.pending',
  'data_extraction.success',
  'diagnostic.representation.not_implemented',
  'diagnostics.empty',
  'diagnostics.perf.unavailable',
  'dialog.about.update_unsupported',
  'dialog.textedit.format.block.no_selection',
  'dialog.textedit.format.clear_pending',
  'dialog.textedit.plain.note',
  'domain.fallback_body',
  'domain.fallback_unknown',
  'domain.placeholder_body',
  'draw.error.unwired',
  'drawing_properties.general_pending',
  'drawing_properties.hyperlink_pending',
  'drawing_properties.not_modelled',
  'drawing_properties.statistics_pending',
  'error.kind.host',
  'exportpdf_dialog.note',
  'exportpdf_dialog.submitted',
  'fileinfo.empty',
  'grip.mode.pending',
  'hatch.options.unavailable',
  'host.poll_not_ready',
  'image_adjust.extension_badge',
  'image_adjust.monochrome_extension',
  'image_adjust.preview_pending',
  'input_search.pending_autocorrect',
  'input_search.pending_content',
  'input_search.pending_help',
  'input_search.pending_note',
  'input_search.pending_sort',
  'input_search.pending_system_variables',
  'linetype_load_dialog.file_pending',
  'linetype_load_dialog.list_empty',
  'linetype_load_dialog.ok_pending',
  'linetype_load_dialog.pending',
  'linux.backend_unavailable',
  'linux.extend',
  'linux.trim',
  'measure.kind.area_object.hint',
  'measure.kind.measuregeom.hint',
  'measure.kind.measuregeom_volume.hint',
  'mechanical.pending.kernel',
  'mobile.refusal.unsupported',
  'open.notice.reverse.body',
  'options.help.theme',
  'overlay.dyn_read_only_hint',
  'performance.empty',
  'performance.subtitle',
  'plot_style_table.error.failed',
  'plugin.ai_agent.load_failed',
  'plugins.errorReason',
  'point.display.mode.hint',
  'point_style.extension_badge',
  'point_style.hint',
  'point_style.no_style',
  'point_style.size_default_note',
  'point_style.size_default_radio',
  'probe.dom_on_top.admission',
  'quickview.layout.unsupported',
  'resources.empty',
  'resources.images_unsupported',
  'startup.unsupported_backend.detail',
  'status.toggle_unsupported',
  'status.tool_parameter.extrude_distance.hint',
  'status.tool_parameter.press_pull_distance.hint',
  'table_cell_format.no_cell',
  'table_cell_format.note.stored_only',
  'table_cell_format.note.xyz_pending',
  'table_cell_format.pending.title',
  'table_cell_format.reason.unsupported_data_type',
  'tray.contents',
  'view.fit3d_unavailable',
  'view.gallery.visual_styles.hint',
  'view.gallery.visual_styles.pending',
  'web.download_no_window',
] as const;

const DEV_COPY =
  /尚未实现|未实现|未建模|未接线|宿主|本构建|本宿主|本版本|具名拒绝|\bpending\b|not implemented|not modeled|not modelled|not wired|\bhost\b|\bADR\b|this build|\.unsupported:/i;

test('the batch-9 keys exist in both catalogs and never expose development wording', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(KEYS.length, 115);
  for (const key of KEYS) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key} must exist`);
    assert.equal(typeof en[key], 'string', `en ${key} must exist`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} must not be empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} must not be empty`);
    assert.doesNotMatch(zh[key], DEV_COPY, `zh-CN ${key} uses development wording`);
    assert.doesNotMatch(en[key], DEV_COPY, `en ${key} uses development wording`);
  }
});

test('both catalogs declare the same key set and target placeholders stay unchanged', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const placeholder = /(?<!\\)\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
  const placeholders = (value: string) =>
    [...value.matchAll(placeholder)].map(match => match[1]).sort();

  const expected = new Map<string, readonly string[]>([
    ['alias_editor.edit_confirm', ['newAlias', 'oldAlias', 'target']],
    ['classicgroup.select_failed', ['reason']],
    ['data_extraction.success', ['path']],
    ['exportpdf_dialog.submitted', ['path']],
    ['grip.mode.pending', ['mode']],
    ['open.notice.reverse.body', ['format']],
    ['probe.dom_on_top.admission', ['accepted', 'refused', 'unrecognized']],
    ['status.toggle_unsupported', ['name']],
    ['table_cell_format.note.stored_only', ['type']],
    ['view.gallery.visual_styles.pending', ['style']],
  ]);

  for (const key of KEYS) {
    const zhPlaceholders = placeholders(zh[key]);
    const enPlaceholders = placeholders(en[key]);
    assert.deepEqual(zhPlaceholders, enPlaceholders, `placeholders differ for ${key}`);
    assert.deepEqual(
      zhPlaceholders,
      [...(expected.get(key) ?? [])].sort(),
      `placeholders changed for ${key}`,
    );
  }
});

test('BIM copy keeps live commands, pending tools and real export limits', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');

  assert.match(zh['bim.pending.kernel'], /墙体、门窗、矩形洞口、楼板、屋顶、房间与族库浏览已有可用命令/);
  assert.match(zh['bim.pending.kernel'], /Schedules 面板与 BIMEXPORT <path\.csv> 也可用/);
  assert.match(zh['bim.pending.kernel'], /栏杆、桁架、条形基础与桩基础、钢筋/);
  assert.match(zh['bim.pending.kernel'], /机械设备、卫浴洁具、电气设备、灯具、风管管件、管道管件、标记与符号也可用/);
  assert.match(zh['bim.pending.kernel'], /族几何加载暂不可用/);
  assert.doesNotMatch(zh['bim.pending.kernel'], /图例数据|独立明细表对象/);
  assert.doesNotMatch(zh['bim.pending.kernel'], /非矩形\/独立洞口|族类型编辑/);
  assert.match(zh['bim.pending.kernel'], /暂不可用/);
  assert.match(zh['bim.pending.kernel'], /矩形洞口可开在墙、楼板与屋顶上/);
  assert.match(zh['bim.pending.kernel'], /不会创建或修改任何对象/);
  assert.match(en['bim.pending.kernel'], /walls, doors\/windows, rectangular openings, floors, roofs, rooms and family-library browse\/select have working commands/i);
  assert.match(en['bim.pending.kernel'], /the Schedules panel and BIMEXPORT <path\.csv> also work/i);
  assert.match(en['bim.pending.kernel'], /railings, trusses, wall and pile foundations, rebar/i);
  assert.match(en['bim.pending.kernel'], /mechanical equipment, plumbing fixtures, electrical equipment, lighting fixtures, duct fittings, pipe fittings, tags and symbols also work/i);
  assert.match(
    en['bim.pending.kernel'],
    /family geometry loading is not available yet/i,
  );
  assert.doesNotMatch(
    en['bim.pending.kernel'],
    /legend data|independent schedule objects/i,
  );
  assert.doesNotMatch(en['bim.pending.kernel'], /non-rectangular\/freestanding|family type editing/i);
  assert.match(en['bim.pending.kernel'], /rectangular openings can be cut in walls, floors and roofs/i);
  assert.match(en['bim.pending.kernel'], /not available yet/i);
  assert.match(en['bim.pending.kernel'], /creates or modifies nothing/i);
  assert.match(
    zh['bim.pending.kernel'],
    /视图标注与复制视图、地形与建筑地坪、分区与空调分区、体量、材质标记与颜色填充图例也可用/,
  );
  assert.match(
    en['bim.pending.kernel'],
    /callouts and duplicate views, toposurfaces and building pads, zones and HVAC zones, in-place mass, material tags and color-fill legends also work/i,
  );
  assert.match(zh['bim.pending.mep'], /更多系统工具尚不可用/);
  assert.doesNotMatch(zh['bim.pending.mep'], /分区/);
  assert.doesNotMatch(en['bim.pending.mep'], /\bzones\b/i);
  assert.doesNotMatch(zh['bim.pending.kernel'], /钢筋保护层/);
  assert.doesNotMatch(en['bim.pending.kernel'], /rebar cover/i);
  assert.doesNotMatch(zh['bim.pending.kernel'], /按面建幕墙/);
  assert.doesNotMatch(zh['bim.pending.kernel'], /阶段/);
  assert.doesNotMatch(zh['bim.pending.kernel'], /按面建墙\/屋顶/);
  assert.doesNotMatch(en['bim.pending.kernel'], /face-based curtains/i);
  assert.doesNotMatch(en['bim.pending.kernel'], /phasing/i);
  assert.doesNotMatch(zh['bim.pending.kernel'], /颜色方案、连接/);
  assert.doesNotMatch(en['bim.pending.kernel'], /color schemes, connections/i);
  assert.doesNotMatch(en['bim.pending.kernel'], /face-based walls\/roofs/i);
  // Family metadata loading (LOADFAMILY/LOADFAMILYTYPE) and the family type
  // parameter edit (FAMILYTYPEEDIT) are live now: the pending sentence may
  // only list family geometry loading.
  assert.match(zh['bim.pending.kernel'], /族几何加载/);
  assert.match(en['bim.pending.kernel'], /family geometry loading/i);
  assert.doesNotMatch(zh['bim.pending.kernel'], /族加载/);
  assert.doesNotMatch(en['bim.pending.kernel'], /family loading/i);
  assert.match(zh['bim.pending.steel'], /工作平面工具已有可用命令/);
  assert.doesNotMatch(zh['bim.pending.steel'], /工作平面工具暂不支持/);
  assert.match(en['bim.pending.steel'], /work plane tools can be created/i);
  assert.doesNotMatch(en['bim.pending.steel'], /work plane tools are not supported/i);

  assert.match(zh['bim.schedule.hint'], /BIM 查询汇总/);
  assert.match(zh['bim.schedule.hint'], /不推导几何/);
  assert.match(en['bim.schedule.hint'], /BIM query summary/i);
  assert.match(en['bim.schedule.hint'], /derives no geometry/i);
  assert.match(zh['bim.schedule.export_hint'], /EntityIds/);
  assert.match(en['bim.schedule.export_hint'], /EntityIds/);
  assert.match(zh['bim.schedule.export_hint'], /没有可写文件系统/);
  assert.match(en['bim.schedule.export_hint'], /without a writable filesystem/i);
  assert.match(zh['bim.schedule.table_hint'], /静态/);
  assert.match(zh['bim.schedule.table_hint'], /不创建明细表对象/);
  assert.match(zh['bim.schedule.table_hint'], /不随 BIM 数据自动更新/);
  assert.match(en['bim.schedule.table_hint'], /static/);
  assert.match(en['bim.schedule.table_hint'], /creates no schedule object/);
  assert.match(en['bim.schedule.table_hint'], /does not update when the BIM data changes/);
  assert.match(zh['bim.viewbar.scale.pending'], /比例/);
  assert.match(en['bim.viewbar.scale.pending'], /scale/i);
  assert.match(zh['bim.viewbar.detail.pending'], /详细程度/);
  assert.match(en['bim.viewbar.detail.pending'], /detail-level/i);
  assert.match(zh['bim.viewbar.crop.pending'], /裁剪/);
  assert.match(en['bim.viewbar.crop.pending'], /crop-view/i);
  assert.match(zh['bim.item.opening.hint'], /OPENING FLOOR/);
  assert.match(zh['bim.item.opening.hint'], /非矩形/);
  assert.match(en['bim.item.opening.hint'], /rectangular/i);
  assert.match(en['bim.item.opening.hint'], /not available yet/i);
  assert.match(en['bim.pending.addins'], /Options > Plugins/);
  assert.match(zh['bim.pending.addins'], /选项 > 插件/);
});

test('measurement and mechanical-pending copy keeps their real capability limits', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');

  assert.match(en['measure.kind.area_object.hint'], /selection/i);
  assert.match(en['measure.kind.area_object.hint'], /does not pick objects interactively/i);
  assert.match(en['measure.kind.area_object.hint'], /closed object/i);
  assert.match(zh['measure.kind.area_object.hint'], /不做交互式对象选取/);
  assert.match(zh['measure.kind.area_object.hint'], /闭合对象/);
  assert.match(zh['measure.kind.measuregeom.hint'], /DISTANCE \/ ANGLE \/ AREA \/ POLYLINE/);
  assert.match(zh['measure.kind.measuregeom.hint'], /VOLUME 暂不支持/);
  assert.match(en['measure.kind.measuregeom.hint'], /VOLUME is not available/i);
  assert.match(zh['measure.kind.measuregeom_volume.hint'], /没有三维实体/);
  assert.match(zh['measure.kind.measuregeom_volume.hint'], /会被拒绝/);
  assert.match(en['measure.kind.measuregeom_volume.hint'], /no 3D solid/i);
  assert.match(en['measure.kind.measuregeom_volume.hint'], /is refused/i);

  assert.match(zh['mechanical.pending.kernel'], /三维特征/);
  assert.match(zh['mechanical.pending.kernel'], /不会创建任何对象/);
  assert.match(en['mechanical.pending.kernel'], /3D feature/i);
  assert.match(en['mechanical.pending.kernel'], /nothing is created/i);
  assert.match(zh['assembly.mates.pending'], /相切配合支持/);
  assert.match(zh['assembly.mates.pending'], /平面与圆柱面、圆锥面或球面/);
  assert.match(zh['assembly.mates.pending'], /同轴心配合支持/);
  assert.doesNotMatch(zh['assembly.mates.pending'], /适用于圆柱面与平面/);
  assert.match(en['assembly.mates.pending'], /Tangent mates work between a plane/i);
  assert.match(en['assembly.mates.pending'], /Concentric mates align two axes/i);
  assert.doesNotMatch(en['assembly.mates.pending'], /Tangent mates apply to a cylindrical face and a planar face/i);
});

test('command menu, open notice, tool parameter and view gallery keep their boundaries', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');

  assert.match(zh['command.menu.pending.prompt_history'], /提示历史行数/);
  assert.match(zh['command.menu.pending.prompt_history'], /命令历史面板/);
  assert.match(en['command.menu.pending.prompt_history'], /prompt history line count/i);
  assert.match(en['command.menu.pending.prompt_history'], /command history panel/i);
  assert.match(zh['command.menu.pending.transparency'], /命令行透明度/);
  assert.match(en['command.menu.pending.transparency'], /command line transparency/i);
  assert.match(zh['command.menu.pending.clipboard_read'], /剪贴板/);
  assert.match(en['command.menu.pending.clipboard_read'], /clipboard/i);
  assert.match(zh['input_search.pending_help'], /帮助暂不可用/);
  assert.match(en['input_search.pending_help'], /help is not available/i);

  assert.match(zh['open.notice.reverse.body'], /逆向分析/);
  assert.match(zh['open.notice.reverse.body'], /不支持的信息/);
  assert.match(en['open.notice.reverse.body'], /reverse engineering/i);
  assert.match(en['open.notice.reverse.body'], /does not support/i);

  assert.match(zh['status.tool_parameter.press_pull_distance.hint'], /有符号距离/);
  assert.match(zh['status.tool_parameter.press_pull_distance.hint'], /0 为未设置/);
  assert.match(en['status.tool_parameter.press_pull_distance.hint'], /signed/i);
  assert.match(en['status.tool_parameter.press_pull_distance.hint'], /leaves it unset/i);
  assert.match(zh['status.tool_parameter.extrude_distance.hint'], /有符号距离/);
  assert.match(zh['status.tool_parameter.extrude_distance.hint'], /按回车会被拒绝/);
  assert.match(en['status.tool_parameter.extrude_distance.hint'], /signed/i);
  assert.match(en['status.tool_parameter.extrude_distance.hint'], /pressing Enter is rejected/i);

  assert.match(zh['view.gallery.visual_styles.hint'], /VSCURRENT/);
  assert.match(zh['view.gallery.visual_styles.hint'], /保持禁用/);
  assert.match(en['view.gallery.visual_styles.hint'], /VSCURRENT/);
  assert.match(en['view.gallery.visual_styles.hint'], /stay disabled/i);
  assert.match(zh['view.gallery.visual_styles.pending'], /仅支持“线框”和“着色”/);
  assert.match(en['view.gallery.visual_styles.pending'], /only Wireframe and Shaded/i);
});

test('dialog, extraction, linetype and table-cell copy keep their real limits', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');

  assert.match(zh['data_extraction.pending'], /DXE\/BLK\/DFX/);
  assert.match(zh['data_extraction.pending'], /保持禁用/);
  assert.match(en['data_extraction.pending'], /DXE\/BLK\/DFX/);
  assert.match(en['data_extraction.pending'], /remain disabled/i);
  assert.match(zh['data_extraction.field.hint'], /\.csv/);
  assert.match(zh['data_extraction.field.hint'], /半成品文件/);
  assert.match(en['data_extraction.field.hint'], /no partial file/i);
  assert.match(zh['data_extraction.success'], /应用未报告错误/);
  assert.match(en['data_extraction.success'], /application reported no error/i);
  assert.match(zh['data_extraction.error.not_admitted'], /DATAEXTRACTION/);
  assert.match(en['data_extraction.error.not_admitted'], /DATAEXTRACTION/);

  assert.match(zh['linetype_load_dialog.pending'], /\.lin/);
  assert.match(zh['linetype_load_dialog.pending'], /“选择线型”/);
  assert.match(en['linetype_load_dialog.pending'], /\.lin/);
  assert.match(en['linetype_load_dialog.pending'], /Select Linetype/);
  assert.match(en['linetype_load_dialog.file_pending'], /\.lin/);
  assert.match(en['linetype_load_dialog.ok_pending'], /cannot be loaded or reloaded/i);

  assert.match(zh['point_style.hint'], /PDMODE/);
  assert.match(zh['point_style.hint'], /PTYPE/);
  assert.match(zh['point_style.hint'], /暂不支持/);
  assert.match(en['point_style.hint'], /PDMODE/);
  assert.match(en['point_style.hint'], /PTYPE/);
  assert.match(en['point_style.hint'], /not supported yet/i);

  assert.match(zh['alias_editor.hint'], /ALIASEDIT/);
  assert.match(zh['alias_editor.hint'], /acad\.pgp/);
  assert.match(zh['alias_editor.edit_confirm'], /REMOVE 与 ADD/);
  assert.match(en['alias_editor.edit_confirm'], /REMOVE then ADD/);
  assert.match(zh['alias_editor.note_edit'], /恢复旧行/);
  assert.match(en['alias_editor.note_edit'], /restoring the old row/i);

  assert.match(zh['table_cell_format.no_cell'], /表格单元格/);
  assert.match(en['table_cell_format.no_cell'], /table cell/i);
  assert.match(zh['table_cell_format.pending.title'], /不可用字段/);
  assert.match(en['table_cell_format.pending.title'], /Unavailable fields/);
  assert.match(zh['table_cell_format.note.stored_only'], /不会虚构格式/);
  assert.match(en['table_cell_format.note.stored_only'], /instead of inventing one/i);
  assert.match(zh['drawing_properties.not_modelled'], /不可用/);
  assert.match(en['drawing_properties.not_modelled'], /Unavailable/);
});

test('out-of-scope keys and draw.kind limits keep their user-facing copy', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['ribbon.panel_pending'], '此面板暂不可用');
  assert.equal(en['ribbon.panel_pending'], 'This panel is not available yet');
  assert.equal(zh['properties.row.name'], '表格名称');
  assert.equal(en['properties.row.name'], 'Table name');
  assert.equal(zh['status.pick_unwired'], '当前无法取点：画布位置无法对应到模型坐标');
  assert.equal(
    en['status.pick_unwired'],
    'Picking a point is unavailable: the canvas position cannot be mapped to model coordinates',
  );
  assert.equal(
    zh['draw.kind.ptype.hint'],
    '打开点样式对话框，编辑 $PDMODE/$PDSIZE；键入式 PTYPE <代码> [大小] 仍可用。支持基础位 0..4 与外围位 32/64，其它模式/位暂不支持；表头写入从不支持撤销。',
  );
  assert.equal(
    en['draw.kind.ptype.hint'],
    'Opens the Point Style dialog over $PDMODE/$PDSIZE; typed PTYPE <code> [size] stays available. Base bits 0..4 with surround bits 32/64 are supported and other modes/bits are not supported; header writes are never undoable.',
  );
});
