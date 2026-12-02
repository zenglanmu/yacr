//! Contract tests for the kernel-independent solid modelling seam.

#![allow(unused_imports, unused_macros)]
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use cad_domain::{
    BrepCurve, BrepData, BrepFace, BrepLoop, BrepShell, BrepSurface, Diagnostic, DocumentId,
    Point3, TaskStamp, Transform3,
};

mod extrude_profile;

use super::*;
use crate::codes;

mod p;
mod registration;
mod request_validation_rejects_invalid_transforms;
pub(crate) use p::{
    assert_dimension_error, box_spec, chamfer_validation_rejects_bad_distances_and_selectors,
    cube_brep, cylinder_spec, fillet_validation_rejects_bad_radii_and_selectors, p,
    primitive_validation_accepts_well_formed_specs, primitive_validation_rejects_non_finite_origin,
    primitive_validation_rejects_zero_negative_and_non_finite, request,
    request_validation_rejects_bad_density, request_validation_rejects_empty_operands, square_face,
    stamp,
};
pub(crate) use registration::{
    assert_send_sync, toy_modeler_honours_pre_and_post_cancellation,
    toy_modeler_is_object_safe_and_shareable_across_threads,
    toy_modeler_maps_bad_input_to_invalid_input, toy_modeler_refuses_undeclared_capability,
};
pub(crate) use request_validation_rejects_invalid_transforms::{
    a_curved_operand_needs_the_nurbs_capability,
    a_modeler_without_nurbs_refuses_a_curved_operand_by_name,
    capability_probe_reports_per_family_flags,
    offset_face_validation_accepts_either_sign_and_rejects_zero,
    outcome_accessors_separate_body_and_mass, request_validation_rejects_invalid_transforms,
    ToyModeler,
};
