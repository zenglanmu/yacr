#![allow(unused_imports, unused_macros)]
use super::*;
use crate::{Point3, SemanticGeometry, StyleId, TextAlignH, TextAlignV, TextLineSpacing};

mod a_number_parameter_binds_to_a_length_slot;
mod seq;
pub(crate) use a_number_parameter_binds_to_a_length_slot::{
    a_degenerate_slot_value_is_a_geometry_failure_not_a_unit_error,
    a_number_parameter_binds_to_a_length_slot, a_power_of_a_dimensioned_value_is_refused,
    affected_entities_include_direct_edits_and_referencing_bindings,
    affected_params_follow_references_transitively, an_if_branch_can_adopt_a_free_literal,
    an_if_does_not_evaluate_the_untaken_branch, an_if_with_two_fixed_branch_kinds_is_refused,
    an_unknown_slot_or_type_has_a_distinct_marker, apply_slot_rewrites_only_the_named_field,
    evaluation_is_deterministic, geometry_type_keys_are_the_descriptor_spellings,
    p1_nodes_are_flagged_for_the_minor_tier, p1_unary_pow_neg_and_if_evaluate,
    sqrt_of_a_length_is_refused, trigonometry_accepts_an_angle_and_rejects_a_length, values_of,
};
pub(crate) use seq::{
    a_bare_number_takes_the_row_kind, a_binding_of_the_wrong_kind_is_refused,
    a_dangling_reference_is_refused, a_free_number_adopts_the_fixed_kind,
    a_non_finite_literal_is_refused_at_row_validation,
    a_number_parameter_can_stand_in_for_a_length, a_number_parameter_scales_a_length,
    a_reference_to_another_dimension_is_a_unit_mismatch, a_self_reference_is_a_cycle,
    a_zero_sequence_or_empty_name_is_invalid, an_expression_over_the_depth_budget_is_refused,
    an_expression_over_the_node_budget_is_refused, an_indirect_cycle_is_detected,
    bindings_resolve_against_the_type_slot_registry, circle,
    dividing_a_length_by_an_angle_is_refused, dividing_a_number_by_a_length_is_refused,
    dividing_two_lengths_is_dimensionless, division_by_zero_is_an_invalid_value,
    duplicate_names_are_refused, multiplying_two_lengths_is_a_unit_mismatch,
    pi_is_dimensionless_and_multiplies_a_length, polyline,
    references_and_arithmetic_evaluate_in_order,
    renaming_keeps_the_sequence_and_frees_the_old_name, row, seq, table, text,
    too_many_rows_is_a_budget_refusal, two_number_parameters_multiply,
};
