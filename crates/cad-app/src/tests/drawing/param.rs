//! `PARAM` structural edits and the `param.<name>` value write (ADR-0043 D8/D9).
//!
//! These pin the cad-app half of the vertical slice: one command is one
//! transaction / one revision / one undo step; the parameter is the authority and
//! the element geometry is derived from it; a value edit goes through the
//! ordinary property command but never through the display-property grammar; and
//! every refusal (unknown name, unknown slot, no evaluator, mixed selection,
//! still-referenced delete) writes nothing.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::BlockDefinition;
use cad_domain::param::{
    Expr, ParamBindings, ParamConfig, ParamConfigTable, ParamKind, ParamRow, ParamSeq, ParamTable,
};

mod circle;
mod param_config_parent;
mod param_config_rederive;
mod param_config_set;
mod param_config_suppress;
mod param_config_switches_the_overlay_without_an_und;
mod param_configuration_table_edits_round_trip;
mod undo_and_redo_swap_the_parameter_row_and_rederiv;
pub(crate) use circle::{
    a_mixed_multi_selection_refuses_the_whole_write, app_with, bind, circle, configured_app,
    create, create_and_bind_drive_the_circle_radius_in_one_revision_each, geometry, insert_app,
    lock_layer, param_app, radius, redo, seq_of, set_property, stored_drawing, text, undo,
    undo_depth, value_edit_through_the_property_command_rewrites_the_radius, wide_polyline,
};
pub(crate) use param_config_parent::{
    configuration_parent_refuses_unknown_self_and_cycle_without_writes,
    configuration_parent_writes_the_link_without_an_undo_step,
};
pub(crate) use param_config_rederive::{
    an_active_configuration_edit_on_a_locked_layer_refuses_without_writes,
    configparent_on_the_active_configuration_rederives_immediately,
    configset_and_configunset_on_the_active_configuration_rederive_in_one_revision,
    configsuppress_on_the_active_configuration_keeps_last_good_and_unsuppress_rederives,
    configuration_edit_while_the_base_table_active_does_not_rederive,
    edits_that_leave_the_active_effective_table_unchanged_keep_geometry,
};
pub(crate) use param_config_set::{
    a_child_override_wins_over_the_parent_and_unset_returns_to_inheritance,
    configuration_set_refuses_unknown_names_and_invalid_expressions_without_writes,
    configuration_set_writes_an_override_without_an_undo_step,
    configuration_unset_removes_the_override_and_is_a_no_op_when_absent,
};
pub(crate) use param_config_suppress::{
    a_child_override_re_enables_a_parent_suppression_and_unset_returns_to_it,
    configuration_suppress_writes_a_suppression_without_an_undo_step,
    configuration_suppression_wins_over_an_override_and_unsuppress_restores_it,
    configuration_unsuppress_removes_the_suppression_and_is_a_no_op_when_absent,
};
pub(crate) use param_config_switches_the_overlay_without_an_und::{
    a_value_edit_refuses_a_parameter_the_active_config_overrides_or_suppresses,
    binding_an_insert_refuses_with_no_evaluator,
    param_config_switches_the_overlay_without_an_undo_step,
};
pub(crate) use param_configuration_table_edits_round_trip::{
    configuration_create_rename_and_delete_round_trip_without_an_undo_step,
    creating_a_configuration_with_an_unknown_parent_is_refused,
};
pub(crate) use undo_and_redo_swap_the_parameter_row_and_rederiv::{
    a_locked_layer_refuses_bind_and_parameter_value_writes,
    a_parameter_edit_rewrites_exactly_the_bound_closure_once, an_unknown_parameter_name_is_refused,
    binding_a_type_without_an_evaluator_is_refused, binding_an_unknown_slot_is_refused,
    deleting_a_referenced_parameter_is_refused, polyline_width_and_text_height_slots_update,
    rename_keeps_the_reference_working,
    undo_and_redo_of_a_bind_restore_the_exact_pre_bind_geometry,
    undo_and_redo_swap_the_parameter_row_and_rederive_the_geometry,
};
