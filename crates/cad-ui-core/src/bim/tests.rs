//! Wire contract for the one BIM query command (ADR-0042 D11).
//!
//! These pin the **transport**, not the backend: the field names the frontend
//! parses (`camelCase`), the two `object` states, the four `value.kind` states,
//! the evidence and op spellings, and the explicit refusals for anything this
//! layer cannot express. A backend field rename breaks the compiler here; a wire
//! key rename breaks these assertions.
//!
//! Since the summary rides the query answer, the frozen shape includes the
//! `summary` block (`summary.total == total`); there is no second command.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_app::cad_query::QueryRequest;
use cad_db::{BimProperty, BimPropertySet, BimValue};
use cad_domain::{DocumentId, EntityId, RequestId, Revision};

mod no_document_answers_zero_identity_and_no_rows;
mod page_request;
pub(crate) use no_document_answers_zero_identity_and_no_rows::{
    a_property_value_round_trips_through_the_backend_value_types,
    a_zero_window_still_answers_the_matched_total_and_its_summary,
    no_document_answers_zero_identity_and_no_rows, the_backend_filter_is_built_without_guessing,
    the_property_summary_counts_the_declared_sets, the_summary_block_rides_the_query_response,
};
pub(crate) use page_request::{
    a_non_finite_real_is_refused_by_marker, a_query_response_carries_the_frozen_shape,
    a_real_is_carried_exactly_never_rounded, a_request_without_paging_uses_the_documented_defaults,
    an_entity_keyed_row_uses_the_entity_object,
    an_unknown_kind_is_named_through_the_filter_conversion,
    an_unknown_value_kind_is_refused_by_marker, assert_camel_case_keys, component_summary,
    page_request, request_json, source, the_four_value_kinds_become_the_backend_scalars,
    the_object_kind_has_exactly_two_states, the_op_and_evidence_spellings_are_lowercase_tokens,
    the_request_deserializes_every_field, the_request_serializes_with_camel_case_keys_only,
    wall_row,
};
