//! Contract tests for the AutoCAD point display style (`$PDMODE` / `$PDSIZE`)
//! as the overlay consumes it.
//!
//! Split out of `overlay/point_markers.rs` so both files stay under the
//! 1000-line code limit. The assertions are geometric (vertex counts and offsets,
//! never pixels): the overlay is `Lines`-only, so a glyph is fully described by
//! its segment list.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::layers::LayerOverrideSet;
use crate::render_scene::CadSceneController;
use crate::viewer_config::OverlayVisibility;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{DatabaseId, EntityId, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId};
use cad_representation::SpaceSelection;
use std::sync::Arc;

mod bare_32_and_33_keep_the_base_bit_decoding_and_on;
mod p;
pub(crate) use bare_32_and_33_keep_the_base_bit_decoding_and_on::{
    a_3d_view_stays_markerless_even_with_an_absolute_pdsize,
    an_unsupported_base_mode_with_a_surround_draws_the_ring_and_no_base_glyph,
    bare_32_and_33_keep_the_base_bit_decoding_and_only_add_the_ring, drawing_with_point,
    point_entity, the_cap_counts_markers_not_surround_vertices,
    the_point_style_participates_in_the_overlay_fingerprint,
    the_scene_assembly_draws_the_drawings_point_style,
    unexpressible_modes_are_refused_by_name_instead_of_substituted,
};
pub(crate) use p::{
    a_negative_pdsize_is_a_percentage_of_the_viewport_height,
    a_positive_pdsize_is_an_absolute_drawing_unit_size,
    a_zero_pdsize_keeps_the_viewport_relative_fraction,
    an_unusable_pdsize_falls_back_to_the_viewport_relative_size_once, assert_closed_ring,
    assert_offsets, assert_partial, codes, each_implemented_base_mode_draws_its_documented_glyph,
    mode_100_is_a_tick_with_both_surrounds_and_no_invented_base_glyph,
    mode_35_is_a_cross_inside_one_closed_sixteen_segment_ring,
    mode_66_is_a_plus_inside_a_four_segment_square_at_half_extent,
    mode_zero_is_an_honest_plus_approximation_not_a_dot, offsets, offsets_at, offsets_of_batch,
    overlay_at, p, square_offsets, style, vertices, viewport, RING_SEGMENTS,
};
