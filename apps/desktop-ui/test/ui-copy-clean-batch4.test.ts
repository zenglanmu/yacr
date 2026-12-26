// Fourth batch of user-visible copy cleanup: layers/properties leftovers,
// drawing, object-selection filters and layout. The catalogs must state the
// real behaviour and limits without development wording (internal hosts,
// "not modelled", "pending", "this build").
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog } from './helpers.ts';

const KEYS = [
  // layers.* (4)
  'layers.error.layer.property.unsupported',
  'layers.menu.pending.change_description',
  'layers.menu.pending.remove_from_group_filter',
  'layers.menu.pending.show_filters_in_layer_list',
  // properties.* (2)
  'properties.quick_select.help_pending',
  'properties.quick_select.properties_extra',
  // drawing.* (9)
  'drawing.bom_panel.rollup_hint',
  'drawing.item.smart_dimension.hint',
  'drawing.pending.bom',
  'drawing.pending.model_items',
  'drawing.pending.projected_view',
  'drawing.pending.properties',
  'drawing.pending.smart_dimension',
  'drawing.pending.weld_symbol',
  'drawing.sheets.hint',
  // selection_filter.* (10)
  'selection_filter.apply_hint',
  'selection_filter.axis_hint',
  'selection_filter.builder_hint',
  'selection_filter.error.quote',
  'selection_filter.error.value_required',
  'selection_filter.help_pending',
  'selection_filter.named_hint',
  'selection_filter.pending.hint',
  'selection_filter.pending.note',
  'selection_filter.value_hint',
  // layout.* (10)
  'layout.menu.pending.dock',
  'layout.menu.pending.drafting_standard_setup',
  'layout.menu.pending.export_to_model',
  'layout.menu.pending.from_template',
  'layout.menu.pending.import_as_sheet',
  'layout.menu.pending.move_or_copy',
  'layout.menu.pending.publish_selected',
  'layout.menu.pending.select_all_layouts',
  'layout.scale_control_unavailable',
  'layout.scale_unavailable',
] as const;

const DEV_COPY =
  /尚未实现|未实现|未建模|未接线|宿主|本构建|本宿主|本版本|\bpending\b|not implemented|not modeled|not modelled|not wired|\bhost\b|ADR-|ADR\b|cad_status|cad_layers|this build|占位|placeholder/i;

test('the batch-4 copy keys exist in both catalogs without development wording', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(KEYS.length, 35);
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
  assert.deepEqual([...zh['drawing.bom_panel.rollup_hint'].matchAll(placeholder)].map(match => match[1]), ['sources']);
});

test('layer and Quick Select leftovers keep their real limits', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.match(zh['layers.error.layer.property.unsupported'], /无法保存/);
  assert.match(zh['layers.error.layer.property.unsupported'], /图层特性/);
  assert.match(en['layers.error.layer.property.unsupported'], /cannot be saved/);
  assert.match(en['layers.error.layer.property.unsupported'], /layer attribute/);
  assert.match(zh['layers.menu.pending.change_description'], /说明属性/);
  assert.match(zh['layers.menu.pending.change_description'], /未做任何更改/);
  assert.match(en['layers.menu.pending.change_description'], /description attribute/);
  assert.match(en['layers.menu.pending.change_description'], /nothing is changed/);
  assert.match(zh['layers.menu.pending.remove_from_group_filter'], /图层组过滤器/);
  assert.match(en['layers.menu.pending.remove_from_group_filter'], /layer group filters/);
  assert.match(zh['layers.menu.pending.show_filters_in_layer_list'], /逐图层的过滤器归属/);
  assert.match(zh['layers.menu.pending.show_filters_in_layer_list'], /图层列表/);
  assert.match(en['layers.menu.pending.show_filters_in_layer_list'], /per-layer filter membership/);
  assert.match(en['layers.menu.pending.show_filters_in_layer_list'], /layer list/);
  assert.match(zh['properties.quick_select.help_pending'], /快速选择帮助/);
  assert.match(zh['properties.quick_select.help_pending'], /不可用/);
  assert.match(en['properties.quick_select.help_pending'], /Quick Select Help/);
  assert.match(en['properties.quick_select.help_pending'], /not available/);
  assert.equal(zh['properties.quick_select.properties_extra'], '其他特性');
  assert.equal(en['properties.quick_select.properties_extra'], 'Other properties');
});

test('drawing copy keeps LINE/CIRCLE/ARC smart dimensions, roll-up limits and unavailable features', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.match(zh['drawing.bom_panel.rollup_hint'], /只读汇总/);
  assert.match(zh['drawing.bom_panel.rollup_hint'], /派生列/);
  assert.match(zh['drawing.bom_panel.rollup_hint'], /逐源数量/);
  assert.match(zh['drawing.bom_panel.rollup_hint'], /\{sources\}/);
  assert.match(en['drawing.bom_panel.rollup_hint'], /Read-only roll-up/);
  assert.match(en['drawing.bom_panel.rollup_hint'], /derived columns/);
  assert.match(en['drawing.bom_panel.rollup_hint'], /per-source quantities/);
  assert.match(en['drawing.bom_panel.rollup_hint'], /\{sources\}/);
  assert.match(zh['drawing.item.smart_dimension.hint'], /模型 LINE、CIRCLE、ARC 或 ELLIPSE/);
  assert.match(zh['drawing.item.smart_dimension.hint'], /直径尺寸/);
  assert.match(zh['drawing.item.smart_dimension.hint'], /引线与 Ø 数值文本/);
  assert.match(zh['drawing.item.smart_dimension.hint'], /半径尺寸/);
  assert.match(zh['drawing.item.smart_dimension.hint'], /引线与 R 数值文本/);
  assert.match(zh['drawing.item.smart_dimension.hint'], /长轴直径尺寸/);
  assert.match(zh['drawing.item.smart_dimension.hint'], /完整椭圆/);
  assert.match(zh['drawing.item.smart_dimension.hint'], /两条直线夹角（锐角）/);
  assert.match(zh['drawing.item.smart_dimension.hint'], /圆弧与角度数值文本/);
  assert.match(zh['drawing.item.smart_dimension.hint'], /两平行线（距离）/);
  assert.match(zh['drawing.item.smart_dimension.hint'], /平行写成两平行线/);
  assert.match(en['drawing.item.smart_dimension.hint'], /model LINE, CIRCLE, ARC or ELLIPSE/);
  assert.match(en['drawing.item.smart_dimension.hint'], /diameter dimension/);
  assert.match(en['drawing.item.smart_dimension.hint'], /leader and Ø value text/);
  assert.match(en['drawing.item.smart_dimension.hint'], /radius dimension/);
  assert.match(en['drawing.item.smart_dimension.hint'], /leader and R value text/);
  assert.match(en['drawing.item.smart_dimension.hint'], /major-axis diameter dimension/);
  assert.match(en['drawing.item.smart_dimension.hint'], /full ELLIPSE/);
  assert.match(en['drawing.item.smart_dimension.hint'], /two lines angle/);
  assert.match(en['drawing.item.smart_dimension.hint'], /acute angle/);
  assert.match(en['drawing.item.smart_dimension.hint'], /two parallel lines/);
  assert.match(en['drawing.item.smart_dimension.hint'], /distance linear dimension/);
  assert.match(zh['drawing.pending.bom'], /BOM 表模型与视图关联/);
  assert.match(en['drawing.pending.bom'], /BOM table model or view association/);
  assert.match(zh['drawing.pending.model_items'], /模型派生尺寸\/注释/);
  assert.match(en['drawing.pending.model_items'], /model-derived dimension\/note/);
  assert.match(zh['drawing.pending.projected_view'], /视图拾取/);
  assert.match(zh['drawing.pending.projected_view'], /投影方向/);
  assert.match(en['drawing.pending.projected_view'], /view pick or projection-direction selection/);
  assert.match(zh['drawing.pending.properties'], /图幅\/比例\/标题栏/);
  assert.match(en['drawing.pending.properties'], /sheet size, scale and title-block/);
  assert.match(zh['drawing.pending.smart_dimension'], /视图几何拾取与标注模型/);
  assert.match(en['drawing.pending.smart_dimension'], /view-geometry pick or annotation model/);
  assert.match(zh['drawing.pending.weld_symbol'], /焊件域与符号库/);
  assert.match(en['drawing.pending.weld_symbol'], /weldment domain or symbol library/);
  assert.match(zh['drawing.sheets.hint'], /标题栏文字/);
  assert.match(zh['drawing.sheets.hint'], /视图\/注释编辑/);
  assert.match(en['drawing.sheets.hint'], /Title-block text/);
  assert.match(en['drawing.sheets.hint'], /view\/annotation editing/);
});

test('selection filter copy keeps the FILTER expression and QSELECT grammar limits', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.match(zh['selection_filter.apply_hint'], /FILTER <expr>/);
  assert.match(zh['selection_filter.apply_hint'], /命名过滤器不可用/);
  assert.match(en['selection_filter.apply_hint'], /FILTER <expr>/);
  assert.match(en['selection_filter.apply_hint'], /Named filters are not available/);
  assert.match(zh['selection_filter.axis_hint'], /X、Y、Z 坐标参数/);
  assert.match(zh['selection_filter.axis_hint'], /坐标谓词/);
  assert.match(en['selection_filter.axis_hint'], /X, Y, Z coordinate parameters/);
  assert.match(en['selection_filter.axis_hint'], /coordinate predicates/);
  assert.match(zh['selection_filter.builder_hint'], /10 个属性/);
  assert.match(zh['selection_filter.builder_hint'], /AND \/ OR \/ XOR/);
  assert.match(zh['selection_filter.builder_hint'], /Begin\/End/);
  assert.match(en['selection_filter.builder_hint'], /10 properties/);
  assert.match(en['selection_filter.builder_hint'], /AND \/ OR \/ XOR/);
  assert.match(en['selection_filter.builder_hint'], /Begin\/End/);
  assert.match(zh['selection_filter.error.quote'], /双引号/);
  assert.match(zh['selection_filter.error.quote'], /不支持引号转义/);
  assert.match(en['selection_filter.error.quote'], /double quotes/);
  assert.match(en['selection_filter.error.quote'], /quote escaping is not supported/);
  assert.match(zh['selection_filter.error.value_required'], /非空的过滤值/);
  assert.match(zh['selection_filter.error.value_required'], /值记号/);
  assert.match(en['selection_filter.error.value_required'], /non-empty filter value/);
  assert.match(en['selection_filter.error.value_required'], /value token/);
  assert.match(zh['selection_filter.help_pending'], /不提供帮助/);
  assert.match(en['selection_filter.help_pending'], /Help is not available/);
  assert.match(zh['selection_filter.named_hint'], /<无>/);
  assert.match(zh['selection_filter.named_hint'], /18 个字符/);
  assert.match(en['selection_filter.named_hint'], /18 characters/);
  assert.match(en['selection_filter.named_hint'], /<None>/);
  assert.match(zh['selection_filter.pending.hint'], /不可用/);
  assert.match(en['selection_filter.pending.hint'], /not available/);
  assert.match(zh['selection_filter.pending.note'], /filter\.nfl/);
  assert.match(zh['selection_filter.pending.note'], /FILTER <expr>/);
  assert.match(zh['selection_filter.pending.note'], /Select\.\.\./);
  assert.match(zh['selection_filter.pending.note'], /Add Selected Object/);
  assert.match(zh['selection_filter.pending.note'], /不可用/);
  assert.match(en['selection_filter.pending.note'], /filter\.nfl/);
  assert.match(en['selection_filter.pending.note'], /FILTER <expr>/);
  assert.match(en['selection_filter.pending.note'], /Select\.\.\./);
  assert.match(en['selection_filter.pending.note'], /Add Selected Object/);
  assert.match(en['selection_filter.pending.note'], /not available/);
  assert.match(zh['selection_filter.value_hint'], /双引号/);
  assert.match(zh['selection_filter.value_hint'], /字面量 \*/);
  assert.match(en['selection_filter.value_hint'], /double quotes/);
  assert.match(en['selection_filter.value_hint'], /literal \*/);
});

test('layout menu and viewport-scale copy stay unavailable without internal wording', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.match(zh['layout.menu.pending.dock'], /布局标签条不能停靠/);
  assert.match(en['layout.menu.pending.dock'], /layout tab strip cannot be docked/);
  assert.match(zh['layout.menu.pending.drafting_standard_setup'], /绘图标准设置不可用/);
  assert.match(en['layout.menu.pending.drafting_standard_setup'], /drafting standard setup is unavailable/);
  assert.match(zh['layout.menu.pending.export_to_model'], /模型空间/);
  assert.match(zh['layout.menu.pending.export_to_model'], /“导出”/);
  assert.match(en['layout.menu.pending.export_to_model'], /model space/);
  assert.match(en['layout.menu.pending.export_to_model'], /use Export/);
  assert.match(zh['layout.menu.pending.from_template'], /样板创建布局/);
  assert.match(en['layout.menu.pending.from_template'], /created from a template/);
  assert.match(zh['layout.menu.pending.import_as_sheet'], /作为图纸导入/);
  assert.match(en['layout.menu.pending.import_as_sheet'], /imported as a sheet/);
  assert.match(zh['layout.menu.pending.move_or_copy'], /复制布局/);
  assert.match(en['layout.menu.pending.move_or_copy'], /Copy layout/);
  assert.match(zh['layout.menu.pending.publish_selected'], /布局发布不可用/);
  assert.match(en['layout.menu.pending.publish_selected'], /layout publishing is unavailable/);
  assert.match(zh['layout.menu.pending.select_all_layouts'], /多选布局/);
  assert.match(en['layout.menu.pending.select_all_layouts'], /multiple layouts cannot be selected/);
  assert.match(zh['layout.scale_control_unavailable'], /无法修改视口比例/);
  assert.match(zh['layout.scale_control_unavailable'], /命令不可用/);
  assert.match(en['layout.scale_control_unavailable'], /Viewport scale cannot be changed/);
  assert.match(en['layout.scale_control_unavailable'], /command is unavailable/);
  assert.match(zh['layout.scale_unavailable'], /比例不可用/);
  assert.match(zh['layout.scale_unavailable'], /没有视口比例数据/);
  assert.match(en['layout.scale_unavailable'], /Scale not available/);
  assert.match(en['layout.scale_unavailable'], /no viewport scale data/);
});
