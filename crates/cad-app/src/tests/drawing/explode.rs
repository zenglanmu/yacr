//! EXPLODE edit-command contract tests (ADR 0016 decision G).
//!
//! Pins the one-level decomposition (polyline → segments + arcs, INSERT → members
//! with the placement baked in under the cycle/depth guard, Compound → every
//! child including the hatch fill), the explicit refusal set (nothing written),
//! the one-transaction/one-undo-step shape, and the declared member-layer and
//! dynamic-visibility rules.

#![allow(unused_imports, unused_macros)]
use super::*;

mod explode_multileader_produces_leader_lines_text_a;
mod explode_refuses_a_selection_with_nothing_decompo;
mod part;
pub(crate) use explode_multileader_produces_leader_lines_text_a::explode_multileader_produces_leader_lines_text_and_arrow_mesh;
pub(crate) use explode_refuses_a_selection_with_nothing_decompo::{
    dimension_definition, dimension_style,
    explode_dimension_produces_its_display_children_and_deletes_the_source,
    explode_first_class_hatch_keeps_boundary_and_fill,
    explode_insert_with_a_hatch_member_keeps_the_in_block_refusal,
    explode_refuses_a_dimension_like_compound_by_type_key,
    explode_refuses_a_non_decomposable_child_explicitly_by_kind,
    explode_refuses_a_selection_with_nothing_decomposable_and_writes_nothing,
    explode_refuses_image_and_mask_by_policy_not_by_the_transform_layer, hatch_geometry,
};
pub(crate) use part::{
    app_from, app_with_layers, entity_count, explode,
    explode_closed_polyline_with_bulge_yields_segments_and_arcs,
    explode_compound_keeps_every_child_including_hatch_fill,
    explode_is_one_transaction_one_undo_step_and_undo_restores_the_source_exactly,
    explode_straight_closed_polyline_yields_only_lines_including_the_closing_segment,
    image_geometry, insert, line, mask_geometry, model_geometry, model_lines, near, non_uniform,
    part, polyline, polyline_app, select_one, single_app, text_geometry, undo_depth,
};
