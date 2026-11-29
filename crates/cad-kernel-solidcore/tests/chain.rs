//! End-to-end chain tests for the `solidcore` modeler: create → boolean →
//! mass properties, plus the refusals that keep the capability claim honest.
//!
//! These run the **real** pinned kernel (no mock, no golden): every volume below
//! is integrated by `solidcore` from the body this crate produced, so a wrong
//! conversion or a wrong winding shows up as a wrong number. Evidence boundary:
//! Linux x86-64, this repository's test profile. No GPU, no host, no other
//! platform is involved (ADR-0036).

#![allow(unused_imports, unused_macros)]
mod common;

use std::sync::Arc;

use cad_domain::{BrepSurface, CadError, DocumentId, TaskStamp, Transform3};
use cad_kernel_adapter::{
    execute_solid, BooleanOp, PrimitiveKind, PrimitiveSpec, SolidEdgeSelector, SolidModeler,
    SolidOperation, SolidOutcome, SolidRequest, SolidResult,
};
use cad_kernel_solidcore::{
    SolidCoreModeler, CHAMFER_FAILED, EDGE_NOT_FOUND, LIFT_REQUIRES_PLANAR, LIFT_UNSUPPORTED,
    NONUNIFORM_TRANSFORM, TYPE_KEY, UPSTREAM_VERSION,
};

use common::*;

#[path = "chain/chain_chamfer_refuses_bad_sizes_and_smooth_edges_and_h.rs"]
mod chain_chamfer_refuses_bad_sizes_and_smooth_edges_and_h;
#[path = "chain/chain_registration_and_capabilities_are_honest.rs"]
mod chain_registration_and_capabilities_are_honest;
#[path = "chain/chain_similarity_transform_scales_a_body_and_non_unifo.rs"]
mod chain_similarity_transform_scales_a_body_and_non_unifo;
pub(crate) use chain_chamfer_refuses_bad_sizes_and_smooth_edges_and_h::{
    chamfer_refusals_name_the_chamfer_family,
    chamfer_refuses_bad_sizes_and_smooth_edges_and_honours_cancellation,
};
pub(crate) use chain_registration_and_capabilities_are_honest::{
    a_cavity_result_is_refused_at_the_boolean_itself,
    a_disjoint_union_is_a_body_whose_next_lift_is_refused,
    a_through_hole_keeps_its_inner_loop_and_measures_exactly,
    authored_box_wedge_and_pyramid_have_their_closed_form_volumes,
    density_scales_the_inertia_tensor_but_not_the_geometry,
    empty_intersection_is_failed_never_a_success,
    mass_properties_of_a_unit_box_are_its_closed_forms,
    object_safe_and_shareable_as_a_trait_object, registration_and_capabilities_are_honest,
    subtract_corner_leaves_eleven_eighths,
};
pub(crate) use chain_similarity_transform_scales_a_body_and_non_unifo::{
    chamfer_on_a_wedge_base_edge_removes_its_prism, chamfer_refuses_a_point_far_from_every_edge,
    chamfer_selector, chamfer_with_an_asymmetric_second_distance_removes_its_prism,
    chamfered_unit_edge_removes_its_triangular_prism, invalid_input_is_rejected_before_kernel_work,
    pre_cancelled_request_returns_cancelled, probe_a_duplicated_face_is_refused_not_measured,
    probe_a_reversed_face_is_refused_not_measured,
    similarity_transform_scales_a_body_and_non_uniform_is_refused,
    two_threads_share_one_modeler_and_both_succeed,
};
