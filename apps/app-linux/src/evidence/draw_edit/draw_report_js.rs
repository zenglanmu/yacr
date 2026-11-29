#![allow(unused_imports, unused_macros)]
use super::*;

/// Single-line report over `window.__yacr_draw`.
///
/// Fields are whitespace-flattened so the line stays tokenizable; `-` means
/// absent and `-1` a count/value that was never read. Each `*_delta` is only a
/// real number when both counts were read. `polygon_sides_visible` and
/// `polygon_bad_refused` are derived from the real reads (never asserted);
/// `fillet_miss_advanced` is derived from the real capture-point counts.
/// `vertex_count_channel=none_...` is the honest statement that `cad_status`
/// exposes no vertex/geometry count, so neither the polygon's real sidedness nor
/// the FILLET/CHAMFER geometry can be read from the status channel.
///
/// The P4 edit-command fields follow the same discipline: `arrayrect_delta` /
/// `arraypolar_delta` / `explode_delta` are the real `entityCount` deltas;
/// `align_delta` / `stretch_delta` are expected to be `0` (in-place transforms)
/// and the report states "accepted, no error, count unchanged" rather than
/// implying a geometry change it cannot observe.
///
/// The P5c dimension fields ([`super::super::draw_dimension`]) follow the same
/// discipline: `dimlinear_delta` / `dimaligned_delta` are the real `entityCount`
/// deltas (expected `+1` each), `*_after_tool` must be `-` (the tool cleared) and
/// `*_after_error` must be `-`; `dimension_geometry_channel=none_...` is the
/// honest statement that `cad_status` exposes no per-entity geometry, so the
/// created dimension's real geometry is pinned by the `cad-app` contract tests,
/// not by this channel.
///
/// The P5d radial-dimension fields ([`super::super::draw_dimension_radial`]) follow the
/// same discipline: `dimradius_delta` / `dimdiameter_delta` are the real
/// `entityCount` deltas (expected `+1` each) and `dimcenter_delta` is the **real**
/// delta of DIMCENTER, whose output is plain line geometry (never a `DIMENSION`)
/// and whose committed line count follows the drawing's active `Standard`
/// `DIMCEN` (not exposed by `cad_status`, so the report states the number it
/// read, it never asserts one). Every `*_pick_frac`/`*_loc_frac` is the real rect
/// fraction the synthetic click dispatched at;
/// `radial_dimension_geometry_channel=none_...` restates that no per-entity
/// geometry is observable here.
///
/// The P5e angular/ordinate fields ([`super::super::draw_dimension_angular_ordinate`])
/// follow the same discipline: `dimangular_delta` / `dimordinate_delta` are the
/// real `entityCount` deltas (expected `+1` each), `dimangular_lines_delta` is the
/// real delta of the two `LINE`s the phase draws as pick targets, and
/// `*_after_tool` must be `-` with `*_after_error` also `-`. Every
/// `*_frac` (line body picks, arc location, feature, leader, cursor park) is the
/// real rect fraction the synthetic event was dispatched at;
/// `angular_ordinate_geometry_channel=none_...` states that neither the measured
/// sector nor any definition point is readable here.
pub(crate) const DRAW_REPORT_JS: &str = r#"
(function () {
  var d = window.__yacr_draw || {};
  function v(x) {
    if (x === null || typeof x === 'undefined') { return '-'; }
    try { return String(x).replace(/\s+/g, '_'); } catch (err) { return '?'; }
  }
  function n(x) { return (typeof x === 'number') ? x : -1; }
  function arr(x) {
    if (!x || !x.length) { return '-'; }
    try { return x.map(function (k) { return String(k); }).join(','); } catch (err) { return '?'; }
  }
  function delta(before, after) {
    var b = n(before), a = n(after);
    return (b >= 0 && a >= 0) ? (a - b) : -1;
  }
  var active_sides = d.s_polygon_active_sides;
  var bad_sides = d.s_polygon_bad_sides;
  var bad_error = d.s_polygon_bad_error;
  var sides_visible = (active_sides === 6);
  var bad_refused = (typeof bad_error === 'string' && bad_error.length > 0) &&
    (bad_sides === active_sides);
  var fillet_miss_advanced = n(d.s_fillet_miss_points) > n(d.s_fillet_active_points);
  var status_failed = d.s_base_failed || d.s_line_a_h_after_failed || d.s_line_a_v_after_failed ||
    d.s_fillet_active_failed || d.s_fillet_miss_failed || d.s_fillet_pick1_failed ||
    d.s_fillet_pick2_failed || d.s_fillet_after_failed || d.s_line_b_h_after_failed ||
    d.s_line_b_v_after_failed || d.s_chamfer_active_failed || d.s_chamfer_pick1_failed ||
    d.s_chamfer_pick2_failed || d.s_chamfer_after_failed || d.s_pline_points_failed ||
    d.s_pline_after_failed || d.s_polygon_active_failed || d.s_polygon_bad_failed ||
    d.s_polygon_points_failed || d.s_polygon_after_failed || d.s_point_points_failed ||
    d.s_point_after_failed || d.s_rectang_points_failed || d.s_rectang_after_failed ||
    d.s_arr_src_after_failed || d.s_arr_select_failed || d.s_arrayrect_active_failed ||
    d.s_arrayrect_after_failed || d.s_pol_src_after_failed || d.s_pol_select_failed ||
    d.s_arraypolar_active_failed || d.s_arraypolar_points_failed || d.s_arraypolar_after_failed ||
    d.s_align_src_after_failed || d.s_align_select_failed || d.s_align_active_failed ||
    d.s_align_points_failed || d.s_align_after_failed || d.s_stretch_src_after_failed ||
    d.s_stretch_active_failed || d.s_stretch_points_failed || d.s_stretch_after_failed ||
    d.s_explode_src_after_failed || d.s_explode_select_failed || d.s_explode_after_failed ||
    d.s_dimlinear_active_failed || d.s_dimlinear_points_failed || d.s_dimlinear_after_failed ||
    d.s_dimaligned_active_failed || d.s_dimaligned_points_failed || d.s_dimaligned_after_failed ||
    d.s_rad_circle_after_failed || d.s_dimradius_active_failed || d.s_dimradius_pick_failed ||
    d.s_dimradius_points_failed || d.s_dimradius_after_failed ||
    d.s_dia_circle_after_failed || d.s_dimdiameter_active_failed || d.s_dimdiameter_pick_failed ||
    d.s_dimdiameter_points_failed || d.s_dimdiameter_after_failed ||
    d.s_center_circle_after_failed || d.s_dimcenter_active_failed || d.s_dimcenter_pick_failed ||
    d.s_dimcenter_after_failed ||
    d.s_ang_line1_after_failed || d.s_ang_line2_after_failed ||
    d.s_dimangular_active_failed || d.s_dimangular_pick1_failed || d.s_dimangular_pick2_failed ||
    d.s_dimangular_points_failed || d.s_dimangular_after_failed || d.s_dimordinate_active_failed ||
    d.s_dimordinate_feature_failed || d.s_dimordinate_points_failed ||
    d.s_dimordinate_after_failed ||
    d.confirm_a_h_failed || d.confirm_a_v_failed || d.confirm_fillet_failed ||
    d.confirm_b_h_failed || d.confirm_b_v_failed || d.confirm_chamfer_failed ||
    d.confirm_pline_failed || d.confirm_polygon_failed || d.confirm_point_failed ||
    d.confirm_rectang_failed || d.confirm_arr_src_failed || d.confirm_arrayrect_failed ||
    d.confirm_pol_src_failed || d.confirm_arraypolar_failed || d.confirm_align_src_failed ||
    d.confirm_align_failed || d.confirm_stretch_src_failed || d.confirm_stretch_failed ||
    d.confirm_explode_rect_failed || d.confirm_dimlinear_failed || d.confirm_dimaligned_failed ||
    d.confirm_rad_circle_failed || d.confirm_dimradius_failed || d.confirm_dia_circle_failed ||
    d.confirm_dimdiameter_failed || d.confirm_center_circle_failed || d.confirm_dimcenter_failed ||
    d.confirm_ang_line1_failed || d.confirm_ang_line2_failed || d.confirm_dimangular_failed ||
    d.confirm_dimordinate_failed;
  var text = 'draw_synthetic=1_not_a_real_mouse' +
    ' baseline_count=' + v(d.s_base_count) +
    ' geom_a_before_count=' + v(d.s_base_count) +
    ' geom_a_after_count=' + v(d.s_line_a_v_after_count) +
    ' geom_a_delta=' + delta(d.s_base_count, d.s_line_a_v_after_count) +
    ' fillet_radius_set_ack=' + v(d['fillet_radius_ack']) +
    ' fillet_active_tool=' + v(d.s_fillet_active_tool) +
    ' fillet_active_radius=' + v(d.s_fillet_active_fillet) +
    ' fillet_miss_points_before=' + v(d.s_fillet_active_points) +
    ' fillet_miss_points_after=' + v(d.s_fillet_miss_points) +
    ' fillet_miss_advanced=' + fillet_miss_advanced +
    ' fillet_miss_error=' + v(d.s_fillet_miss_error) +
    ' fillet_pick1_points=' + v(d.s_fillet_pick1_points) +
    ' fillet_pick2_points=' + v(d.s_fillet_pick2_points) +
    ' fillet_pick2_ready=' + v(d.s_fillet_pick2_ready) +
    ' fillet_confirm_ack=' + v(d.confirm_fillet_ack) +
    ' fillet_after_count=' + v(d.s_fillet_after_count) +
    ' fillet_delta=' + delta(d.s_line_a_v_after_count, d.s_fillet_after_count) +
    ' fillet_after_tool=' + v(d.s_fillet_after_tool) +
    ' fillet_after_error=' + v(d.s_fillet_after_error) +
    ' geom_b_before_count=' + v(d.s_fillet_after_count) +
    ' geom_b_after_count=' + v(d.s_line_b_v_after_count) +
    ' geom_b_delta=' + delta(d.s_fillet_after_count, d.s_line_b_v_after_count) +
    ' chamfer_a_set_ack=' + v(d['chamfer_a_ack']) +
    ' chamfer_b_set_ack=' + v(d['chamfer_b_ack']) +
    ' chamfer_active_tool=' + v(d.s_chamfer_active_tool) +
    ' chamfer_active_a=' + v(d.s_chamfer_active_chamfer_a) +
    ' chamfer_active_b=' + v(d.s_chamfer_active_chamfer_b) +
    ' chamfer_pick1_points=' + v(d.s_chamfer_pick1_points) +
    ' chamfer_pick2_points=' + v(d.s_chamfer_pick2_points) +
    ' chamfer_pick2_ready=' + v(d.s_chamfer_pick2_ready) +
    ' chamfer_confirm_ack=' + v(d.confirm_chamfer_ack) +
    ' chamfer_after_count=' + v(d.s_chamfer_after_count) +
    ' chamfer_delta=' + delta(d.s_line_b_v_after_count, d.s_chamfer_after_count) +
    ' chamfer_after_tool=' + v(d.s_chamfer_after_tool) +
    ' chamfer_after_error=' + v(d.s_chamfer_after_error) +
    ' pline_points=' + v(d.s_pline_points_points) +
    ' pline_after_count=' + v(d.s_pline_after_count) +
    ' pline_delta=' + delta(d.s_chamfer_after_count, d.s_pline_after_count) +
    ' pline_after_tool=' + v(d.s_pline_after_tool) +
    ' polygon_set6_ack=' + v(d['sides_6_ack']) +
    ' polygon_active_tool=' + v(d.s_polygon_active_tool) +
    ' polygon_active_sides=' + v(active_sides) +
    ' polygon_sides_visible=(' + v(active_sides) + '==6)=' + sides_visible +
    ' polygon_bad_ack=' + v(d['sides_2_ack']) +
    ' polygon_bad_sides=' + v(bad_sides) +
    ' polygon_bad_error=' + v(bad_error) +
    ' polygon_bad_refused=' + bad_refused +
    ' polygon_points=' + v(d.s_polygon_points_points) +
    ' polygon_after_count=' + v(d.s_polygon_after_count) +
    ' polygon_delta=' + delta(d.s_pline_after_count, d.s_polygon_after_count) +
    ' polygon_after_tool=' + v(d.s_polygon_after_tool) +
    ' point_points=' + v(d.s_point_points_points) +
    ' point_after_count=' + v(d.s_point_after_count) +
    ' point_delta=' + delta(d.s_polygon_after_count, d.s_point_after_count) +
    ' point_after_tool=' + v(d.s_point_after_tool) +
    ' rectang_points=' + v(d.s_rectang_points_points) +
    ' rectang_after_count=' + v(d.s_rectang_after_count) +
    ' rectang_delta=' + delta(d.s_point_after_count, d.s_rectang_after_count) +
    ' rectang_after_tool=' + v(d.s_rectang_after_tool) +
    ' arrayrect_line_ack=' + v(d['arr_line_ack']) +
    ' arrayrect_rows_set_ack=' + v(d['arr_rows_ack']) +
    ' arrayrect_columns_set_ack=' + v(d['arr_cols_ack']) +
    ' arrayrect_row_spacing_set_ack=' + v(d['arr_row_sp_ack']) +
    ' arrayrect_column_spacing_set_ack=' + v(d['arr_col_sp_ack']) +
    ' arrayrect_select_count=' + v(d.s_arr_select_selection) +
    ' arrayrect_before_count=' + v(d.s_arr_src_after_count) +
    ' arrayrect_start_ack=' + v(d['arrayrect_ack']) +
    ' arrayrect_active_tool=' + v(d.s_arrayrect_active_tool) +
    ' arrayrect_active_rows=' + v(d.s_arrayrect_active_array_rows) +
    ' arrayrect_active_columns=' + v(d.s_arrayrect_active_array_columns) +
    ' arrayrect_confirm_ack=' + v(d.confirm_arrayrect_ack) +
    ' arrayrect_after_count=' + v(d.s_arrayrect_after_count) +
    ' arrayrect_delta=' + delta(d.s_arr_src_after_count, d.s_arrayrect_after_count) +
    ' arrayrect_after_tool=' + v(d.s_arrayrect_after_tool) +
    ' arrayrect_after_error=' + v(d.s_arrayrect_after_error) +
    ' arraypolar_line_ack=' + v(d['pol_line_ack']) +
    ' arraypolar_items_set_ack=' + v(d['pol_items_ack']) +
    ' arraypolar_select_count=' + v(d.s_pol_select_selection) +
    ' arraypolar_before_count=' + v(d.s_pol_src_after_count) +
    ' arraypolar_start_ack=' + v(d['arraypolar_ack']) +
    ' arraypolar_active_tool=' + v(d.s_arraypolar_active_tool) +
    ' arraypolar_active_items=' + v(d.s_arraypolar_active_array_items) +
    ' arraypolar_points=' + v(d.s_arraypolar_points_points) +
    ' arraypolar_points_ready=' + v(d.s_arraypolar_points_ready) +
    ' arraypolar_confirm_ack=' + v(d.confirm_arraypolar_ack) +
    ' arraypolar_after_count=' + v(d.s_arraypolar_after_count) +
    ' arraypolar_delta=' + delta(d.s_pol_src_after_count, d.s_arraypolar_after_count) +
    ' arraypolar_after_tool=' + v(d.s_arraypolar_after_tool) +
    ' arraypolar_after_error=' + v(d.s_arraypolar_after_error) +
    ' align_line_ack=' + v(d['align_line_ack']) +
    ' align_select_count=' + v(d.s_align_select_selection) +
    ' align_before_count=' + v(d.s_align_src_after_count) +
    ' align_start_ack=' + v(d['align_ack']) +
    ' align_active_tool=' + v(d.s_align_active_tool) +
    ' align_active_scale=' + v(d.s_align_active_align_scale) +
    ' align_points=' + v(d.s_align_points_points) +
    ' align_points_ready=' + v(d.s_align_points_ready) +
    ' align_confirm_ack=' + v(d.confirm_align_ack) +
    ' align_after_count=' + v(d.s_align_after_count) +
    ' align_delta=' + delta(d.s_align_src_after_count, d.s_align_after_count) +
    ' align_in_place_unchanged=' + (delta(d.s_align_src_after_count, d.s_align_after_count) === 0) +
    ' align_after_tool=' + v(d.s_align_after_tool) +
    ' align_after_error=' + v(d.s_align_after_error) +
    ' stretch_line_ack=' + v(d['stretch_line_ack']) +
    ' stretch_before_count=' + v(d.s_stretch_src_after_count) +
    ' stretch_start_ack=' + v(d['stretch_ack']) +
    ' stretch_active_tool=' + v(d.s_stretch_active_tool) +
    ' stretch_points=' + v(d.s_stretch_points_points) +
    ' stretch_points_ready=' + v(d.s_stretch_points_ready) +
    ' stretch_confirm_ack=' + v(d.confirm_stretch_ack) +
    ' stretch_after_count=' + v(d.s_stretch_after_count) +
    ' stretch_delta=' + delta(d.s_stretch_src_after_count, d.s_stretch_after_count) +
    ' stretch_in_place_unchanged=' + (delta(d.s_stretch_src_after_count, d.s_stretch_after_count) === 0) +
    ' stretch_after_tool=' + v(d.s_stretch_after_tool) +
    ' stretch_after_error=' + v(d.s_stretch_after_error) +
    ' explode_rect_ack=' + v(d['explode_rect_ack']) +
    ' explode_select_count=' + v(d.s_explode_select_selection) +
    ' explode_before_count=' + v(d.s_explode_src_after_count) +
    ' explode_ack=' + v(d['explode_ack']) +
    ' explode_after_count=' + v(d.s_explode_after_count) +
    ' explode_delta=' + delta(d.s_explode_src_after_count, d.s_explode_after_count) +
    ' explode_after_tool=' + v(d.s_explode_after_tool) +
    ' explode_after_error=' + v(d.s_explode_after_error) +
    ' dimlinear_start_ack=' + v(d['dimlinear_ack']) +
    ' dimlinear_active_tool=' + v(d.s_dimlinear_active_tool) +
    ' dimlinear_active_points=' + v(d.s_dimlinear_active_points) +
    ' dimlinear_points=' + v(d.s_dimlinear_points_points) +
    ' dimlinear_points_ready=' + v(d.s_dimlinear_points_ready) +
    ' dimlinear_confirm_ack=' + v(d.confirm_dimlinear_ack) +
    ' dimlinear_before_count=' + v(d.s_explode_after_count) +
    ' dimlinear_after_count=' + v(d.s_dimlinear_after_count) +
    ' dimlinear_delta=' + delta(d.s_explode_after_count, d.s_dimlinear_after_count) +
    ' dimlinear_after_tool=' + v(d.s_dimlinear_after_tool) +
    ' dimlinear_after_error=' + v(d.s_dimlinear_after_error) +
    ' dimaligned_start_ack=' + v(d['dimaligned_ack']) +
    ' dimaligned_active_tool=' + v(d.s_dimaligned_active_tool) +
    ' dimaligned_active_points=' + v(d.s_dimaligned_active_points) +
    ' dimaligned_points=' + v(d.s_dimaligned_points_points) +
    ' dimaligned_points_ready=' + v(d.s_dimaligned_points_ready) +
    ' dimaligned_confirm_ack=' + v(d.confirm_dimaligned_ack) +
    ' dimaligned_before_count=' + v(d.s_dimlinear_after_count) +
    ' dimaligned_after_count=' + v(d.s_dimaligned_after_count) +
    ' dimaligned_delta=' + delta(d.s_dimlinear_after_count, d.s_dimaligned_after_count) +
    ' dimaligned_after_tool=' + v(d.s_dimaligned_after_tool) +
    ' dimaligned_after_error=' + v(d.s_dimaligned_after_error) +
    ' dimradius_circle_ack=' + v(d['rad_circle_ack']) +
    ' dimradius_start_ack=' + v(d['dimradius_ack']) +
    ' dimradius_active_tool=' + v(d.s_dimradius_active_tool) +
    ' dimradius_active_points=' + v(d.s_dimradius_active_points) +
    ' dimradius_pick_points=' + v(d.s_dimradius_pick_points) +
    ' dimradius_pick_ready=' + v(d.s_dimradius_pick_ready) +
    ' dimradius_points=' + v(d.s_dimradius_points_points) +
    ' dimradius_points_ready=' + v(d.s_dimradius_points_ready) +
    ' dimradius_confirm_ack=' + v(d.confirm_dimradius_ack) +
    ' dimradius_before_count=' + v(d.s_rad_circle_after_count) +
    ' dimradius_after_count=' + v(d.s_dimradius_after_count) +
    ' dimradius_delta=' + delta(d.s_rad_circle_after_count, d.s_dimradius_after_count) +
    ' dimradius_after_tool=' + v(d.s_dimradius_after_tool) +
    ' dimradius_after_error=' + v(d.s_dimradius_after_error) +
    ' dimdiameter_circle_ack=' + v(d['dia_circle_ack']) +
    ' dimdiameter_start_ack=' + v(d['dimdiameter_ack']) +
    ' dimdiameter_active_tool=' + v(d.s_dimdiameter_active_tool) +
    ' dimdiameter_active_points=' + v(d.s_dimdiameter_active_points) +
    ' dimdiameter_pick_points=' + v(d.s_dimdiameter_pick_points) +
    ' dimdiameter_pick_ready=' + v(d.s_dimdiameter_pick_ready) +
    ' dimdiameter_points=' + v(d.s_dimdiameter_points_points) +
    ' dimdiameter_points_ready=' + v(d.s_dimdiameter_points_ready) +
    ' dimdiameter_confirm_ack=' + v(d.confirm_dimdiameter_ack) +
    ' dimdiameter_before_count=' + v(d.s_dia_circle_after_count) +
    ' dimdiameter_after_count=' + v(d.s_dimdiameter_after_count) +
    ' dimdiameter_delta=' + delta(d.s_dia_circle_after_count, d.s_dimdiameter_after_count) +
    ' dimdiameter_after_tool=' + v(d.s_dimdiameter_after_tool) +
    ' dimdiameter_after_error=' + v(d.s_dimdiameter_after_error) +
    ' dimcenter_circle_ack=' + v(d['center_circle_ack']) +
    ' dimcenter_start_ack=' + v(d['dimcenter_ack']) +
    ' dimcenter_active_tool=' + v(d.s_dimcenter_active_tool) +
    ' dimcenter_active_points=' + v(d.s_dimcenter_active_points) +
    ' dimcenter_pick_points=' + v(d.s_dimcenter_pick_points) +
    ' dimcenter_pick_ready=' + v(d.s_dimcenter_pick_ready) +
    ' dimcenter_confirm_ack=' + v(d.confirm_dimcenter_ack) +
    ' dimcenter_before_count=' + v(d.s_center_circle_after_count) +
    ' dimcenter_after_count=' + v(d.s_dimcenter_after_count) +
    ' dimcenter_delta=' + delta(d.s_center_circle_after_count, d.s_dimcenter_after_count) +
    ' dimcenter_after_tool=' + v(d.s_dimcenter_after_tool) +
    ' dimcenter_after_error=' + v(d.s_dimcenter_after_error) +
    ' dimcenter_output=plain_line_geometry_not_a_dimension' +
    ' dimcenter_dimstyle_channel=none_cad_status_has_no_dimstyle_channel' +
    ' dimangular_line1_ack=' + v(d['ang_line1_ack']) +
    ' dimangular_line2_ack=' + v(d['ang_line2_ack']) +
    ' dimangular_start_ack=' + v(d['dimangular_ack']) +
    ' dimangular_active_tool=' + v(d.s_dimangular_active_tool) +
    ' dimangular_active_points=' + v(d.s_dimangular_active_points) +
    ' dimangular_pick1_points=' + v(d.s_dimangular_pick1_points) +
    ' dimangular_pick2_points=' + v(d.s_dimangular_pick2_points) +
    ' dimangular_points=' + v(d.s_dimangular_points_points) +
    ' dimangular_points_ready=' + v(d.s_dimangular_points_ready) +
    ' dimangular_confirm_ack=' + v(d.confirm_dimangular_ack) +
    ' dimangular_before_count=' + v(d.s_ang_line2_after_count) +
    ' dimangular_after_count=' + v(d.s_dimangular_after_count) +
    ' dimangular_delta=' + delta(d.s_ang_line2_after_count, d.s_dimangular_after_count) +
    ' dimangular_after_tool=' + v(d.s_dimangular_after_tool) +
    ' dimangular_after_error=' + v(d.s_dimangular_after_error) +
    ' dimangular_geometry_before_count=' + v(d.s_dimcenter_after_count) +
    ' dimangular_geometry_after_count=' + v(d.s_ang_line2_after_count) +
    ' dimangular_geometry_delta=' + delta(d.s_dimcenter_after_count, d.s_ang_line2_after_count) +
    ' dimordinate_start_ack=' + v(d['dimordinate_ack']) +
    ' dimordinate_active_tool=' + v(d.s_dimordinate_active_tool) +
    ' dimordinate_active_points=' + v(d.s_dimordinate_active_points) +
    ' dimordinate_feature_points=' + v(d.s_dimordinate_feature_points) +
    ' dimordinate_points=' + v(d.s_dimordinate_points_points) +
    ' dimordinate_points_ready=' + v(d.s_dimordinate_points_ready) +
    ' dimordinate_confirm_ack=' + v(d.confirm_dimordinate_ack) +
    ' dimordinate_before_count=' + v(d.s_dimangular_after_count) +
    ' dimordinate_after_count=' + v(d.s_dimordinate_after_count) +
    ' dimordinate_delta=' + delta(d.s_dimangular_after_count, d.s_dimordinate_after_count) +
    ' dimordinate_after_tool=' + v(d.s_dimordinate_after_tool) +
    ' dimordinate_after_error=' + v(d.s_dimordinate_after_error) +
    ' dimangular_pick1_frac=' + arr(d.dimangular_pick1_frac) +
    ' dimangular_pick2_frac=' + arr(d.dimangular_pick2_frac) +
    ' dimangular_loc_frac=' + arr(d.dimangular_loc_frac) +
    ' dimordinate_feature_frac=' + arr(d.dimordinate_feature_frac) +
    ' dimordinate_leader_frac=' + arr(d.dimordinate_leader_frac) +
    ' dim_park_frac=' + arr(d.dim_park_frac) +
    ' angular_ordinate_geometry_channel=none_cad_status_has_no_entity_geometry_or_measured_sector' +
    ' dimradius_pick_frac=' + arr(d.dimradius_pick_frac) +
    ' dimradius_loc_frac=' + arr(d.dimradius_loc_frac) +
    ' dimdiameter_pick_frac=' + arr(d.dimdiameter_pick_frac) +
    ' dimdiameter_loc_frac=' + arr(d.dimdiameter_loc_frac) +
    ' dimcenter_pick_frac=' + arr(d.dimcenter_pick_frac) +
    ' radial_dimension_geometry_channel=none_cad_status_has_no_entity_geometry' +
    ' dimlinear_loc_frac=' + arr(d.dimlinear_loc_frac) +
    ' dimaligned_loc_frac=' + arr(d.dimaligned_loc_frac) +
    ' vertex_count_channel=none_cad_status_has_no_vertex_or_entity_geometry' +
    ' dimension_geometry_channel=none_cad_status_has_no_entity_geometry' +
    ' fillet_geometry_channel=none_cad_status_has_no_entity_geometry' +
    ' chamfer_geometry_channel=none_cad_status_has_no_entity_geometry' +
    ' array_geometry_channel=none_cad_status_has_no_entity_geometry' +
    ' align_geometry_channel=none_cad_status_has_no_entity_geometry' +
    ' stretch_geometry_channel=none_cad_status_has_no_entity_geometry' +
    ' point_world=' + arr(d.point_world) +
    ' point_frac=' + arr(d.point_frac) +
    ' camera=' + arr(d.camera) +
    ' rect=' + arr(d.rect) +
    ' clicks=' + n(d.clicks) +
    ' start_failed=' + v(d.start_failed) +
    ' sides_failed=' + v(d.sides_failed) +
    ' confirm_failed=' + v(d.confirm_failed) +
    ' status_failed=' + v(status_failed) +
    ' a_h1_failed=' + v(d.a_h1_failed) +
    ' a_h2_failed=' + v(d.a_h2_failed) +
    ' a_v1_failed=' + v(d.a_v1_failed) +
    ' a_v2_failed=' + v(d.a_v2_failed) +
    ' fillet_miss_failed=' + v(d.fillet_miss_failed) +
    ' fillet_pick1_failed=' + v(d.fillet_pick1_failed) +
    ' fillet_pick2_failed=' + v(d.fillet_pick2_failed) +
    ' b_h1_failed=' + v(d.b_h1_failed) +
    ' b_h2_failed=' + v(d.b_h2_failed) +
    ' b_v1_failed=' + v(d.b_v1_failed) +
    ' b_v2_failed=' + v(d.b_v2_failed) +
    ' chamfer_pick1_failed=' + v(d.chamfer_pick1_failed) +
    ' chamfer_pick2_failed=' + v(d.chamfer_pick2_failed) +
    ' pline_a_failed=' + v(d.pline_a_failed) +
    ' pline_b_failed=' + v(d.pline_b_failed) +
    ' pline_c_failed=' + v(d.pline_c_failed) +
    ' polygon_center_failed=' + v(d.polygon_center_failed) +
    ' polygon_radius_failed=' + v(d.polygon_radius_failed) +
    ' point_failed=' + v(d.point_failed) +
    ' rectang_a_failed=' + v(d.rectang_a_failed) +
    ' rectang_b_failed=' + v(d.rectang_b_failed) +
    ' arr_line_failed=' + v(d.arr_line_failed) +
    ' arr_src_a_failed=' + v(d.arr_src_a_failed) +
    ' arr_src_b_failed=' + v(d.arr_src_b_failed) +
    ' arr_select_failed=' + v(d.arr_select_failed) +
    ' arr_rows_failed=' + v(d.arr_rows_failed) +
    ' arr_cols_failed=' + v(d.arr_cols_failed) +
    ' arr_row_sp_failed=' + v(d.arr_row_sp_failed) +
    ' arr_col_sp_failed=' + v(d.arr_col_sp_failed) +
    ' arrayrect_failed=' + v(d.arrayrect_failed) +
    ' pol_line_failed=' + v(d.pol_line_failed) +
    ' pol_src_a_failed=' + v(d.pol_src_a_failed) +
    ' pol_src_b_failed=' + v(d.pol_src_b_failed) +
    ' pol_select_failed=' + v(d.pol_select_failed) +
    ' pol_items_failed=' + v(d.pol_items_failed) +
    ' arraypolar_failed=' + v(d.arraypolar_failed) +
    ' polar_center_failed=' + v(d.polar_center_failed) +
    ' align_line_failed=' + v(d.align_line_failed) +
    ' align_src_a_failed=' + v(d.align_src_a_failed) +
    ' align_src_b_failed=' + v(d.align_src_b_failed) +
    ' align_select_failed=' + v(d.align_select_failed) +
    ' align_failed=' + v(d.align_failed) +
    ' align_s1_failed=' + v(d.align_s1_failed) +
    ' align_d1_failed=' + v(d.align_d1_failed) +
    ' align_s2_failed=' + v(d.align_s2_failed) +
    ' align_d2_failed=' + v(d.align_d2_failed) +
    ' stretch_line_failed=' + v(d.stretch_line_failed) +
    ' stretch_src_a_failed=' + v(d.stretch_src_a_failed) +
    ' stretch_src_b_failed=' + v(d.stretch_src_b_failed) +
    ' stretch_failed=' + v(d.stretch_failed) +
    ' stretch_w1_failed=' + v(d.stretch_w1_failed) +
    ' stretch_w2_failed=' + v(d.stretch_w2_failed) +
    ' stretch_base_failed=' + v(d.stretch_base_failed) +
    ' stretch_delta_failed=' + v(d.stretch_delta_failed) +
    ' explode_rect_failed=' + v(d.explode_rect_failed) +
    ' explode_rect_a_failed=' + v(d.explode_rect_a_failed) +
    ' explode_rect_b_failed=' + v(d.explode_rect_b_failed) +
    ' explode_select_failed=' + v(d.explode_select_failed) +
    ' explode_failed=' + v(d.explode_failed) +
    ' dimlinear_failed=' + v(d.dimlinear_failed) +
    ' dimlinear_o1_failed=' + v(d.dimlinear_o1_failed) +
    ' dimlinear_o2_failed=' + v(d.dimlinear_o2_failed) +
    ' dimlinear_loc_failed=' + v(d.dimlinear_loc_failed) +
    ' dimaligned_failed=' + v(d.dimaligned_failed) +
    ' dimaligned_o1_failed=' + v(d.dimaligned_o1_failed) +
    ' dimaligned_o2_failed=' + v(d.dimaligned_o2_failed) +
    ' dimaligned_loc_failed=' + v(d.dimaligned_loc_failed) +
    ' dimradius_failed=' + v(d.dimradius_failed) +
    ' rad_circle_failed=' + v(d.rad_circle_failed) +
    ' rad_circle_center_failed=' + v(d.rad_circle_center_failed) +
    ' rad_circle_radius_failed=' + v(d.rad_circle_radius_failed) +
    ' dimradius_pick_failed=' + v(d.dimradius_pick_failed) +
    ' dimradius_loc_failed=' + v(d.dimradius_loc_failed) +
    ' dimdiameter_failed=' + v(d.dimdiameter_failed) +
    ' dia_circle_failed=' + v(d.dia_circle_failed) +
    ' dia_circle_center_failed=' + v(d.dia_circle_center_failed) +
    ' dia_circle_radius_failed=' + v(d.dia_circle_radius_failed) +
    ' dimdiameter_pick_failed=' + v(d.dimdiameter_pick_failed) +
    ' dimdiameter_loc_failed=' + v(d.dimdiameter_loc_failed) +
    ' dimcenter_failed=' + v(d.dimcenter_failed) +
    ' center_circle_failed=' + v(d.center_circle_failed) +
    ' center_circle_center_failed=' + v(d.center_circle_center_failed) +
    ' center_circle_radius_failed=' + v(d.center_circle_radius_failed) +
    ' dimcenter_pick_failed=' + v(d.dimcenter_pick_failed) +
    ' dimangular_failed=' + v(d.dimangular_failed) +
    ' ang_line1_failed=' + v(d.ang_line1_failed) +
    ' ang_l1_v_failed=' + v(d.ang_l1_v_failed) +
    ' ang_l1_end_failed=' + v(d.ang_l1_end_failed) +
    ' ang_line2_failed=' + v(d.ang_line2_failed) +
    ' ang_l2_v_failed=' + v(d.ang_l2_v_failed) +
    ' ang_l2_end_failed=' + v(d.ang_l2_end_failed) +
    ' dimangular_pick1_failed=' + v(d.dimangular_pick1_failed) +
    ' dimangular_pick2_failed=' + v(d.dimangular_pick2_failed) +
    ' dimangular_loc_failed=' + v(d.dimangular_loc_failed) +
    ' dimordinate_failed=' + v(d.dimordinate_failed) +
    ' dimordinate_feature_failed=' + v(d.dimordinate_feature_failed) +
    ' dimordinate_leader_failed=' + v(d.dimordinate_leader_failed) +
    ' dim_park_failed=' + v(d.dim_park_failed) +
    (window.__yacr_hatch_summary || ' hatch_summary=missing') +
    (window.__yacr_mleader_summary || ' mleader_summary=missing') +
    (window.__yacr_baseline_continue_summary || ' baseline_continue_summary=missing');
  try { console.log('[probe] draw evidence report: ' + text); } catch (err) {}
  return text;
})()
"#;
