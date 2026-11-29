//! Synthetic window/crossing selection contracts (ADR 0014 B); not UI, GPU or
//! vendor validation.
#![allow(unused_imports, unused_macros)]
use std::sync::Arc;

use cad_app::interaction::SelectionMode;
use cad_app::{
    AppMode, Application, Command, CommandId, CommandOutcome, CommandPayload, Document,
    SelectionSet, SessionState, ToolState, Viewport,
};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::*;

#[path = "select_box/select_box_active_non_selecting_tool_refuses_visibly_with_a.rs"]
mod select_box_active_non_selecting_tool_refuses_visibly_with_a;
#[path = "select_box/select_box_doc.rs"]
mod select_box_doc;
pub(crate) use select_box_active_non_selecting_tool_refuses_visibly_with_a::{
    active_non_selecting_tool_refuses_visibly_with_a_zero_count,
    box_selection_follows_the_insert_layer_of_a_layer_zero_block_member,
    crossing_a_bulge_polyline_or_spline_falls_back_to_aabb,
    crossing_a_circle_or_arc_is_reported_approximate,
    crossing_a_straight_segment_is_reported_exact, crossing_precision,
    hatch_box_select_matches_an_equivalent_compound, hatch_geometry, layer_zero_member_fixture,
    single_entity_app, single_geometry_fixture,
};
pub(crate) use select_box_doc::{
    box_command, count, crossing_selects_straddling_and_fully_inside_items,
    degenerate_and_non_finite_rectangles_are_refused, entity, fixture,
    hidden_layer_items_are_filtered_and_overrides_reveal_them, line, logical_rect,
    merge_modes_apply_to_box_matches,
    opaque_geometry_is_refused_by_preflight_without_changing_selection,
    paper_space_is_unsupported_and_a_missing_document_is_invalid_input, point, precision,
    rectangle_touching_nothing_is_an_explicit_zero_result, reference,
    viewer_mode_is_allowed_for_box_selection, window_selects_only_fully_inside_visible_items, DOC,
    HIDDEN, HIDDEN_LAYER, INSIDE, OUTSIDE, STRADDLE, VIEWPORT,
};
