//! MULTILEADER P7b-1 migration tests (ADR 0019 decision C).
//!
//! Display equivalence against the pre-migration `Compound` output, verbatim
//! field preservation, rigid-transform rebuild, transform refusals and the
//! block/tolerance content split.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::tests_display_dimension_multileader::{
    count_meshes, find_text, has_polyline, has_spline, mleader_with_style, request,
};

// ---- MULTILEADER P7b-1 migration (ADR 0019 decision C) ----

mod approx_value;
mod entity_and_per_line_arrowhead_handles_that_disag;
mod reserved_bag_keeps_breaks_background_columns_and;
pub(crate) use approx_value::{
    approx_point, approx_value, migrated,
    migrated_spline_multileader_display_matches_the_pre_p7b_compound,
    migrated_straight_multileader_display_matches_the_pre_p7b_polyline,
    migrated_text_preserves_its_fields_and_attachment_mapping,
    migration_preserves_mask_indices_line_overrides_and_plane, points,
};
pub(crate) use entity_and_per_line_arrowhead_handles_that_disag::entity_and_per_line_arrowhead_handles_that_disagree_are_both_named;
pub(crate) use reserved_bag_keeps_breaks_background_columns_and::{
    block_and_tolerance_content_reach_the_one_variant,
    entity_level_custom_arrowhead_is_a_named_deviation,
    multileader_refuses_scale_mirror_and_non_uniform_transform,
    multileader_rotation_moves_geometry_and_rebuilds_display,
    multileader_translation_moves_geometry_and_rebuilds_display,
    reserved_bag_keeps_breaks_background_columns_and_line_bits,
};
