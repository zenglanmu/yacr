//! Wave 10 contracts: layer/view/session reports and named refusals.
//!
//! `-LAYER`, `-SCALELISTEDIT`, `-UNITS`, `LWEIGHT`, `COLOR` and `COPYHIST` are
//! read-only reports over data this build really stores. `LAYERSTATESAVE` and
//! `NEWVIEW` route their owning payload to the one session store; without that
//! payload they report the missing prompt. Ten names are stable named refusals.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::command_payload::LayerStateCommand;

mod dash_scalelistedit_refuses_to_delete_a_reference;
mod revision;
pub(crate) use dash_scalelistedit_refuses_to_delete_a_reference::{
    dash_scalelistedit_deletes_an_unreferenced_row,
    dash_scalelistedit_refuses_to_delete_a_referenced_scale,
    dash_scalelistedit_rename_to_the_stored_name_is_an_authoritative_no_op,
    dash_scalelistedit_writes_are_refused_in_viewer_mode,
};
pub(crate) use revision::{
    application_with_scale_table, dash_layer_list_cannot_ride_the_write_carrier,
    dash_layer_question_filters_by_cad_wildcard, dash_layer_question_with_no_match_reports_by_name,
    dash_layer_reports_the_real_table_without_writing,
    dash_scalelistedit_adds_a_row_in_one_revision,
    dash_scalelistedit_renames_a_row_and_cascades_the_cannoscale_value,
    dash_scalelistedit_reports_the_real_scale_table,
    every_wave10_refusal_answers_with_its_exact_stable_reason, execute,
    layerstatesave_routes_the_owning_payload_and_reports_without_it,
    newview_routes_a_view_save_payload_to_the_persisted_table,
    newview_routes_the_owning_payload_and_reports_without_it, only_layerstatesave_is_work_only,
    revision, row, session_token_reports_state_their_boundaries, REFUSALS,
};
