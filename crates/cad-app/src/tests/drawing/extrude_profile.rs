//! `EXTRUDE` command contracts.
//!
//! A **fake** modeler answers `ExtrudeProfile` with the unit box, so the command
//! layer (profile validation, direction/sign mapping, one-transaction insert) is
//! pinned independently of the kernel. The real extrusion is exercised by
//! `cad-kernel-solidcore/tests/extrude_profile.rs`.
//!
//! Every refusal below happens before the transaction: zero revision, zero undo,
//! and the profile rows stay exactly as they were.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DrawingDatabaseBuilder, Layer};
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};
use std::sync::{Arc, Mutex};

use super::solids::{p, unit_box};

mod feature_edit;

mod feature_delete;

mod feature_reorder;

mod feature_suppress;

mod dimconstraint_angular_refuses_a_reflex_or_missin;
mod exact_target;
mod line_a;
mod midplane;
mod rebuild_chain;
mod rollback;
pub(crate) use dimconstraint_angular_refuses_a_reflex_or_missin::{
    dimconstraint_angular_refuses_a_reflex_or_missing_value,
    dimconstraint_radius_and_diameter_drive_a_circle,
    dimconstraint_radius_refuses_a_line_and_a_non_positive_value,
};
pub(crate) use exact_target::{
    a_conflicting_constraint_leaves_relations_and_geometry_untouched, apply, constraint_app,
    cut_app, delconstraint_drops_the_selected_relations_without_moving_geometry,
    dimconstraint_angular_sets_the_angle_between_two_lines,
    dimconstraint_refuses_a_non_positive_value_before_writing,
    dimconstraint_sets_and_replaces_the_driving_length, exact_target,
    extrudecut_extrudes_the_profile_through_the_target_and_subtracts_in_place,
    extrudecut_requires_both_a_profile_and_a_target,
    geomconstraint_horizontal_solves_both_lines_and_undoes,
    geomconstraint_parallel_and_equal_hold_on_two_lines,
    geomconstraint_refuses_missing_or_wrong_selection_before_writing,
    geomconstraint_solves_the_whole_session_relation_set, line_of, C_LINE_A, C_LINE_B,
};
pub(crate) use line_a::{
    a_carrier_without_a_modeler_refuses_by_name,
    a_circle_is_a_push_pull_profile_but_an_open_chain_is_not,
    a_closed_polyline_is_a_push_pull_profile_and_the_probe_writes_nothing,
    a_line_ring_is_a_push_pull_profile, a_negative_distance_extrudes_along_minus_z,
    a_non_planar_chain_is_refused_by_name, a_sub_element_or_instance_reference_is_never_a_profile,
    a_zero_distance_is_refused_by_name, an_arc_profile_is_refused_by_name,
    an_open_chain_is_refused_by_name_and_writes_nothing, app_with, closed_rect, command_with_refs,
    extrude_inserts_one_new_solid_and_keeps_the_profile, line, rectangle, refs, refusal_text,
    set_distance, with_modeler, CutCall, ExtrudeCall, FakeCutModeler, FakeExtrudeModeler, ARC,
    LINE_A, LINE_B, LINE_C, LINE_D, TARGET_BODY,
};
