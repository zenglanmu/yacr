//! M1-M7 writer regression coverage: limits, styles, text, dynamic blocks and INSERT.

#![allow(unused_imports, unused_macros)]
use super::*;

// ---------------------------------------------------------------------------
// M1/M2/M3/M4/M5/M6/M7 regression coverage.
// ---------------------------------------------------------------------------

mod aligned_text_writes_the_alignment_point_and_roun;
mod entity;
mod non_unit_display_scale_is_reported_and_the_sourc;
pub(crate) use aligned_text_writes_the_alignment_point_and_roun::{
    aligned_text_writes_the_alignment_point_and_round_trips,
    centimetre_import_exports_as_insunits_five,
    dynamic_block_visibility_exports_only_visible_members,
    insert_applies_rotation_and_scale_in_the_right_order,
    insert_cycle_is_dropped_with_an_explicit_reason,
    insert_depth_beyond_the_limit_is_an_explicit_error, mtext_writes_the_attachment_point,
    unit_context_maps_to_insunits,
};
pub(crate) use entity::{
    base_builder, by_layer_colour_is_written_symbolically_and_keeps_the_layer_colour,
    by_layer_linetype_and_lineweight_are_written_symbolically,
    by_layer_transparency_is_written_symbolically,
    dangling_style_id_is_substituted_and_reported_as_a_conversion, entity,
    oversized_polyface_mesh_is_dropped_not_corrupted, transparency_and_linetype_scale_are_written,
};
pub(crate) use non_unit_display_scale_is_reported_and_the_sourc::{
    entities_are_emitted_in_draw_order,
    non_unit_display_scale_is_reported_and_the_source_unit_still_written,
    unit_display_scale_of_one_or_unknown_does_not_report_a_scale_note,
};
