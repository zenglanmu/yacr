//! EXPLODE INSERT/nested-block contract tests (ADR 0016 decision G).
//!
//! Split out of `explode.rs` to keep that file under the file-size limit. These
//! cover the one-level INSERT decomposition, the placement bake, the nested and
//! self-referential block references, and the refusal set for INSERTs.

#![allow(unused_imports, unused_macros)]
use super::explode::*;
use super::*;

mod explode_insert_with_a_mirrored_arc_member_fails;
mod insert_app;
pub(crate) use explode_insert_with_a_mirrored_arc_member_fails::{
    explode_a_self_referential_block_once_yields_the_self_reference_without_recursion,
    explode_explmode_one_is_the_default_and_decomposes_the_representable_subset,
    explode_explmode_zero_refuses_a_non_uniform_insert_without_writing,
    explode_explmode_zero_still_explodes_a_uniform_insert,
    explode_insert_with_a_mirrored_arc_member_fails_the_whole_command,
    explode_nested_block_reference_member_stays_a_block_reference,
    explode_non_uniform_insert_turns_an_arc_member_into_an_exact_elliptical_arc,
    explode_of_the_produced_nested_reference_yields_its_members_on_the_next_explode,
    nested_block_app,
};
pub(crate) use insert_app::{
    explode_insert_with_a_text_member_still_fails_the_whole_command,
    explode_non_uniform_insert_places_the_member_exactly,
    explode_non_uniform_insert_refuses_an_unrepresentable_member_by_name,
    explode_non_uniform_insert_turns_a_circle_member_into_an_exact_ellipse,
    explode_refuses_a_minsert_compound_by_name, explode_refuses_an_xref_block_reference_by_name,
    explode_uniformly_scaled_insert_bakes_the_placement_and_keeps_member_layers, insert_app,
};
