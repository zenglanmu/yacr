//! The plugin API's **mutating** lane: submission validation, routing and the
//! one commit operation, exercised through the real session funnel.

#![allow(unused_imports, unused_macros)]
use super::super::*;
use super::test_support::*;

mod fresh_session;
mod malformed_polyline_and_dbtext_payloads_are_refus;
pub(crate) use fresh_session::{
    a_bad_request_id_is_refused_by_name_and_kept_for_correlation,
    a_commit_creates_a_polyline_and_a_dbtext,
    a_commit_inserts_one_line_and_reports_the_new_revision,
    a_stale_expected_revision_is_the_named_conflict, a_submission_without_a_session_is_cad_waiting,
    a_translate_and_a_delete_address_the_created_entity, a_valid_request_id_is_accepted,
    an_unknown_namespace_is_refused_before_host_state, commit, commit_parameters, document_facts,
    error_of, fresh_session, line_insert, malformed_commit_requests_name_the_broken_field,
    submission, the_read_lane_is_not_a_mutation, the_session_result_queue_is_bounded_and_fifo,
};
pub(crate) use malformed_polyline_and_dbtext_payloads_are_refus::{
    malformed_polyline_and_dbtext_payloads_are_refused_by_field,
    set_selection_refuses_unknown_ids_and_malformed_bodies_by_name,
    set_selection_replaces_the_live_selection_and_clears_with_an_empty_list,
};
