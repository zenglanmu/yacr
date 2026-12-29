//! `HOLE FACE <diameter> <depth|THROUGH> [CBORE ... | CSINK ...]`
//! selected-planar-face contracts.
//!
//! A fake modeler records the `ExtrudeProfile`, `Primitive`, `Transform` and
//! `Boolean Subtract` requests so the face form is pinned independently of the
//! kernel: each cutter is built in a local frame (circle at the origin, normal
//! +Z, extruded along -Z; or the countersink cone bottom at `(0, 0, -height)`),
//! mapped through `translation(centroid) * rotation_between((0, 0, -1), inward)`
//! and subtracted from the target. The real kernel is not linked here.

use super::*;
use cad_domain::{
    BodyExact, BrepCurve, BrepData, BrepPlacement, BrepSurface, Point3, SemanticGeometry,
    Transform3,
};
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, PrimitiveSpec, SolidModeler, SolidOperation,
    SolidOutcome, SolidProduct, SolidRequest, SolidResult,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use super::extrude_profile::{app_with, exact_target, line, refusal_text};
use super::hole::{hole_fixture, run_hole, select, stored_shell_id, HoleCall, BODY};
use super::solids::{p, plane_face, unit_box};
include!("hole_face_top.rs");
include!("hole_face_refuses.rs");
