#![allow(unused_imports, unused_macros)]
use super::*;

mod demo_document_has_geometry_and_bounds;
mod point_capture_confirms_one_entity_and_maps_the_e;
mod rectang_capture_confirms_one_closed_rectangle_an;
pub(crate) use demo_document_has_geometry_and_bounds::{
    a_click_on_a_ready_trim_is_refused_as_waiting_for_confirmation,
    demo_document_has_geometry_and_bounds,
    draw_capture_uses_start_selection_snapshot_and_cursor_keeps_generation,
    failed_geometry_confirmation_preserves_capture_and_cancel_writes_nothing,
    line_capture_commits_once_and_invalid_confirm_keeps_capture,
    mode_and_document_replacement_invalidate_active_tool_generation,
    polyline_capture_confirms_one_open_polyline_and_maps_the_exact_points,
    polyline_single_point_confirm_is_refused_without_a_write,
    select_and_select_all_invalidate_and_discard_draw_capture_without_writes,
    tool_switches_are_mutually_exclusive_and_repeated_cancel_is_idempotent,
    undo_keeps_capture_but_invalidated_selection_fails_confirmation_explicitly,
};
pub(crate) use point_capture_confirms_one_entity_and_maps_the_e::{
    point_capture_confirms_one_entity_and_maps_the_exact_position,
    point_round_trips_through_the_dxf_export_as_one_point,
    spline_capture_confirms_one_entity_and_maps_the_exact_fit_points,
    spline_open_capture_never_auto_confirms_and_confirm_at_four_commits,
    spline_round_trips_through_the_dxf_export_as_converted,
};
pub(crate) use rectang_capture_confirms_one_closed_rectangle_an::{
    dxf_entities, dxf_pairs, ellipse_capture_confirms_one_entity_and_maps_the_exact_picks,
    ellipse_record, exported_ellipse_round_trips_idempotently, group,
    polygon_round_trips_through_the_dxf_export_as_a_closed_lwpolyline,
    rectang_capture_confirms_one_closed_rectangle_and_maps_the_exact_corners,
    rectangle_round_trips_through_the_dxf_export_as_a_closed_lwpolyline,
};
