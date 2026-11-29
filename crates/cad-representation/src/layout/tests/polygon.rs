#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer, PaperViewport};
use cad_domain::{Completeness, DatabaseId, LayoutId, Point3, Transform3};

use crate::layout::clip_polygon::{clip_conic, clip_filled_polygon, clip_mesh, clip_polyline};
use crate::layout::image::{visible_image, ImageRegion};
use crate::layout::polygon::validate_paper_polygon;
use crate::{ConicSegment, DisplayPrimitive, ProviderRegistry};

mod a_notched_viewport_clips_model_geometry_to_the_n;
mod chevron;
pub(crate) use a_notched_viewport_clips_model_geometry_to_the_n::{
    a_notched_viewport_clips_model_geometry_to_the_notch,
    a_polygon_viewport_builds_a_mesh_only_inside_the_polygon,
};
pub(crate) use chevron::{
    a_clip_with_fewer_than_three_points_is_refused_by_arity,
    a_degenerate_polygon_is_refused_by_name, a_non_planar_polygon_is_refused_by_name,
    a_rectangle_clip_is_still_carried_as_a_rectangle,
    a_self_intersecting_polygon_is_refused_by_name,
    a_three_point_clip_with_a_transform_is_a_triangle_viewport,
    an_image_fully_inside_a_concave_clip_needs_no_cut,
    an_image_outside_a_concave_clip_is_an_exact_omission, area, chevron, chevron_clip,
    concave_clip_drops_a_polyline_that_misses_it,
    concave_clip_joins_a_run_that_stays_inside_across_a_vertex,
    concave_clip_keeps_a_fully_inside_polyline_unchanged,
    concave_clip_keeps_only_the_inside_arcs_of_a_circle,
    concave_clip_limits_a_filled_polygon_to_the_polygon,
    concave_clip_limits_a_mesh_to_the_polygon_area, concave_clip_limits_an_image_to_the_polygon,
    concave_six_point_clip_splits_a_horizontal_line_into_two_visible_spans, l_clip, l_shape,
    model_line, points, polygon_clip_unsupported, polygon_layout, positions, triangle_viewport,
};
