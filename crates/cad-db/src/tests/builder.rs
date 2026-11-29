//! Import builder validation, scene identity, and render attributes.

#![allow(unused_imports, unused_macros)]
use super::*;

mod a_non_finite_or_non_positive_linetype_scale_sani;
mod builder_rejects_dangling_layer_reference;
pub(crate) use a_non_finite_or_non_positive_linetype_scale_sani::{
    a_block_source_handle_resolves_to_its_definition, a_non_finite_block_base_point_is_refused,
    a_non_finite_or_non_positive_linetype_scale_sanitises_to_the_identity,
    a_nonzero_block_source_handle_round_trips, an_empty_block_name_is_not_registered,
    an_unresolved_name_registration_exposes_no_metadata,
    block_by_name_prefers_exact_then_falls_back_to_ascii_case_insensitive,
    block_metadata_round_trips_name_and_base_point, duplicate_block_names_are_last_registered_wins,
    empty_block, metadata_for_a_missing_block_is_rejected_by_finish,
};
pub(crate) use builder_rejects_dangling_layer_reference::{
    a_stored_entity_linetype_scale_round_trips_with_either_provenance,
    builder_accepts_consistent_database_and_computes_bounds,
    builder_rejects_dangling_layer_reference, byblock_color_and_lineweight_stay_symbolic,
    code_page_is_absent_by_default_and_survives_the_builder,
    construction_nonce_distinguishes_databases_and_survives_clone, db_with_attributes,
    render_attributes_default_to_by_layer_and_opaque,
    render_attributes_round_trip_through_the_database,
    scene_identity_distinguishes_same_id_different_content,
    the_entity_linetype_scale_defaults_to_the_identity,
    the_point_display_style_defaults_to_the_dwg_defaults_and_survives_the_builder,
};
