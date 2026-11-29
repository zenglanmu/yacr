//! Contract tests for the structured QSELECT / FILTER dialog semantics.
//!
//! Split out of `tests/select_filter.rs` to keep both files under the code-size
//! limit. Every operator/apply/scope combination asserts the exact selected id
//! set, nested block members are proven not to be candidates, and the
//! read-only (no revision/undo) guarantee is pinned again here.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::command_payload::{
    FilterExpression, FilterLogic, FilterRequest, QSelectRequest, SelectionApply,
    SelectionOperator, SelectionPredicate, SelectionProperty, SelectionScope,
};
use crate::SelectionToolPayload;
use cad_db::BlockDefinition;

mod predicate;
mod qselect_nested_block_objects_are_never_selected;
pub(crate) use predicate::{
    filter_payload, leaf, nested_block_app, predicate,
    qselect_apply_modes_exclude_and_append_exact_sets,
    qselect_current_selection_scope_filters_the_selection_only,
    qselect_operators_select_exact_id_sets, qselect_payload,
};
pub(crate) use qselect_nested_block_objects_are_never_selected::{
    filter_logical_operators_select_exact_id_sets,
    filter_nested_expression_is_balanced_and_read_only,
    filter_refuses_invalid_logical_arity_and_relative_types_by_name,
    qselect_and_filter_refuse_named_nfl_filters_by_name,
    qselect_nested_block_objects_are_never_selected_or_counted,
};
