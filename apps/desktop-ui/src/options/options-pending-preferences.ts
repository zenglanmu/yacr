// Official group layouts for User Preferences, Drafting, and Selection.
//
// Each page mirrors the two-column group box order of the reference Options
// dialog. Real settings rows are placed back in their official group through
// `real(...)` slots; the remaining official rows are disabled placeholders
// carrying the shared short "Unavailable" reason. Real rows without an
// official group of their own sit in one Additional Settings group below the
// official layout. Pure data: no write path, wire name or event handler lives
// here.
import { choice, field, group, leaf, real } from './options-pending-fields.ts';
import type {
  PendingFieldKind,
  PendingGroup,
  PendingGroupField,
  PendingPage,
  PendingTabId,
} from './options-pending-fields.ts';

function helpers(tab: PendingTabId) {
  const ch = (id: string) => choice(tab, id);
  const choices = (ids: readonly string[]) => ids.map(ch);
  return {
    checkbox: (id: string) => field(tab, id, 'checkbox'),
    radio: (id: string) => field(tab, id, 'radio'),
    radioGroup: (id: string, ids: readonly string[]) =>
      field(tab, id, 'radio_group', { choices: choices(ids) }),
    select: (id: string, ids: readonly string[], hideLabel = false) =>
      field(tab, id, 'select', { choices: choices(ids), hideLabel }),
    text: (id: string) => field(tab, id, 'text'),
    button: (id: string) => field(tab, id, 'button'),
    group: (id: string, fields: readonly PendingGroupField[]) => group(tab, id, fields),
    leaf: (id: string, kind: PendingFieldKind, ids?: readonly string[]) =>
      leaf(tab, id, kind, ids ? { choices: choices(ids) } : {}),
  };
}

const UNIT_CHOICES = Object.freeze([
  'unit_unitless',
  'unit_inches',
  'unit_feet',
  'unit_miles',
  'unit_millimeters',
  'unit_centimeters',
  'unit_meters',
]);

// --- User Preferences -----------------------------------------------------

const user = helpers('user');

const USER_LEFT: readonly PendingGroup[] = Object.freeze([
  user.group('windows_standard_behavior', [
    user.checkbox('double_click_editing'),
    user.checkbox('shortcut_menus'),
    user.button('right_click_customization'),
  ]),
  user.group('insertion_scale', [
    user.select('source_content_units', UNIT_CHOICES),
    user.select('target_drawing_units', UNIT_CHOICES),
    real('drawingUnit'),
    real('displayUnit'),
    real('unitPrecision'),
  ]),
  user.group('hyperlink', [user.checkbox('display_hyperlink_cursor')]),
  user.group('fields', [
    user.checkbox('display_background'),
    user.button('field_update_settings'),
  ]),
]);

const USER_RIGHT: readonly PendingGroup[] = Object.freeze([
  user.group('coordinate_data_entry_priority', [
    user.radio('running_object_snap'),
    user.radio('keyboard_entry'),
    user.radio('keyboard_entry_except_scripts'),
  ]),
  user.group('associative_dimensioning', [
    user.checkbox('make_new_dimensions_associative'),
  ]),
  user.group('undo_redo', [
    user.checkbox('combine_zoom_pan'),
    user.checkbox('combine_layer_property_changes'),
  ]),
  user.leaf('block_editor_settings', 'button'),
  user.leaf('lineweight_settings', 'button'),
  user.leaf('default_scale_list', 'button'),
]);

const USER_ADDITIONAL: readonly PendingGroup[] = Object.freeze([
  user.group('additional', [
    real('language'),
    real('wgpuBackend'),
    real('formatNoticeEnabled'),
  ]),
]);

const USER_PAGE: PendingPage = Object.freeze({
  tab: 'user',
  layout: 'form',
  columns: Object.freeze([USER_LEFT, USER_RIGHT]),
  groups: Object.freeze([...USER_LEFT, ...USER_RIGHT]),
  additionalGroups: USER_ADDITIONAL,
});

// --- Drafting -------------------------------------------------------------

const drafting = helpers('drafting');

const DRAFTING_LEFT: readonly PendingGroup[] = Object.freeze([
  drafting.group('autosnap_settings', [
    drafting.checkbox('marker'),
    drafting.checkbox('magnet'),
    drafting.checkbox('display_autosnap_tooltip'),
    drafting.checkbox('display_autosnap_aperture_box'),
    drafting.button('colors'),
  ]),
  drafting.group('autosnap_marker_size', [drafting.text('marker_size')]),
  drafting.group('object_snap_options', [
    drafting.checkbox('ignore_hatch_objects'),
    drafting.checkbox('ignore_dimension_extension_lines'),
    drafting.checkbox('ignore_negative_z'),
    drafting.checkbox('replace_z_value'),
  ]),
]);

const DRAFTING_RIGHT: readonly PendingGroup[] = Object.freeze([
  drafting.group('autotrack_settings', [
    drafting.checkbox('display_polar_tracking_vector'),
    drafting.checkbox('display_full_screen_tracking_vector'),
    drafting.checkbox('display_autotrack_tooltip'),
  ]),
  drafting.group('alignment_point_acquisition', [
    drafting.radio('automatic'),
    drafting.radio('shift_to_acquire'),
  ]),
  drafting.group('aperture_size', [drafting.text('aperture_size')]),
  drafting.leaf('drafting_tooltip_appearance', 'button'),
  drafting.leaf('lights_glyph_settings', 'button'),
  drafting.leaf('cameras_glyph_settings', 'button'),
]);

const DRAFTING_ADDITIONAL: readonly PendingGroup[] = Object.freeze([
  drafting.group('additional', [
    real('snapEnabled'),
    real('snapSpacing'),
    real('orbitSensitivity'),
    real('orbitPoleMode'),
    real('pinchPanDeadzone'),
    real('pinchZoomDeadzone'),
    real('pinchSwitchChannel'),
  ]),
]);

const DRAFTING_PAGE: PendingPage = Object.freeze({
  tab: 'drafting',
  layout: 'form',
  columns: Object.freeze([DRAFTING_LEFT, DRAFTING_RIGHT]),
  groups: Object.freeze([...DRAFTING_LEFT, ...DRAFTING_RIGHT]),
  additionalGroups: DRAFTING_ADDITIONAL,
});

// --- Selection ------------------------------------------------------------

const selection = helpers('selection');

const SELECTION_LEFT: readonly PendingGroup[] = Object.freeze([
  selection.group('pickbox_size', [real('pickboxSize')]),
  selection.group('selection_modes', [
    selection.checkbox('noun_verb_selection'),
    selection.checkbox('shift_to_add'),
    selection.checkbox('object_grouping'),
    selection.checkbox('associative_hatch'),
    selection.checkbox('implied_windowing'),
    selection.checkbox('press_and_drag_object'),
    selection.checkbox('press_and_drag_lasso'),
    selection.select('window_selection_method', [
      'window_both_automatic', 'window_window', 'window_crossing',
    ]),
    selection.text('object_limit_properties_palette'),
    selection.select('selection_effect_color', [
      'color_default', 'color_red', 'color_yellow', 'color_green',
      'color_cyan', 'color_blue', 'color_magenta', 'color_white',
    ]),
  ]),
  selection.group('ribbon_options', [selection.button('contextual_tab_states')]),
]);

const SELECTION_RIGHT: readonly PendingGroup[] = Object.freeze([
  selection.group('grip_size', [real('gripSize')]),
  selection.group('grips', [
    selection.button('grip_colors'),
    selection.checkbox('show_grips'),
    selection.checkbox('show_grips_within_blocks'),
    selection.checkbox('show_grip_tips'),
    selection.checkbox('show_dynamic_grip_menu'),
    selection.checkbox('allow_ctrl_cycling'),
    selection.checkbox('show_single_grip_on_groups'),
    selection.checkbox('show_bounding_box_on_groups'),
    real('gripObjLimit'),
  ]),
  selection.group('preview', [
    real('hoverPreview'),
    selection.checkbox('when_command_active'),
    selection.checkbox('when_no_command_active'),
    selection.button('visual_effect_settings'),
    selection.checkbox('command_preview'),
    selection.checkbox('property_preview'),
  ]),
]);

const SELECTION_ADDITIONAL: readonly PendingGroup[] = Object.freeze([
  selection.group('additional', [real('apertureSize'), real('leftDragPans')]),
]);

const SELECTION_PAGE: PendingPage = Object.freeze({
  tab: 'selection',
  layout: 'form',
  columns: Object.freeze([SELECTION_LEFT, SELECTION_RIGHT]),
  groups: Object.freeze([...SELECTION_LEFT, ...SELECTION_RIGHT]),
  additionalGroups: SELECTION_ADDITIONAL,
});

export const SECONDARY_PARITY_PAGES = Object.freeze({
  user: USER_PAGE,
  drafting: DRAFTING_PAGE,
  selection: SELECTION_PAGE,
});
