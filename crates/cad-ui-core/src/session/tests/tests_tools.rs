//! Interactive tool routing, point-capture classification and `status.tool`.

#![allow(unused_imports, unused_macros)]
use super::super::*;
use super::test_support::*;

mod cancel_clears_the_started_tool;
mod fresh_session;
mod set_tool_parameter_replaces_polygon_sides_on_one;
pub(crate) use cancel_clears_the_started_tool::{
    a_click_inside_a_capture_captures_a_point_instead_of_selecting,
    a_click_without_a_capture_still_selects, a_drag_inside_a_capture_neither_captures_nor_selects,
    a_non_primary_click_inside_a_capture_never_captures, a_second_cancel_stays_idle_safe,
    cad_tool_open_ended_reports_only_the_open_arity_tools,
    cad_tool_params_report_the_polygon_side_count_only_for_polygon, cancel_clears_the_started_tool,
    handle_input_captures_points_while_a_tool_is_active_and_status_reports_them,
    status_projects_the_best_snap_candidate_kind_or_none,
    unknown_command_is_still_refused_with_the_existing_reason,
};
pub(crate) use fresh_session::{
    command_routing_starts_measurement_distance,
    ellipse_selector_is_admitted_and_starts_the_ellipse_kind, fresh_session,
    measurement_selectors_start_distinct_kinds, pan_selector_enters_modal_pan_without_a_host_error,
    point_selector_is_admitted_and_starts_the_point_kind,
    polygon_selector_is_admitted_and_starts_the_polygon_kind,
    rectang_selector_is_admitted_and_starts_the_rectangle_kind,
    spline_selector_is_admitted_and_starts_the_spline_kind,
    zoom_step_selectors_are_opposite_and_centred,
};
pub(crate) use set_tool_parameter_replaces_polygon_sides_on_one::{
    cad_tool_params_project_fillet_and_chamfer_values_only_for_their_tools,
    chamfer_and_fillet_selectors_start_their_entity_pick_captures,
    measuregeom_options_route_to_the_same_tool_as_their_base_selector,
    set_tool_parameter_replaces_polygon_sides_on_one_wire_path,
    sketch_selector_starts_the_freehand_capture,
};
