//! The `cad_api_call` contract tests.

#![allow(unused_imports, unused_macros)]
use super::*;

mod document;
mod the_current_selection_ignores_parameters;
pub(crate) use document::{
    a_snapshot_without_a_projection_is_named, an_empty_selection_is_a_fact_not_a_refusal, call,
    document, error_of, no_document_reports_an_empty_document_list, no_document_snapshot, snapshot,
    symbol_tables_call, tables, the_active_document_reports_the_nested_wire_shape,
    the_current_selection_dedupes_instanced_and_sub_element_refs_by_id,
    the_current_selection_reports_object_ids_in_selection_order,
    the_current_selection_without_a_document_is_no_document,
    the_documents_list_reports_the_same_descriptor, the_revision_matches_the_snapshot_database_id,
    the_revision_refuses_a_mismatched_database,
    the_revision_refuses_an_unparseable_snapshot_version,
    the_revision_refuses_missing_or_non_string_arguments,
    the_revision_without_a_document_is_no_document,
    the_symbol_tables_refuse_an_unusable_database_argument,
    the_symbol_tables_relay_a_failed_layer_projection, the_symbol_tables_report_the_frozen_shape,
    the_symbol_tables_without_a_document_is_no_document, value_of,
};
pub(crate) use the_current_selection_ignores_parameters::{
    an_unknown_operation_is_refused_before_snapshot_and_arguments,
    an_unknown_operation_is_the_stable_refusal, no_document_answers_a_null_document,
    no_snapshot_is_cad_waiting_for_every_served_operation, the_active_document_ignores_parameters,
    the_current_selection_ignores_parameters, the_read_only_flag_travels_unchanged,
    the_reply_omits_the_absent_half, the_snapshot_serializes_as_the_frozen_wire_shape,
};
