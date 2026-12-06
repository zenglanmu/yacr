//! Contract tests for the 2026-11-07 selection/filter/find/visibility batch.
//!
//! Pinned here: exact match sets, ASCII case-insensitivity, the named refusals,
//! the read-only guarantee (no revision bump, no undo entry) for every
//! selection/session command, and the one-transaction rule for `FIND` replace.
//! The picking/render half of the hidden set is pinned through the shared
//! visibility predicate and the renderer's `FLAG_HIDDEN` resolution.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{
    DbEntity, DbObject, DrawingDatabaseBuilder, EntityColor, EntityLineWeight,
    EntityRenderAttributes, EntityTransparency, Layer,
};
use cad_domain::{
    MLeaderPathType, MLeaderStyleValues, MLeaderTextAngle, MultiLeaderGeometry, StyleId,
};

mod select_filter_query;

mod getsel_accepts_layer_type_color_linetype_and_spa;
mod hidden_entities_are_not_pickable_or_rendered_as;
mod line_red;
pub(crate) use getsel_accepts_layer_type_color_linetype_and_spa::{
    find_refuses_an_empty_needle_and_report_only_replacement,
    find_replace_is_one_transaction_and_one_undo_step,
    find_replace_refuses_a_newline_on_single_line_text,
    find_report_is_read_only_and_case_insensitive_across_text_mtext_and_mleader,
    getsel_accepts_layer_type_color_linetype_and_space, hide_and_isolate_refuse_an_empty_selection,
    hide_isolate_and_unisolate_are_session_only,
    selectcount_counts_by_the_template_signature_and_is_read_only,
    selectcount_is_model_space_only_and_refuses_paper_space_by_name,
    ssx_and_selectcount_refuse_an_empty_selection,
};
pub(crate) use hidden_entities_are_not_pickable_or_rendered_as::{
    body_type_names_come_from_the_stored_source_class,
    find_replacement_rebuilds_the_multileader_display,
    hidden_entities_are_not_pickable_or_rendered_as_visible,
};
pub(crate) use line_red::{
    entity, entity_in, filter, filter_adds_and_refuses_empty_value, filter_app, ids, leader_style,
    line, model_ref, qselect_is_selection_only_and_refuses_unknown_property,
    qselect_matches_type_layer_color_and_linetype_case_insensitively,
    qselect_zero_matches_is_a_diagnostic_and_an_empty_selection, ref_ids, revision, run, text,
    text_value, undo_depth, CIRCLE, LEADER, LINE_PLAIN, LINE_RED, MTEXT, TEXT,
};
