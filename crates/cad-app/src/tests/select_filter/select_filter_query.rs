//! Contract tests for the structured QSELECT / FILTER dialog semantics.
//!
//! Split out of `tests/select_filter.rs` to keep both files under the code-size
//! limit. Every operator/apply/scope combination asserts the exact selected
//! ref set (instance paths included), block-instance members are proven to be
//! selectable candidates, and the read-only (no revision/undo) guarantee is
//! pinned again here.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::command_payload::{
    FilterExpression, FilterLogic, FilterRequest, QSelectRequest, SelectionApply,
    SelectionOperator, SelectionPredicate, SelectionProperty, SelectionScope,
};
use crate::SelectionToolPayload;
use cad_db::BlockDefinition;

mod block_fixtures;
mod filter_logical;
mod predicate;
mod qselect_block_expansion_refusals;
mod qselect_member_properties;
mod qselect_nested_block_members_are_selectable;
pub(crate) use block_fixtures::{
    budget_block_app, cyclic_block_app, deep_block_app, paper_block_app, two_level_block_app,
};
pub(crate) use filter_logical::{
    filter_logical_operators_select_exact_id_sets,
    filter_nested_expression_is_balanced_and_read_only,
    filter_refuses_invalid_logical_arity_and_relative_types_by_name,
    qselect_and_filter_refuse_named_nfl_filters_by_name,
};
pub(crate) use predicate::{
    filter_payload, leaf, nested_block_app, predicate,
    qselect_apply_modes_exclude_and_append_exact_sets,
    qselect_current_selection_scope_filters_the_selection_only,
    qselect_operators_select_exact_id_sets, qselect_payload,
};
pub(crate) use qselect_block_expansion_refusals::{
    qselect_refuses_a_cyclic_block_chain, qselect_refuses_a_too_deep_block_chain,
    qselect_refuses_the_candidate_budget,
};
pub(crate) use qselect_member_properties::{
    qselect_layer_matches_the_insert_effective_layer, qselect_name_matches_the_root_block_name,
    qselect_space_reports_the_containing_space_not_the_block,
};
pub(crate) use qselect_nested_block_members_are_selectable::{
    qselect_current_selection_keeps_a_member_ref,
    qselect_selects_a_block_member_and_keeps_the_insert, qselect_selects_a_two_level_nested_member,
};
