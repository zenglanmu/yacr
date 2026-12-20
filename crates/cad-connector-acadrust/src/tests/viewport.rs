//! Viewport content transforms and clipping semantics.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::export::{AcisVersion, DxfTarget};

mod self_intersecting_clip_boundary_is_refused_by_na;
mod top_viewport;
pub(crate) use self_intersecting_clip_boundary_is_refused_by_na::{
    arc_clip_boundary_is_refused_by_name, curve_fitted_clip_boundary_polyline_is_refused_by_name,
    degenerate_clip_boundary_is_refused_by_name, heavy_polyline_clip_boundary_imports_as_a_polygon,
    open_clip_boundary_polyline_is_refused_by_name,
    self_intersecting_clip_boundary_is_refused_by_name,
    the_boundary_handle_survives_a_real_dxf_write_and_reimport,
    the_exporter_writes_no_viewport_so_a_polygon_clip_does_not_survive_save_as,
    the_import_report_names_the_clip_refusal_and_the_drawing_is_partial,
    tilted_clip_boundary_plane_is_refused_by_name,
};
pub(crate) use top_viewport::{
    axis_aligned_clip_boundary_is_byte_identical_to_the_plain_rectangle,
    circle_clip_boundary_is_refused_because_chording_would_invent_geometry,
    clockwise_rectangular_clip_boundary_still_canonicalizes, closed_polyline,
    dangling_clip_boundary_handle_is_refused_by_name, document_with_viewport, import_document,
    l_shape, non_perpendicular_view_is_partial_with_an_off_plane_reason,
    one_to_one_hundred_viewport_has_four_corners_and_the_real_transform, only_viewport,
    paper_corner, polygon, polygonal_clip_boundary_imports_as_that_polygon_and_is_drawn, rectangle,
    refusal_code, rotated_clip_boundary_imports_as_a_polygon_not_a_rectangle,
    rotated_viewport_is_partial_with_a_twist_reason,
    sheet_viewport_is_not_a_content_viewport_and_off_state_is_imported, top_viewport,
    view_center_is_used_when_view_target_is_zero,
    view_target_is_the_fallback_anchor_when_view_center_is_zero, viewport_with_dangling_clip,
};
