// Official two-column group layout for the 3D Modeling page.
//
// Mirrors the official Options page in two columns and Help order: left column
// 3D Crosshairs and Display Tools in Viewport; right column 3D Objects, 3D
// Navigation and Dynamic Input. The real `zoomWheel` row (ZOOMWHEEL) sits back
// inside 3D Navigation at its official position; every other official row is a
// disabled placeholder carrying the shared short "Unavailable" reason. Pure
// data: no write path, wire name or event handler lives here.
import { choice, field, group, real } from './options-pending-fields.ts';
import type {
  PendingGroup,
  PendingGroupField,
  PendingPage,
  PendingTabId,
} from './options-pending-fields.ts';

function helpers(tab: PendingTabId) {
  const ch = (id: string) => choice(tab, id);
  const choices = (ids: readonly string[]) => ids.map(ch);
  return {
    checkbox: (id: string, nested = false) =>
      field(tab, id, 'checkbox', nested ? { nested: true } : {}),
    radioGroup: (id: string, ids: readonly string[]) =>
      field(tab, id, 'radio_group', { choices: choices(ids) }),
    // The host has no stored value for these drop-downs, so each stays on one
    // neutral "no value" choice instead of displaying a guessed default.
    select: (id: string, ids: readonly string[]) =>
      field(tab, id, 'select', { choices: choices(ids) }),
    text: (id: string, nested = false) =>
      field(tab, id, 'text', nested ? { nested: true } : {}),
    button: (id: string) => field(tab, id, 'button'),
    group: (id: string, fields: readonly PendingGroupField[]) => group(tab, id, fields),
  };
}

const modeling3d = helpers('modeling3d');

const MODELING3D_LEFT: readonly PendingGroup[] = Object.freeze([
  modeling3d.group('crosshairs_3d', [
    modeling3d.checkbox('show_z_axis_in_crosshairs'),
    modeling3d.checkbox('label_axes_in_standard_crosshairs'),
    modeling3d.checkbox('show_labels_for_dynamic_ucs'),
    modeling3d.radioGroup('crosshair_labels', ['use_xyz', 'use_nez', 'use_custom_labels']),
    modeling3d.text('custom_label_x', true),
    modeling3d.text('custom_label_y', true),
    modeling3d.text('custom_label_z', true),
  ]),
  modeling3d.group('display_tools_in_viewport', [
    modeling3d.checkbox('display_the_viewcube'),
    modeling3d.checkbox('viewcube_2d_wireframe', true),
    modeling3d.checkbox('viewcube_all_other_visual_styles', true),
    modeling3d.checkbox('display_the_ucs_icon'),
    modeling3d.checkbox('ucs_icon_2d_wireframe', true),
    modeling3d.checkbox('ucs_icon_all_other_visual_styles', true),
    modeling3d.checkbox('display_the_viewport_controls'),
  ]),
]);

const MODELING3D_RIGHT: readonly PendingGroup[] = Object.freeze([
  modeling3d.group('objects_3d', [
    modeling3d.select('visual_style_while_creating_3d_objects', ['unset']),
    modeling3d.select('deletion_control_while_creating_3d_objects', ['unset']),
    modeling3d.text('u_isolines'),
    modeling3d.text('v_isolines'),
    modeling3d.text('maximum_point_cloud_points_per_drawing_legacy'),
    modeling3d.button('tessellation'),
    modeling3d.button('mesh_primitives'),
    modeling3d.button('surface_analysis'),
  ]),
  modeling3d.group('navigation_3d', [
    // The page's one real setting: Reverse Mouse Wheel Zoom (ZOOMWHEEL).
    real('zoomWheel'),
    modeling3d.button('walk_and_fly'),
    modeling3d.button('animation'),
    modeling3d.button('viewcube'),
    modeling3d.button('steering_wheel'),
  ]),
  modeling3d.group('dynamic_input', [
    modeling3d.checkbox('show_z_field_for_pointer_input'),
  ]),
]);

export const MODELING3D_PARITY_PAGE: PendingPage = Object.freeze({
  tab: 'modeling3d',
  layout: 'form',
  columns: Object.freeze([MODELING3D_LEFT, MODELING3D_RIGHT]),
  groups: Object.freeze([...MODELING3D_LEFT, ...MODELING3D_RIGHT]),
});
