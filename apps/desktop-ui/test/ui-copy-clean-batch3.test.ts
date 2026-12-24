// layers.* and properties.* copy must state real behaviour and limits without
// development wording (internal hosts, cad_status/cad_layers, "not modelled",
// "pending" or "this build").
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog } from './helpers.ts';

const KEYS = [
  // layers.* (24)
  'layers.frozen.hint',
  'layers.states.restore_mask_unsupported_host',
  'layers.columns.help_pending',
  'layers.menu.pending.reset_xref_layer_properties',
  'layers.menu.pending.reconcile_layer',
  'layers.menu.pending.new_layer_frozen_in_all_viewports',
  'layers.menu.pending.isolate_selected_layers',
  'layers.menu.pending.merge_selected_layers_to',
  'layers.attribute_dialog.help_pending',
  'layers.linetype_dialog.current_missing',
  'layers.linetype_dialog.load_pending',
  'layers.linetype_dialog.pending_note',
  'layers.lineweight_dialog.current_missing',
  'layers.states.update_unconfirmed',
  'layers.columns.pending.plot_style',
  'layers.columns.pending.new_vp_freeze',
  'layers.columns.pending.viewport_columns',
  'layers.columns.pending.description',
  'layers.states.export_unconfirmed',
  'layers.states.import_unconfirmed',
  'layers.states.rename_unconfirmed',
  'layers.states.save_unconfirmed',
  'layers.error.vp.unconfirmed',
  'layers.columns.pending.vp_freeze',
  // properties.* (15)
  'properties.quick_select.hint',
  'properties.quick_select.quote_unsupported',
  'properties.current.hint',
  'properties.current.misc_hint',
  'properties.current.view_hint',
  'properties.quick_select.unmodeled',
  'properties.quick_select.property_unmodeled',
  'properties.quick_select.object_type_hint',
  'properties.quick_select.pick_objects_pending',
  'properties.quick_select.value_hint',
  'properties.quick_select.append_disabled_hint',
  'properties.selected.unmodelled_note',
  'properties.topbar.pickadd_pending',
  'properties.topbar.select_objects_pending',
  'properties.topbar.pending_note',
] as const;

const DEV_COPY =
  /尚未实现|未实现|未建模|未接线|宿主|本构建|本宿主|本版本|\bpending\b|not implemented|not modeled|not modelled|not wired|\bhost\b|ADR-|ADR\b|cad_status|cad_layers|this build/i;

test('the layers/properties copy keys exist in both catalogs without development wording', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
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

test('layer freeze, restore mask and unavailable layer-menu copy keep the real limits', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.match(zh['layers.frozen.hint'], /相同的可见性路径/);
  assert.match(zh['layers.frozen.hint'], /其他冻结规则暂不支持/);
  assert.match(zh['layers.frozen.hint'], /解冻/);
  assert.match(en['layers.frozen.hint'], /same visibility path/i);
  assert.match(en['layers.frozen.hint'], /other freeze rules are not supported/i);
  assert.match(en['layers.frozen.hint'], /unfreeze/i);
  assert.match(zh['layers.states.restore_mask_unsupported_host'], /恢复掩码/);
  assert.match(zh['layers.states.restore_mask_unsupported_host'], /勾选的特性/);
  assert.match(zh['layers.states.restore_mask_unsupported_host'], /全选/);
  assert.match(zh['layers.states.restore_mask_unsupported_host'], /完整恢复/);
  assert.match(en['layers.states.restore_mask_unsupported_host'], /restore mask/i);
  assert.match(en['layers.states.restore_mask_unsupported_host'], /checked properties/i);
  assert.match(en['layers.states.restore_mask_unsupported_host'], /keep all properties checked/i);
  assert.match(en['layers.states.restore_mask_unsupported_host'], /full restore/i);
  assert.match(zh['layers.columns.help_pending'], /此列暂无帮助内容/);
  assert.match(en['layers.columns.help_pending'], /No help content is available for this column/);
  assert.match(zh['layers.menu.pending.reset_xref_layer_properties'], /暂不可用/);
  assert.match(zh['layers.menu.pending.reset_xref_layer_properties'], /外部参照图层特性/);
  assert.match(en['layers.menu.pending.reset_xref_layer_properties'], /xref layer properties are not supported/);
  assert.match(zh['layers.menu.pending.reconcile_layer'], /协调外部参照图层/);
  assert.match(en['layers.menu.pending.reconcile_layer'], /reconciling xref layers is not supported/);
  assert.match(zh['layers.menu.pending.new_layer_frozen_in_all_viewports'], /所有视口/);
  assert.match(zh['layers.menu.pending.new_layer_frozen_in_all_viewports'], /逐视口冻结覆盖/);
  assert.match(zh['layers.menu.pending.new_layer_frozen_in_all_viewports'], /不会创建图层/);
  assert.match(en['layers.menu.pending.new_layer_frozen_in_all_viewports'], /frozen in all viewports/);
  assert.match(en['layers.menu.pending.new_layer_frozen_in_all_viewports'], /per-viewport freeze overrides/);
  assert.match(en['layers.menu.pending.new_layer_frozen_in_all_viewports'], /creates no layer/);
  assert.match(zh['layers.menu.pending.isolate_selected_layers'], /隔离图层/);
  assert.match(en['layers.menu.pending.isolate_selected_layers'], /isolating layers/);
  assert.match(zh['layers.menu.pending.merge_selected_layers_to'], /合并图层/);
  assert.match(en['layers.menu.pending.merge_selected_layers_to'], /merging layers/);
});

test('layer dialogs, states and pending columns keep their real boundaries', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.match(zh['layers.attribute_dialog.help_pending'], /此对话框暂无帮助内容/);
  assert.match(en['layers.attribute_dialog.help_pending'], /No help content is available for this dialog/);
  assert.match(zh['layers.linetype_dialog.current_missing'], /当前线型/);
  assert.match(zh['layers.linetype_dialog.current_missing'], /\{value\}/);
  assert.match(zh['layers.linetype_dialog.current_missing'], /可用的线型选项/);
  assert.match(en['layers.linetype_dialog.current_missing'], /current linetype/);
  assert.match(en['layers.linetype_dialog.current_missing'], /\{value\}/);
  assert.match(en['layers.linetype_dialog.current_missing'], /available linetype options/);
  assert.match(zh['layers.linetype_dialog.load_pending'], /\.lin/);
  assert.match(zh['layers.linetype_dialog.load_pending'], /无法解析或加载/);
  assert.match(en['layers.linetype_dialog.load_pending'], /\.lin linetype libraries cannot be parsed or loaded/);
  assert.match(zh['layers.linetype_dialog.pending_note'], /加载或重载线型/);
  assert.match(zh['layers.linetype_dialog.pending_note'], /\.lin/);
  assert.match(zh['layers.linetype_dialog.pending_note'], /保持禁用/);
  assert.match(en['layers.linetype_dialog.pending_note'], /Load or Reload Linetypes/);
  assert.match(en['layers.linetype_dialog.pending_note'], /\.lin linetype libraries cannot currently be parsed/);
  assert.match(en['layers.linetype_dialog.pending_note'], /stay disabled/);
  assert.match(zh['layers.lineweight_dialog.current_missing'], /当前线宽/);
  assert.match(zh['layers.lineweight_dialog.current_missing'], /\{value\}/);
  assert.match(zh['layers.lineweight_dialog.current_missing'], /可用的线宽选项/);
  assert.match(en['layers.lineweight_dialog.current_missing'], /current lineweight/);
  assert.match(en['layers.lineweight_dialog.current_missing'], /\{value\}/);
  assert.match(en['layers.lineweight_dialog.current_missing'], /available lineweight options/);
  assert.match(zh['layers.states.update_unconfirmed'], /最新图层状态/);
  assert.match(en['layers.states.update_unconfirmed'], /newest layer state/);
  assert.match(zh['layers.states.export_unconfirmed'], /写入的字节数/);
  assert.match(zh['layers.states.export_unconfirmed'], /图层状态/);
  assert.match(en['layers.states.export_unconfirmed'], /bytes written/);
  assert.match(en['layers.states.export_unconfirmed'], /state is no longer listed/);
  assert.match(zh['layers.states.import_unconfirmed'], /最新的图层状态/);
  assert.match(en['layers.states.import_unconfirmed'], /imported state is not listed as the newest layer state/);
  assert.match(zh['layers.states.rename_unconfirmed'], /原位/);
  assert.match(zh['layers.states.rename_unconfirmed'], /图层数/);
  assert.match(zh['layers.states.rename_unconfirmed'], /元数据/);
  assert.match(en['layers.states.rename_unconfirmed'], /in place/);
  assert.match(en['layers.states.rename_unconfirmed'], /layer count or metadata/);
  assert.match(zh['layers.states.save_unconfirmed'], /最新状态/);
  assert.match(zh['layers.states.save_unconfirmed'], /恢复掩码/);
  assert.match(en['layers.states.save_unconfirmed'], /newest state/);
  assert.match(en['layers.states.save_unconfirmed'], /restore mask/);
  assert.match(zh['layers.error.vp.unconfirmed'], /视口命令已被接收/);
  assert.match(zh['layers.error.vp.unconfirmed'], /视口覆盖状态/);
  assert.match(zh['layers.error.vp.unconfirmed'], /其它布局/);
  assert.match(zh['layers.error.vp.unconfirmed'], /冻结/);
  assert.match(en['layers.error.vp.unconfirmed'], /viewport command was accepted/);
  assert.match(en['layers.error.vp.unconfirmed'], /viewport override state/);
  assert.match(en['layers.error.vp.unconfirmed'], /another layout/);
  assert.match(en['layers.error.vp.unconfirmed'], /frozen/);
  assert.match(zh['layers.columns.pending.plot_style'], /打印样式列/);
  assert.match(en['layers.columns.pending.plot_style'], /plot-style column/);
  assert.match(zh['layers.columns.pending.new_vp_freeze'], /新视口冻结/);
  assert.match(zh['layers.columns.pending.new_vp_freeze'], /逐视口冻结覆盖/);
  assert.match(zh['layers.columns.pending.new_vp_freeze'], /不会保存/);
  assert.match(en['layers.columns.pending.new_vp_freeze'], /default-for-new-viewports/);
  assert.match(en['layers.columns.pending.new_vp_freeze'], /not saved/);
  assert.match(en['layers.columns.pending.new_vp_freeze'], /per-viewport freeze overrides/);
  assert.match(zh['layers.columns.pending.viewport_columns'], /颜色/);
  assert.match(zh['layers.columns.pending.viewport_columns'], /线型/);
  assert.match(zh['layers.columns.pending.viewport_columns'], /线宽/);
  assert.match(zh['layers.columns.pending.viewport_columns'], /透明度/);
  assert.match(zh['layers.columns.pending.viewport_columns'], /打印样式/);
  assert.match(zh['layers.columns.pending.viewport_columns'], /视口冻结覆盖/);
  assert.match(en['layers.columns.pending.viewport_columns'], /colour, linetype, lineweight, transparency and plot-style/);
  assert.match(en['layers.columns.pending.viewport_columns'], /drawing-wide viewport freeze override/);
  assert.match(zh['layers.columns.pending.description'], /说明列/);
  assert.match(en['layers.columns.pending.description'], /description column/);
  assert.match(zh['layers.columns.pending.vp_freeze'], /任一视口/);
  assert.match(zh['layers.columns.pending.vp_freeze'], /视口替代过滤器/);
  assert.match(zh['layers.columns.pending.vp_freeze'], /当前视口的冻结值/);
  assert.match(en['layers.columns.pending.vp_freeze'], /any viewport/);
  assert.match(en['layers.columns.pending.vp_freeze'], /Viewport Overrides/);
  assert.match(en['layers.columns.pending.vp_freeze'], /current viewport's freeze value/);
});

test('Quick Select copy keeps the unavailable controls and the QSELECT grammar limits', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.match(zh['properties.quick_select.hint'], /QSELECT 命令行/);
  assert.match(zh['properties.quick_select.hint'], /匹配与拒绝/);
  assert.match(en['properties.quick_select.hint'], /QSELECT command line/);
  assert.match(en['properties.quick_select.hint'], /matching and refusals/);
  assert.match(zh['properties.quick_select.quote_unsupported'], /双引号/);
  assert.match(zh['properties.quick_select.quote_unsupported'], /不支持转义/);
  assert.match(en['properties.quick_select.quote_unsupported'], /double quote/);
  assert.match(en['properties.quick_select.quote_unsupported'], /no escape/);
  assert.equal(zh['properties.quick_select.unmodeled'], '不可用');
  assert.equal(en['properties.quick_select.unmodeled'], 'Unavailable');
  assert.match(zh['properties.quick_select.property_unmodeled'], /不可选择/);
  assert.match(en['properties.quick_select.property_unmodeled'], /cannot be selected/);
  assert.match(zh['properties.quick_select.object_type_hint'], /“特性 > 对象类型”/);
  assert.match(en['properties.quick_select.object_type_hint'], /Properties > Object type/);
  assert.match(zh['properties.quick_select.pick_objects_pending'], /对话框内拾取对象/);
  assert.match(en['properties.quick_select.pick_objects_pending'], /Picking objects from inside the dialog/);
  assert.match(zh['properties.quick_select.value_hint'], /候选列表/);
  assert.match(zh['properties.quick_select.value_hint'], /输入框而非下拉/);
  assert.match(en['properties.quick_select.value_hint'], /per-property value list/);
  assert.match(en['properties.quick_select.value_hint'], /text field, not a dropdown/);
  assert.match(zh['properties.quick_select.append_disabled_hint'], /APPEND 或 EXCLUDE/);
  assert.match(en['properties.quick_select.append_disabled_hint'], /APPEND or EXCLUDE/);
});

test('current properties, selected-note and topbar copy state their real sources and groups', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.match(zh['properties.current.hint'], /当前图形中的真实设置/);
  assert.match(zh['properties.current.hint'], /COLOR\/CECOLOR/);
  assert.match(zh['properties.current.hint'], /CETRANSPARENCY/);
  assert.match(zh['properties.current.hint'], /之后创建/);
  assert.match(en['properties.current.hint'], /current drawing/);
  assert.match(en['properties.current.hint'], /COLOR\/CECOLOR/);
  assert.match(en['properties.current.hint'], /CETRANSPARENCY/);
  assert.match(en['properties.current.hint'], /next created entity/);
  for (const term of ['三维可视化', '打印样式', '厚度', 'UCS 图标位于原点', 'UCS 每个视口']) {
    assert.ok(zh['properties.current.misc_hint'].includes(term), `zh-CN misc hint names ${term}`);
  }
  for (const term of ['3D Visualization', 'Plot style', 'Thickness', 'UCS icon at origin', 'UCS per viewport']) {
    assert.ok(en['properties.current.misc_hint'].includes(term), `en misc hint names ${term}`);
  }
  assert.match(zh['properties.current.misc_hint'], /当前不提供/);
  assert.match(en['properties.current.misc_hint'], /not available/);
  assert.match(zh['properties.current.view_hint'], /中心 X\/Y\/Z/);
  assert.match(zh['properties.current.view_hint'], /相机目标点/);
  assert.match(zh['properties.current.view_hint'], /未报告/);
  assert.match(en['properties.current.view_hint'], /Center X\/Y\/Z/);
  assert.match(en['properties.current.view_hint'], /camera target/);
  assert.match(en['properties.current.view_hint'], /not reported/);
  for (const term of ['打印样式', '超链接', '厚度', '三维可视化', '材质']) {
    assert.ok(zh['properties.selected.unmodelled_note'].includes(term), `zh-CN selected note names ${term}`);
  }
  for (const term of ['Plot style', 'Hyperlink', 'Thickness', '3D Visualization', 'Material']) {
    assert.ok(en['properties.selected.unmodelled_note'].includes(term), `en selected note names ${term}`);
  }
  assert.match(zh['properties.topbar.pickadd_pending'], /PICKADD 系统变量/);
  assert.match(zh['properties.topbar.pickadd_pending'], /已禁用/);
  assert.match(en['properties.topbar.pickadd_pending'], /PICKADD/);
  assert.match(en['properties.topbar.pickadd_pending'], /toggle is disabled/);
  assert.match(zh['properties.topbar.select_objects_pending'], /绘图区点击或拖框选择对象/);
  assert.match(zh['properties.topbar.select_objects_pending'], /按钮保持禁用/);
  assert.match(en['properties.topbar.select_objects_pending'], /clicking or dragging a box/);
  assert.match(en['properties.topbar.select_objects_pending'], /button stays disabled/);
  assert.match(zh['properties.topbar.pending_note'], /面板内选择模式/);
  assert.match(zh['properties.topbar.pending_note'], /绘图区选择对象/);
  assert.match(zh['properties.topbar.pending_note'], /按钮保持禁用/);
  assert.match(en['properties.topbar.pending_note'], /palette selection mode/);
  assert.match(en['properties.topbar.pending_note'], /stays disabled/);
});
