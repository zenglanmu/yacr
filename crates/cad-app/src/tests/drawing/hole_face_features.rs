//! `HOLE FACE ... CBORE` / `HOLE FACE ... CSINK` selected-planar-face contracts.
//!
//! The fake modeler from `hole_face.rs` records the local cutter builds
//! (`ExtrudeProfile` or `Primitive(Cone)`), each `Transform` and each `Boolean
//! Subtract`, so the feature pair is pinned independently of the kernel: the
//! counterbore cylinder or countersink frustum is built in the same local frame
//! as the main hole, mapped by `translation(centroid) * rotation_between((0, 0,
//! -1), inward)`, and subtracted first, then the main cylinder. The real kernel
//! is not linked here.

use super::*;
use cad_domain::BrepCurve;
use cad_kernel_adapter::PrimitiveSpec;

use super::extrude_profile::{exact_target, refusal_text};
use super::hole::{run_hole, select, stored_shell_id, BODY};
use super::hole_face::{
    approx, expect_point, face_fixture, face_fixture_with, face_hole, face_of, slanted_face_body,
    transform_of, FaceHoleCall, SHIFTED_SHELL, TRANSFORMED_SHELL,
};
use super::solids::p;
include!("hole_face_cbore.rs");
include!("hole_face_csink.rs");
