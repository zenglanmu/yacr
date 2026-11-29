#![allow(unused_imports, unused_macros)]
use super::*;

mod line_becomes_a_lines_primitive;
mod opaque_geometry_is_reported_unsupported_not_empt;
pub(crate) use line_becomes_a_lines_primitive::{
    fragment_carries_the_source_entity_draw_order,
    large_compound_preserves_every_child_and_parent_selection_identity,
    line_becomes_a_lines_primitive, missing_sfnt_glyphs_are_explicitly_reported,
    multi_ring_hatch_fill_flows_through_the_mesh_path,
    nested_compound_preserves_child_order_and_unsupported_diagnostics,
    point_entity_emits_no_zero_length_line_in_the_base_scene,
    point_inside_a_compound_keeps_its_partial_verdict_and_diagnostic,
    sfnt_text_provider_emits_meshes_without_outline_lines,
    shx_text_provider_keeps_outline_lines_when_font_is_available,
    text_with_no_named_font_shapes_through_the_fallback_chain,
    whitespace_sfnt_text_is_a_valid_empty_representation,
};
pub(crate) use opaque_geometry_is_reported_unsupported_not_empt::{
    duplicate_provider_type_key_is_rejected,
    mirrored_text_reflects_glyph_geometry_across_its_vertical_axis,
    opaque_geometry_is_reported_unsupported_not_empty_success,
};
