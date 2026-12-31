#![allow(unused_imports, unused_macros)]
use super::*;

mod decoded_image_becomes_a_texture_primitive_mappin;
mod outside_clip_keeps_the_complement_region;
pub(crate) use decoded_image_becomes_a_texture_primitive_mappin::{
    a_clip_fully_outside_the_image_reports_unsupported_and_draws_the_frame,
    a_clip_partly_outside_the_image_is_intersected_with_the_image_rect,
    a_concave_imageclip_through_a_real_database_builds_non_convex_correct_fragments,
    an_inside_clip_rect_is_unchanged_by_the_image_intersection,
    convex_polygon_clip_yields_the_image_primitive,
    decoded_image_becomes_a_texture_primitive_mapping_the_unit_square, image_pieces,
    image_with_a_closed_polygon_clip_drops_the_repeated_vertex,
    image_with_a_rectangular_clip_maps_the_visible_polygon,
    image_without_a_decoded_texture_draws_the_frame_and_reports_it,
    non_convex_polygon_clip_draws_one_fragment_per_convex_piece, piece_area, piece_holds,
};
pub(crate) use outside_clip_keeps_the_complement_region::{
    an_outside_imageclip_builds_complement_fragments_through_a_database,
    hidden_image_emits_no_fragment,
    image_adjustment_reaches_the_primitive_and_survives_a_transform,
    image_without_a_resource_key_is_reported_unresolved,
    outside_clip_covering_the_whole_image_draws_the_frame_and_reports_it,
    outside_clip_keeps_the_complement_region,
};
