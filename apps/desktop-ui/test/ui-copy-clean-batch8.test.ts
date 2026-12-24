// Eighth batch of user-visible copy cleanup: reference actions, PDF Options,
// multiline styles, block attributes and the UCS manager. The catalogs must
// state the real limits in user language without exposing development wording
// (internal hosts, "not modelled", "this build", pending placeholders, ADRs or
// named refusals). Keys and placeholder sets stay unchanged.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog } from './helpers.ts';

const KEYS = [
  'references.detach.confirm',
  'references.detach.submitting',
  'references.detach.success',
  'references.detach.refusal.invalid_name',
  'references.detach.refusal.missing_row',
  'references.reload.confirm',
  'references.reload.submitting',
  'references.reload.success',
  'references.reload.refusal.invalid_name',
  'references.reload.refusal.missing_row',
  'references.change_path.confirm',
  'references.change_path.new_path_hint',
  'references.change_path.submitting',
  'references.change_path.success',
  'references.change_path.refusal.invalid_name',
  'references.change_path.refusal.missing_row',
  'references.change_path.refusal.control_path',
  'references.change_path.refusal.unquotable_path',
  'references.unload.confirm',
  'references.unload.submitting',
  'references.unload.success',
  'references.unload.refusal.invalid_name',
  'references.unload.refusal.missing_row',
  'pdf_options.context_note',
  'pdf_options.read_only_note',
  'pdf_options.state.fixed',
  'pdf_options.state.pending',
  'pdf_options.reason.show_results_pending',
  'pdf_options.reason.vector_quality_pending',
  'pdf_options.reason.raster_image_quality_pending',
  'pdf_options.reason.merge_overwrite',
  'pdf_options.reason.hyperlinks_pending',
  'pdf_options.reason.bookmarks_pending',
  'pdf_options.reason.layers_unavailable',
  'pdf_options.error.not_saved',
  'pdf_options.error.not_reported',
  'ml_style.hint',
  'ml_style.description_pending',
  'ml_style.help_pending',
  'ml_style.note.spacing_map',
  'ml_style.pending.rename',
  'ml_style.pending.delete',
  'ml_style.pending.load_save',
  'ml_style.pending.caps',
  'ml_style.pending.fill',
  'ml_style.pending.elements',
  'ml_style.pending.field',
  'block_attribute.pending.hint',
  'block_attribute.empty.no_report',
  'block_attribute.manager.pending',
  'block_attribute.settings.disabled_hint',
  'block_attribute.settings.pending',
  'block_attribute.editor.pending',
  'block_attribute.editor.pending.properties',
  'block_attribute.editor.no_text_data',
  'block_attribute.editor.no_properties_data',
  'block_attribute.manager.apply_unavailable',
  'block_attribute.settings.apply_existing_unavailable',
  'ucs_manager.ok_note',
  'ucs_manager.pending.orthographic',
  'ucs_manager.pending.settings',
  'ucs_manager.pending.rename',
  'ucs_manager.details_relative_note',
  'ucs_manager.ortho_note',
  'ucs_manager.pending.ortho_menu',
  'ucs_manager.settings.icon_note',
  'ucs_manager.details_preset_note',
  'ucs_manager.settings.icon_unreadable',
] as const;

const PREFIXES = [
  'references.',
  'pdf_options.',
  'ml_style.',
  'block_attribute.',
  'ucs_manager.',
] as const;

const DEV_COPY =
  /尚未实现|未实现|未建模|未接线|宿主|本构建|本宿主|本版本|具名拒绝|\bpending\b|not implemented|not modeled|not modelled|not wired|\bhost\b|\bADR\b|this build|\.unsupported:/i;

test('the batch-8 keys exist in both catalogs and never expose development wording', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(KEYS.length, 68);
  for (const key of KEYS) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key} must exist`);
    assert.equal(typeof en[key], 'string', `en ${key} must exist`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} must not be empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} must not be empty`);
    assert.doesNotMatch(zh[key], DEV_COPY, `zh-CN ${key} uses development wording`);
    assert.doesNotMatch(en[key], DEV_COPY, `en ${key} uses development wording`);
  }
  // No value under the five cleaned prefixes (including their out-of-scope
  // neighbours) still exposes development wording.
  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]] as const) {
    for (const [key, value] of Object.entries(catalog)) {
      if (!PREFIXES.some(prefix => key.startsWith(prefix))) continue;
      assert.doesNotMatch(value, DEV_COPY, `${locale} ${key} uses development wording`);
    }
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
    ['pdf_options.error.not_saved', ['reason']],
    ['references.change_path.confirm', ['name']],
    ['references.change_path.submitting', ['name']],
    ['references.change_path.success', ['name']],
    ['references.detach.confirm', ['name']],
    ['references.detach.submitting', ['name']],
    ['references.detach.success', ['name']],
    ['references.reload.confirm', ['name']],
    ['references.reload.submitting', ['name']],
    ['references.reload.success', ['name']],
    ['references.unload.confirm', ['name']],
    ['references.unload.submitting', ['name']],
    ['references.unload.success', ['name']],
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

test('reference copy keeps detach cascade, reload rollback, path resolution and unload boundaries', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');

  assert.match(en['references.detach.confirm'], /external-reference row/i);
  assert.match(en['references.detach.confirm'], /instances/i);
  assert.match(en['references.detach.confirm'], /block definition/i);
  assert.match(en['references.detach.confirm'], /shared/i);
  assert.match(en['references.detach.confirm'], /kept/i);
  assert.match(zh['references.detach.confirm'], /外部参照记录/);
  assert.match(zh['references.detach.confirm'], /实例/);
  assert.match(zh['references.detach.confirm'], /块定义/);
  assert.match(zh['references.detach.confirm'], /共享/);
  assert.match(zh['references.detach.confirm'], /保留/);
  assert.match(en['references.detach.success'], /was detached/i);
  assert.match(zh['references.detach.success'], /已拆离/);

  assert.match(en['references.reload.confirm'], /source file/i);
  assert.match(en['references.reload.confirm'], /latest saved version/i);
  assert.match(en['references.reload.confirm'], /rolled back/i);
  assert.match(en['references.reload.confirm'], /unchanged/i);
  assert.match(en['references.reload.confirm'], /Undo restores/i);
  assert.match(zh['references.reload.confirm'], /源文件/);
  assert.match(zh['references.reload.confirm'], /最新保存版本/);
  assert.match(zh['references.reload.confirm'], /回滚/);
  assert.match(zh['references.reload.confirm'], /保持不变/);
  assert.match(zh['references.reload.confirm'], /撤销/);
  assert.match(en['references.reload.success'], /row was kept/i);
  assert.match(zh['references.reload.success'], /参照行保留/);

  assert.match(en['references.change_path.confirm'], /resolves/i);
  assert.match(en['references.change_path.confirm'], /new source/i);
  assert.match(en['references.change_path.confirm'], /only after that succeeds/i);
  assert.match(en['references.change_path.confirm'], /old path/i);
  assert.match(en['references.change_path.confirm'], /failure/i);
  assert.match(en['references.change_path.confirm'], /unchanged/i);
  assert.match(en['references.change_path.confirm'], /Undo restores/i);
  assert.match(zh['references.change_path.confirm'], /解析/);
  assert.match(zh['references.change_path.confirm'], /新源/);
  assert.match(zh['references.change_path.confirm'], /成功/);
  assert.match(zh['references.change_path.confirm'], /原路径/);
  assert.match(zh['references.change_path.confirm'], /失败/);
  assert.match(zh['references.change_path.confirm'], /保持不变/);
  assert.match(zh['references.change_path.confirm'], /撤销/);
  assert.match(en['references.change_path.success'], /row was kept/i);
  assert.match(zh['references.change_path.success'], /引用行保留/);

  assert.match(en['references.unload.confirm'], /row/i);
  assert.match(en['references.unload.confirm'], /block definitions?/i);
  assert.match(en['references.unload.confirm'], /layers?/i);
  assert.match(en['references.unload.confirm'], /keeps/i);
  assert.match(en['references.unload.confirm'], /hides/i);
  assert.match(en['references.unload.confirm'], /instances/i);
  assert.match(en['references.unload.confirm'], /undo/i);
  assert.match(en['references.unload.confirm'], /restores/i);
  assert.match(zh['references.unload.confirm'], /保留/);
  assert.match(zh['references.unload.confirm'], /块定义/);
  assert.match(zh['references.unload.confirm'], /图层/);
  assert.match(zh['references.unload.confirm'], /隐藏/);
  assert.match(zh['references.unload.confirm'], /实例/);
  assert.match(zh['references.unload.confirm'], /撤销/);
  assert.match(zh['references.unload.confirm'], /恢复/);
  assert.match(en['references.unload.success'], /row was kept/i);
  assert.match(zh['references.unload.success'], /参照行保留/);

  assert.match(en['references.change_path.new_path_hint'], /quoted/i);
  assert.match(en['references.change_path.new_path_hint'], /case/i);
  assert.match(en['references.change_path.new_path_hint'], /spaces/i);
  assert.match(zh['references.change_path.new_path_hint'], /引号/);
  assert.match(zh['references.change_path.new_path_hint'], /大小写/);
  assert.match(zh['references.change_path.new_path_hint'], /空格/);
  assert.match(en['references.change_path.refusal.control_path'], /control characters/i);
  assert.match(en['references.change_path.refusal.unquotable_path'], /quote/i);
  assert.match(zh['references.change_path.refusal.control_path'], /控制字符/);
  assert.match(zh['references.change_path.refusal.unquotable_path'], /双引号/);
  for (const key of [
    'references.detach.refusal.invalid_name',
    'references.reload.refusal.invalid_name',
    'references.change_path.refusal.invalid_name',
    'references.unload.refusal.invalid_name',
  ] as const) {
    assert.match(en[key], /cannot be quoted for the command/i, key);
    assert.match(zh[key], /无法在命令中引用/, key);
  }
  for (const key of [
    'references.detach.refusal.missing_row',
    'references.reload.refusal.missing_row',
    'references.change_path.refusal.missing_row',
    'references.unload.refusal.missing_row',
  ] as const) {
    assert.match(en[key], /no longer in the references list/i, key);
    assert.match(en[key], /nothing was sent/i, key);
    assert.match(zh[key], /未发送命令/, key);
  }
});

test('PDF Options copy states read-only truths and unavailable rows', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');

  assert.match(en['pdf_options.context_note'], /\.pdf target only/i);
  assert.match(en['pdf_options.context_note'], /save dialog/i);
  assert.match(en['pdf_options.context_note'], /SVG and PDF/i);
  assert.match(zh['pdf_options.context_note'], /\.pdf 目标/);
  assert.match(zh['pdf_options.context_note'], /保存对话框/);
  assert.match(zh['pdf_options.context_note'], /SVG 或 PDF/);
  assert.match(en['pdf_options.read_only_note'], /read-only/i);
  assert.match(en['pdf_options.read_only_note'], /Include layer information/i);
  assert.match(en['pdf_options.read_only_note'], /global PDF option/i);
  assert.match(zh['pdf_options.read_only_note'], /只读/);
  assert.match(zh['pdf_options.read_only_note'], /包括图层信息/);
  assert.match(zh['pdf_options.read_only_note'], /全局 PDF 选项/);
  assert.equal(en['pdf_options.state.fixed'], 'Fixed');
  assert.equal(zh['pdf_options.state.fixed'], '固定');
  assert.equal(en['pdf_options.state.pending'], 'Unavailable');
  assert.equal(zh['pdf_options.state.pending'], '不可用');

  assert.match(en['pdf_options.reason.show_results_pending'], /PDF viewer/i);
  assert.match(en['pdf_options.reason.show_results_pending'], /does not launch/i);
  assert.match(zh['pdf_options.reason.show_results_pending'], /PDF 查看器/);
  assert.match(zh['pdf_options.reason.show_results_pending'], /不启动/);
  assert.match(en['pdf_options.reason.vector_quality_pending'], /resolution-independent/i);
  assert.match(en['pdf_options.reason.vector_quality_pending'], /quality setting/i);
  assert.match(zh['pdf_options.reason.vector_quality_pending'], /分辨率无关/);
  assert.match(zh['pdf_options.reason.vector_quality_pending'], /质量设置/);
  assert.match(en['pdf_options.reason.raster_image_quality_pending'], /raster-image path/i);
  assert.match(en['pdf_options.reason.raster_image_quality_pending'], /unsupported/i);
  assert.match(zh['pdf_options.reason.raster_image_quality_pending'], /光栅图像路径/);
  assert.match(zh['pdf_options.reason.raster_image_quality_pending'], /不支持/);
  assert.match(en['pdf_options.reason.merge_overwrite'], /Lines overwrite/i);
  assert.match(en['pdf_options.reason.merge_overwrite'], /document order/i);
  assert.match(en['pdf_options.reason.merge_overwrite'], /Lines merge is unavailable/i);
  assert.match(zh['pdf_options.reason.merge_overwrite'], /直线覆盖/);
  assert.match(zh['pdf_options.reason.merge_overwrite'], /文档顺序/);
  assert.match(zh['pdf_options.reason.merge_overwrite'], /不提供直线合并/);
  assert.match(en['pdf_options.reason.hyperlinks_pending'], /hyperlink objects/i);
  assert.match(zh['pdf_options.reason.hyperlinks_pending'], /超链接对象/);
  assert.match(en['pdf_options.reason.bookmarks_pending'], /bookmarks/i);
  assert.match(en['pdf_options.reason.bookmarks_pending'], /named views/i);
  assert.match(zh['pdf_options.reason.bookmarks_pending'], /书签/);
  assert.match(zh['pdf_options.reason.bookmarks_pending'], /命名视图/);
  assert.match(en['pdf_options.reason.layers_unavailable'], /disabled/i);
  assert.match(en['pdf_options.reason.layers_unavailable'], /preference/i);
  assert.match(zh['pdf_options.reason.layers_unavailable'], /禁用/);
  assert.match(zh['pdf_options.reason.layers_unavailable'], /首选项/);
  assert.match(en['pdf_options.error.not_saved'], /not saved/i);
  assert.match(en['pdf_options.error.not_saved'], /confirmed value/i);
  assert.match(zh['pdf_options.error.not_saved'], /未能保存/);
  assert.match(zh['pdf_options.error.not_saved'], /已确认的值/);
  assert.match(en['pdf_options.error.not_reported'], /could not be confirmed/i);
  assert.match(en['pdf_options.error.not_reported'], /not reported/i);
  assert.match(zh['pdf_options.error.not_reported'], /未能确认/);
  assert.match(zh['pdf_options.error.not_reported'], /未报告/);
});

test('multiline style copy keeps the supported MLSTYLE/MLINE paths and unavailable fields', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');

  assert.match(en['ml_style.hint'], /16 styles/i);
  assert.match(en['ml_style.hint'], /MLSTYLE SET/);
  assert.match(en['ml_style.hint'], /\.ymodel/);
  assert.match(en['ml_style.hint'], /unavailable/i);
  assert.match(zh['ml_style.hint'], /16 个样式/);
  assert.match(zh['ml_style.hint'], /MLSTYLE SET/);
  assert.match(zh['ml_style.hint'], /\.ymodel/);
  assert.match(zh['ml_style.hint'], /不可用/);
  assert.match(en['ml_style.description_pending'], /description field/i);
  assert.match(zh['ml_style.description_pending'], /说明字段/);
  assert.match(en['ml_style.help_pending'], /Help is unavailable/i);
  assert.match(zh['ml_style.help_pending'], /不提供帮助/);
  assert.match(en['ml_style.note.spacing_map'], /one spacing/i);
  assert.match(en['ml_style.note.spacing_map'], /element table/i);
  assert.match(zh['ml_style.note.spacing_map'], /一个间距/);
  assert.match(zh['ml_style.note.spacing_map'], /单元表/);
  assert.match(en['ml_style.pending.rename'], /Renaming styles is unavailable/i);
  assert.match(zh['ml_style.pending.rename'], /重命名样式不可用/);
  assert.match(en['ml_style.pending.delete'], /Deleting styles is unavailable/i);
  assert.match(zh['ml_style.pending.delete'], /删除样式不可用/);
  assert.match(en['ml_style.pending.load_save'], /style libraries is unavailable/i);
  assert.match(zh['ml_style.pending.load_save'], /样式库的加载与保存不可用/);
  assert.match(en['ml_style.pending.caps'], /outer arc/i);
  assert.match(en['ml_style.pending.caps'], /unavailable/i);
  assert.match(zh['ml_style.pending.caps'], /端头/);
  assert.match(zh['ml_style.pending.caps'], /外弧/);
  assert.match(en['ml_style.pending.fill'], /Fill and display joints are unavailable/i);
  assert.match(zh['ml_style.pending.fill'], /填充与显示接头不可用/);
  assert.match(en['ml_style.pending.elements'], /element table/i);
  assert.match(en['ml_style.pending.elements'], /one spacing/i);
  assert.match(zh['ml_style.pending.elements'], /单元表/);
  assert.match(zh['ml_style.pending.elements'], /一个间距/);
  assert.match(en['ml_style.pending.field'], /disabled reference/i);
  assert.match(zh['ml_style.pending.field'], /禁用参考/);
});

test('block-attribute copy keeps real writes and names the unavailable controls', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');

  assert.match(en['block_attribute.pending.hint'], /control is unavailable/i);
  assert.match(zh['block_attribute.pending.hint'], /控件不可用/);
  assert.match(en['block_attribute.empty.no_report'], /Block-attribute data is not available/i);
  assert.match(zh['block_attribute.empty.no_report'], /未读取到块属性数据/);
  assert.match(en['block_attribute.manager.pending'], /Help is unavailable/i);
  assert.match(en['block_attribute.manager.pending'], /Select block/i);
  assert.match(en['block_attribute.manager.pending'], /BATTMAN APPLY/);
  assert.match(en['block_attribute.manager.pending'], /ATTSYNC/);
  assert.match(zh['block_attribute.manager.pending'], /帮助不可用/);
  assert.match(zh['block_attribute.manager.pending'], /选择块/);
  assert.match(zh['block_attribute.manager.pending'], /BATTMAN APPLY/);
  assert.match(zh['block_attribute.manager.pending'], /ATTSYNC/);
  assert.match(en['block_attribute.settings.disabled_hint'], /control is unavailable/i);
  assert.match(zh['block_attribute.settings.disabled_hint'], /控件不可用/);
  assert.match(en['block_attribute.settings.pending'], /Select All\/Clear All/i);
  assert.match(en['block_attribute.settings.pending'], /ATTDISP/);
  assert.match(en['block_attribute.settings.pending'], /unavailable/i);
  assert.match(zh['block_attribute.settings.pending'], /全选\/全部清除/);
  assert.match(zh['block_attribute.settings.pending'], /ATTDISP/);
  assert.match(zh['block_attribute.settings.pending'], /不可用/);
  assert.match(en['block_attribute.editor.pending'], /Select block/i);
  assert.match(en['block_attribute.editor.pending'], /Plot style/i);
  assert.match(en['block_attribute.editor.pending'], /Help are unavailable/i);
  assert.match(zh['block_attribute.editor.pending'], /选择块/);
  assert.match(zh['block_attribute.editor.pending'], /打印样式/);
  assert.match(zh['block_attribute.editor.pending'], /帮助不可用/);
  assert.match(en['block_attribute.editor.pending.properties'], /Plot style is unavailable/i);
  assert.match(en['block_attribute.editor.pending.properties'], /layer, color, linetype and lineweight can be written/i);
  assert.match(zh['block_attribute.editor.pending.properties'], /打印样式不可用/);
  assert.match(zh['block_attribute.editor.pending.properties'], /图层、颜色、线型与线宽均可写入/);
  assert.match(en['block_attribute.editor.no_text_data'], /text options are unavailable/i);
  assert.match(en['block_attribute.editor.no_text_data'], /not available/i);
  assert.match(zh['block_attribute.editor.no_text_data'], /文字选项不可用/);
  assert.match(en['block_attribute.editor.no_properties_data'], /lineweight are unavailable/i);
  assert.match(zh['block_attribute.editor.no_properties_data'], /线宽不可用/);
  assert.match(en['block_attribute.manager.apply_unavailable'], /Apply changes to existing references/i);
  assert.match(en['block_attribute.manager.apply_unavailable'], /Apply is unavailable/i);
  assert.match(zh['block_attribute.manager.apply_unavailable'], /将更改应用到现有参照/);
  assert.match(zh['block_attribute.manager.apply_unavailable'], /应用不可用/);
  assert.match(en['block_attribute.settings.apply_existing_unavailable'], /Apply changes to existing references/i);
  assert.match(en['block_attribute.settings.apply_existing_unavailable'], /not available/i);
  assert.match(zh['block_attribute.settings.apply_existing_unavailable'], /将更改应用到现有参照/);
  assert.match(zh['block_attribute.settings.apply_existing_unavailable'], /未读取到/);
});

test('UCS manager copy keeps immediate actions, preset limits and icon state boundaries', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');

  assert.match(en['ucs_manager.ok_note'], /take effect immediately/i);
  assert.match(en['ucs_manager.ok_note'], /no staged apply or undo/i);
  assert.match(zh['ucs_manager.ok_note'], /立即生效/);
  assert.match(zh['ucs_manager.ok_note'], /没有暂存应用或撤销/);
  assert.match(en['ucs_manager.pending.orthographic'], /Depth values/i);
  assert.match(en['ucs_manager.pending.orthographic'], /Relative to/i);
  assert.match(en['ucs_manager.pending.orthographic'], /unavailable/i);
  assert.match(en['ucs_manager.pending.orthographic'], /depth 0/i);
  assert.match(zh['ucs_manager.pending.orthographic'], /深度/);
  assert.match(zh['ucs_manager.pending.orthographic'], /相对于/);
  assert.match(zh['ucs_manager.pending.orthographic'], /不可用/);
  assert.match(en['ucs_manager.pending.settings'], /UCS settings are unavailable/i);
  assert.match(en['ucs_manager.pending.settings'], /reference defaults/i);
  assert.match(zh['ucs_manager.pending.settings'], /UCS 设置不可用/);
  assert.match(zh['ucs_manager.pending.settings'], /参考默认值/);
  assert.match(en['ucs_manager.pending.rename'], /Renaming a named UCS is unavailable/i);
  assert.match(zh['ucs_manager.pending.rename'], /重命名命名 UCS 不可用/);
  assert.match(en['ucs_manager.details_relative_note'], /Relative To is always World/i);
  assert.match(en['ucs_manager.details_relative_note'], /UCSBASE/);
  assert.match(en['ucs_manager.details_relative_note'], /not supported/i);
  assert.match(zh['ucs_manager.details_relative_note'], /始终为世界坐标系/);
  assert.match(zh['ucs_manager.details_relative_note'], /UCSBASE/);
  assert.match(zh['ucs_manager.details_relative_note'], /不支持/);
  assert.match(en['ucs_manager.ortho_note'], /world origin/i);
  assert.match(en['ucs_manager.ortho_note'], /depth 0/i);
  assert.match(en['ucs_manager.ortho_note'], /UCS command/i);
  assert.match(en['ucs_manager.ortho_note'], /active UCS/i);
  assert.match(zh['ucs_manager.ortho_note'], /世界原点/);
  assert.match(zh['ucs_manager.ortho_note'], /深度 0/);
  assert.match(zh['ucs_manager.ortho_note'], /UCS 命令/);
  assert.match(zh['ucs_manager.ortho_note'], /实际 UCS/);
  assert.match(en['ucs_manager.pending.ortho_menu'], /Reset and Depth are unavailable/i);
  assert.match(zh['ucs_manager.pending.ortho_menu'], /重置与深度不可用/);
  assert.match(en['ucs_manager.settings.icon_note'], /UCSICON ON\/OFF/);
  assert.match(en['ucs_manager.settings.icon_note'], /other icon options are unavailable/i);
  assert.match(zh['ucs_manager.settings.icon_note'], /UCSICON ON\/OFF/);
  assert.match(zh['ucs_manager.settings.icon_note'], /其余图标选项不可用/);
  assert.match(en['ucs_manager.details_preset_note'], /preset plane definition values/i);
  assert.match(en['ucs_manager.details_preset_note'], /active UCS/i);
  assert.match(zh['ucs_manager.details_preset_note'], /预设平面的定义值/);
  assert.match(zh['ucs_manager.details_preset_note'], /当前 UCS/);
  assert.match(en['ucs_manager.settings.icon_unreadable'], /icon state is not available/i);
  assert.match(en['ucs_manager.settings.icon_unreadable'], /read-only/i);
  assert.match(zh['ucs_manager.settings.icon_unreadable'], /未读取到 UCS 图标状态/);
  assert.match(zh['ucs_manager.settings.icon_unreadable'], /只读/);
});
