// View Manager (bare VIEW dialog) model and source contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  NAMED_VIEW_CURRENT,
  NAMED_VIEW_PROPERTY_GROUPS,
  NEW_VIEW_TABS,
  formatNamedViewNumber,
  isNamedViewsDialogCommand,
  namedViewActionCommand,
  namedViewActionDisabledReason,
  namedViewActionTransition,
  namedViewActions,
  namedViewActiveSpace,
  namedViewCurrentValueKey,
  namedViewDeleteCommand,
  namedViewFilter,
  namedViewFovText,
  namedViewNameErrorKey,
  namedViewPendingKey,
  namedViewPointText,
  namedViewPropertyValue,
  namedViewRestoreCommand,
  namedViewSaveCommand,
  namedViewSelected,
  namedViewSelectionIs,
  namedViewSelectionKey,
  namedViewSpaceKey,
  namedViewStoredRows,
  namedViewSuccessKey,
  namedViewTree,
  newViewTabStep,
  quoteNamedViewName,
} from '../src/cad/named-views.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { en, orthoRange, orthoView, orthoWorkPlane, perspView, rowByKey, views, zh } from "./bare-dialog-selector-args.ts";

test('i18n covers View Manager, property groups, New dialog and neutral copy', () => {
  const requiredKeys = [
    'named_views.title', 'named_views.hint', 'named_views.current_view_label',
    'named_views.current_view.model', 'named_views.current_view.paper',
    'named_views.tree.label', 'named_views.tree.current', 'named_views.tree.model',
    'named_views.tree.layout', 'named_views.tree.block', 'named_views.tree.preset',
    'named_views.tree.preset_pending', 'named_views.tree.empty',
    'named_views.props_label', 'named_views.column.view', 'named_views.column.value',
    'named_views.pending.apply', 'named_views.pending.busy',
    'named_views.pending.select_view', 'named_views.pending.help',
    'named_views.pending.update_layers',
    'named_views.pending.edit_boundaries', 'named_views.pending.current_row',
    'named_views.no_document',
    'named_views.notice.restored', 'named_views.notice.deleted', 'named_views.notice.saved',
    'named_views.stored.camera_up',
    'named_views.stored.projection', 'named_views.stored.ortho_scale',
    'named_views.stored.perspective_fov', 'named_views.stored.work_plane_origin',
    'named_views.stored.work_plane_u', 'named_views.stored.work_plane_v',
    'named_views.stored.view_range_top', 'named_views.stored.view_range_cut',
    'named_views.stored.view_range_bottom', 'named_views.stored.view_range_depth',
    'named_views.stored.view_range_crop', 'named_views.projection.orthographic',
    'named_views.projection.perspective', 'named_views.value.yes',
    'named_views.value.no', 'named_views.value.none',
    'named_views.pending.not_stored', 'named_views.pending.not_projected',
    'named_views.pending.not_applicable',
    'named_views.set_current', 'named_views.new', 'named_views.update_layers',
    'named_views.edit_boundaries', 'named_views.restore', 'named_views.delete',
    'named_views.delete_confirm',
    'named_views.kind.2d', 'named_views.kind.3d', 'named_views.space.model',
    'named_views.space.paper', 'named_views.space.block',
    'named_views.error.name_required', 'named_views.error.name_invalid',
    'named_views.error.name_quote', 'named_views.error.failed',
    'named_views.group.general', 'named_views.group.animation',
    'named_views.group.view', 'named_views.group.clipping',
    'new_view.title', 'new_view.name_label', 'new_view.name_note',
    'new_view.category_label', 'new_view.category_none', 'new_view.type_label',
    'new_view.type_still', 'new_view.boundary', 'new_view.boundary_current',
    'new_view.boundary_window', 'new_view.boundary_pick', 'new_view.tabs_label',
    'new_view.tab.view', 'new_view.tab.shot', 'new_view.settings',
    'new_view.save_layer_snapshot', 'new_view.ucs_label', 'new_view.ucs_world',
    'new_view.live_section_label', 'new_view.live_section_none',
    'new_view.visual_style_label', 'new_view.visual_style_current',
    'new_view.background', 'new_view.background_default', 'new_view.background_preview',
    'new_view.background_browse', 'new_view.save_sun_properties',
    'new_view.current_override', 'new_view.pending', 'new_view.pending_control',
    'new_view.shot_pending',
    'draw.kind.view', 'draw.kind.view.hint',
  ];
  for (const catalog of [zh, en]) {
    for (const key of requiredKeys) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
    for (const group of NAMED_VIEW_PROPERTY_GROUPS) {
      assert.ok(catalog[group.labelKey]?.trim().length > 0, group.labelKey);
      for (const row of group.rows) {
        assert.ok(row.labelKey.startsWith('named_views.prop.'), row.key);
        assert.ok(catalog[row.labelKey]?.trim().length > 0, row.labelKey);
      }
    }
    for (const tab of NEW_VIEW_TABS) {
      assert.ok(catalog[tab.labelKey]?.trim().length > 0, tab.labelKey);
    }
    // Copy rule: no reference product name and no "2024 official" wording.
    for (const [key, value] of Object.entries(catalog)) {
      if (!key.startsWith('named_views.') && !key.startsWith('new_view.')
        && key !== 'draw.kind.view' && key !== 'draw.kind.view.hint') continue;
      assert.equal(/autocad/i.test(value), false, key);
      assert.equal(/2024/.test(value), false, key);
      assert.equal(/官方/.test(value), false, key);
      assert.equal(
        /not model|in this build|this build|this host|older host|未建模|本构建|本宿主/i.test(value),
        false,
        key,
      );
    }
  }
  assert.equal(en['named_views.title'], 'View Manager');
  assert.equal(zh['named_views.title'], '视图管理器');
  assert.equal(en['draw.kind.view'], 'View Manager');
  assert.equal(en['named_views.current_view_label'], 'Current View:');
  assert.equal(en['named_views.current_view.model'], 'Current');
  assert.equal(en['named_views.current_view.paper'], 'Current');
  assert.equal(zh['named_views.current_view.model'], '当前');
  assert.equal(zh['named_views.current_view.paper'], '当前');
  assert.equal(en['named_views.tree.current'], 'Current');
  assert.equal(en['named_views.tree.model'], 'Model Views');
  assert.equal(en['named_views.tree.layout'], 'Layout Views');
  assert.equal(en['named_views.tree.preset'], 'Preset Views');
  assert.equal(en['named_views.set_current'], 'Set Current');
  assert.equal(en['named_views.restore'], 'Set Current');
  assert.equal(en['named_views.new'], 'New...');
  assert.equal(en['named_views.update_layers'], 'Update Layers');
  assert.equal(en['named_views.edit_boundaries'], 'Edit Boundaries...');
  assert.equal(en['named_views.delete'], 'Delete');
  assert.equal(en['named_views.column.view'], 'View');
  for (const label of [
    'General', 'Animation', 'View', 'Clipping', 'Camera X', 'Camera Y', 'Camera Z',
    'Target X', 'Target Y', 'Target Z', 'Roll angle', 'Height', 'Width', 'Perspective',
    'Lens length (mm)', 'Field of View', 'Front Plane', 'Back Plane',
  ]) {
    assert.ok(Object.values(en).includes(label), label);
  }
  assert.equal(en['new_view.title'], 'New View / Shot Properties');
  assert.equal(en['new_view.name_label'], 'View name:');
  assert.equal(en['new_view.category_label'], 'View category:');
  assert.equal(en['new_view.category_none'], '<None>');
  assert.equal(en['new_view.type_label'], 'View type:');
  assert.equal(en['new_view.type_still'], 'Still');
  assert.equal(en['new_view.boundary'], 'Boundary');
  assert.equal(en['new_view.boundary_current'], 'Current display');
  assert.equal(en['new_view.boundary_window'], 'Define window');
  assert.equal(en['new_view.tab.view'], 'View Properties');
  assert.equal(en['new_view.tab.shot'], 'Shot Properties');
  assert.equal(en['new_view.save_layer_snapshot'], 'Save layer snapshot with view');
  assert.equal(en['new_view.ucs_label'], 'UCS:');
  assert.equal(en['new_view.live_section_label'], 'Live section:');
  assert.equal(en['new_view.visual_style_label'], 'Visual style:');
  assert.equal(en['new_view.background'], 'Background');
  assert.equal(en['new_view.save_sun_properties'], 'Save sun properties with view');
  assert.equal(en['new_view.current_override'], 'Current override: None');
  assert.equal(en['named_views.hint'], "Manage the drawing's saved views.");
  assert.equal(zh['named_views.hint'], '管理图形中的命名视图。');
  assert.equal(en['named_views.tree.preset_pending'], 'Preset views are unavailable.');
  assert.match(en['named_views.pending.not_stored'], /^Not stored$/);
  assert.match(zh['named_views.pending.not_stored'], /^未存储$/);
  assert.match(en['named_views.pending.not_projected'], /^Not available$/);
  assert.match(zh['named_views.pending.not_projected'], /^不可用$/);
  assert.match(en['named_views.pending.not_applicable'], /^Not applicable$/);
  assert.match(zh['named_views.pending.not_applicable'], /^不适用$/);
  assert.equal(en['named_views.pending.help'], 'Help is unavailable.');
  assert.equal(zh['named_views.pending.help'], '帮助暂不可用。');
  // Removed shell elements no longer keep user-facing copy.
  for (const key of [
    'named_views.search_label', 'named_views.search_placeholder', 'named_views.no_match',
    'named_views.pending.value', 'named_views.pending.note', 'named_views.ok_note',
    'named_views.save', 'named_views.name_label', 'named_views.name_placeholder',
    'named_views.empty', 'named_views.stored.title', 'named_views.stored.select_view',
  ]) {
    assert.equal(key in en, false, key);
    assert.equal(key in zh, false, key);
  }
  assert.match(en['named_views.no_document'], /No drawing is open/);
  assert.match(zh['named_views.no_document'], /未打开图形/);
  assert.match(en['named_views.error.name_quote'], /double quotes/);
  assert.match(zh['named_views.error.name_quote'], /双引号/);
  assert.match(en['named_views.pending.busy'], /command/);
  assert.match(zh['named_views.pending.busy'], /命令/);
  assert.match(en['named_views.pending.select_view'], /Select a saved view/);
  assert.match(zh['named_views.pending.select_view'], /已保存视图/);
  assert.match(en['named_views.pending.apply'], /No editable view properties/);
  assert.match(zh['named_views.pending.apply'], /可编辑视图属性/);
  for (const action of ['restored', 'deleted', 'saved']) {
    assert.match(en[`named_views.notice.${action}`], /\{name\}/, action);
    assert.match(zh[`named_views.notice.${action}`], /\{name\}/, action);
  }
  assert.match(en['named_views.notice.restored'], /Current view set/);
  assert.match(zh['named_views.notice.restored'], /当前视图已设为/);
  assert.match(en['new_view.name_note'], /current display/);
  assert.match(zh['new_view.name_note'], /当前显示/);
  assert.match(en['new_view.pending'], /Other settings are unavailable/);
  assert.match(zh['new_view.pending'], /其余设置/);
});
