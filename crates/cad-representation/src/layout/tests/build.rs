#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer, PaperViewport};
use std::sync::Arc;

use crate::{ConicSegment, ConicStats, DisplayPrimitive, ImageVertex, ProviderRegistry};

// ---- paper build -------------------------------------------------------

#[path = "build/build_conic_fully_inside_the_window_is_returned_unchan_6.rs"]
mod build_conic_fully_inside_the_window_is_returned_unchan_6;
#[path = "build/build_four_corner_viewport_at_6.rs"]
mod build_four_corner_viewport_at_6;
#[path = "build/build_paper_build_maps_and_clips_model_geometry_throug_6.rs"]
mod build_paper_build_maps_and_clips_model_geometry_throug_6;
pub(crate) use build_conic_fully_inside_the_window_is_returned_unchan_6::{
    conic_arc_span_is_preserved_when_fully_inside,
    conic_fully_inside_the_window_is_returned_unchanged, conic_fully_outside_the_window_is_dropped,
    non_finite_conic_is_refused_with_the_stable_code,
    paper_build_clips_circle_geometry_to_the_viewport,
};
pub(crate) use build_four_corner_viewport_at_6::{
    conic_clip_keeps_only_the_arc_inside_the_paper_window, conic_point, four_corner_viewport_at,
    model_entity, paper_build_dedups_repeated_clip_diagnostics,
    paper_build_reuses_one_model_representation_across_viewports, unit_circle,
    viewport_layer_override_hides_a_frozen_layer_only_in_that_viewport,
    viewport_override_hiding_every_model_layer_keeps_the_sheet_drawable,
};
pub(crate) use build_paper_build_maps_and_clips_model_geometry_throug_6::{
    clip_polygon_to_rect_keeps_inside_and_drops_outside,
    glyph_outline_quad_is_clipped_by_the_line_path, image_quad_clip_interpolates_uvs,
    image_quad_fully_outside_clips_to_nothing, mesh_per_vertex_colors_interpolate_at_clip_vertices,
    mesh_triangle_fully_inside_is_reused_verbatim, mesh_triangle_fully_outside_disappears,
    mesh_triangle_partially_clipped_keeps_area_and_fan_triangles,
    mesh_with_a_missing_index_is_refused_not_dropped,
    mesh_with_a_non_finite_vertex_is_refused_not_dropped,
    paper_build_draws_a_rotated_viewport_as_a_polygon_not_its_envelope,
    paper_build_draws_paper_entities_directly,
    paper_build_for_a_missing_layout_is_missing_not_empty_success,
    paper_build_honours_the_visibility_predicate,
    paper_build_maps_and_clips_model_geometry_through_the_viewport,
    paper_build_reports_an_unsupported_viewport_as_partial,
    transformed_image_clip_maps_positions_but_keeps_uvs,
};
