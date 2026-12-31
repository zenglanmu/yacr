//! `MLEADEREDIT`'s per-line overrides and the `MLEADER` creation options.
//!
//! Both are the 2026-11-12 follow-up of the MULTILEADER wave: the two per-line
//! fields DXF carries behind the `LEADER_LINE 93` override word (path type `170`,
//! arrowhead size `40`) are now editable one line at a time, and creation accepts
//! the dogleg length/direction and the text attachment pair instead of forcing the
//! resolved style value.
//!
//! Every real edit is one stored definition per selected leader, committed in one
//! transaction / one undo step. Every refusal is named and writes nothing: the
//! revision and the undo depth are asserted unchanged, exactly like the sibling
//! `tests::extended_w9_mleader` contracts.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};

mod mleader_creation_options_land_in_the_stored_geom;
mod mleader_text_edit;
mod mleaderedit_spline_path;
mod p3;
pub(crate) use mleader_creation_options_land_in_the_stored_geom::{
    mleader_creation_options_land_in_the_stored_geometry,
    mleader_creation_refuses_an_unusable_option_by_name,
    mleader_creation_stays_on_the_style_values_when_no_option_is_typed,
};
pub(crate) use mleader_text_edit::{
    create_leader, leader_display_texts,
    mleaderedit_text_converts_line_breaks_like_the_shared_text_policy,
    mleaderedit_text_is_all_or_nothing_across_the_selection,
    mleaderedit_text_no_ops_when_the_leader_already_stores_the_string,
    mleaderedit_text_refuses_a_viewer_session_and_an_empty_selection_without_writing,
    mleaderedit_text_refuses_an_empty_or_too_long_string_by_name,
    mleaderedit_text_refuses_non_text_content_by_name_and_writes_nothing,
    mleaderedit_text_replaces_the_annotation_and_rebuilds_the_display_in_one_undo_step,
};
pub(crate) use mleaderedit_spline_path::{
    mleaderalign_moves_the_annotation_and_keeps_a_spline_path,
    mleaderedit_pathtype_invisible_still_draws_no_path,
    mleaderedit_pathtype_spline_refuses_budget_and_degenerate_paths_by_name,
    mleaderedit_pathtype_switches_spline_and_line_on_the_current_vertices,
};
pub(crate) use p3::{
    app_with, approx, create_payload, edit_payload, execute, fixture_leader, leader, leader_of,
    mleaderedit_arrowsize_refuses_an_unusable_size_by_name,
    mleaderedit_arrowsize_stores_the_line_override,
    mleaderedit_bystyle_clears_the_override_and_restamps_the_style_value,
    mleaderedit_override_no_ops_when_the_line_already_stores_the_value,
    mleaderedit_override_refuses_an_out_of_range_index_by_name,
    mleaderedit_pathtype_stores_the_line_override_in_one_undo_step, model_entities, p3, revision,
    select, the_leader, undo_depth,
};
