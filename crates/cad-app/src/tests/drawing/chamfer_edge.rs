//! ADR-0036 P2.0: `CHAMFEREDGE` command contracts.
//!
//! The contracts use a **fake** [`SolidModeler`] that answers the `Chamfer`
//! operation with a hand-built planar box plus one extra face (the cut), so the
//! command layer is pinned independently of the kernel. The real kernel is
//! exercised by `cad-cli-tools/tests/solid_command.rs`.
//!
//! Pinned here: one in-place replacement (same id, one revision, one undo), the
//! face-ref → body collapse, the asymmetric/symmetric distance mapping, the
//! `chamferedge.applied` diagnostic, and every named refusal with **zero**
//! revision/undo change. `cad-app` never pre-judges body curvature: the kernel's
//! `solid.lift_requires_planar` / `solid.edge_not_found` answers pass through.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::tasks::{SolidBooleanOperand, SolidBooleanPlan};
use crate::tests::inquiry::app_from_builder;
use cad_db::{DrawingDatabaseBuilder, Layer, Layout};
use cad_domain::LayoutId;
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult, SolidUnsupportedReason,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::solids::{p, unit_box};

mod an_asymmetric_distance_rides_the_second_set_back;
mod body_a;
pub(crate) use an_asymmetric_distance_rides_the_second_set_back::{
    a_block_instance_member_is_not_addressable, a_body_and_its_own_face_ref_are_one_body_not_two,
    a_body_without_exact_geometry_is_not_exact,
    a_carrier_without_a_modeler_refuses_by_name_and_writes_nothing,
    a_curved_body_refusal_passes_through_as_solid_lift_requires_planar,
    a_face_ref_selection_collapses_to_the_owning_body,
    a_kernel_failure_is_reported_with_its_named_reason, a_line_is_not_a_solid,
    a_none_payload_is_refused_before_any_kernel_work, a_paper_space_body_is_not_model_space,
    a_seed_far_from_every_edge_passes_through_as_solid_edge_not_found, a_sheet_body_is_not_a_solid,
    a_sub_element_of_non_body_geometry_is_not_addressable,
    an_asymmetric_distance_rides_the_second_set_back, an_empty_selection_is_refused,
    an_erased_body_is_a_selection_change, chamfer_refuses_while_a_solid_boolean_runs,
    the_distance_predicate_refuses_zero_negative_nan_and_over_the_seam_bound,
    the_distances_are_validated_at_execute_not_at_tool_start, two_distinct_bodies_are_refused,
    BlockingBooleanModeler,
};
pub(crate) use body_a::{
    app_with_bodies, assert_wrote_nothing, body_entity, body_ref, chamfer_command,
    chamfer_edge_applies_in_place_with_one_transaction_and_one_undo, chamfered_box, display_mesh,
    exact_box, face, face_ref, line_entity, line_loop, refusal_text, set_distances, stored_brep,
    unit_box_faces, with_modeler, Answer, ChamferCall, FakeChamferModeler, BODY_A, BODY_B, LINE_A,
};
