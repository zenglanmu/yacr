//! `HOLE FACE` exact hole-circle fit distance contracts.
//!
//! The fit keeps the sampled polygon for loops that cannot be measured exactly
//! (the hole centre's material membership is exact for `Line`/`Circle`/`Arc`
//! loops since r124, `hole_face_inside.rs`), and the distance from the hole
//! centre to every `Line`/`Circle`/`Arc` boundary is the exact point-to-curve
//! distance (`face_distance`). The 64-chord
//! inscribed polygon of a circle is conservative: its edges sit at the
//! apothem `r·cos(π/64)` and never reach the true curve.
//!
//! The fixtures replace the unit box's top face loops (the same shape the
//! other `hole_face_*` contracts use); the fake modeler records the cutter
//! `Transform`, so the hole centre is pinned independently of the kernel.

use super::*;
use cad_domain::{BrepCurve, BrepLoop, BrepPlacement, Point3};

use super::extrude_profile::{exact_target, refusal_text};
use super::hole::{run_hole, select, stored_shell_id, BODY};
use super::hole_face::{
    face_fixture, face_hole, face_of, top_face_mut, transform_of, with_exact, SHIFTED_SHELL,
};
use super::solids::{p, plane_face};

use crate::app_hole::face_region::face_area::loop_area_centroid;
include!("hole_face_fit_uses.rs");
include!("exact_distance.rs");
