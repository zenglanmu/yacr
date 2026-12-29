//! `HOLE FACE` exact point-in-loop hole-centre material membership
//! (`face_inside`).
//!
//! The hole centre's material membership is now exact for loops made of
//! `Line`/`Circle`/`Arc` edges: the 2D even-odd ray parity against the true
//! curves (a boundary point at most `1e-9` from the loop is not strictly
//! inside), with a fallback to the sampled polygon only when an edge has no
//! exact 2D description (`Unsupported`, a tilted circular edge, ...). Ring
//! simplicity and inner-loop nesting are exact on the true curves since r129
//! (`hole_face_topology.rs`); r128 made outer/inner classification exact
//! against the candidate ring's true curves (on the other ring's sampled
//! vertices) and cross-ring edge intersection exact (`hole_face_cross.rs`).
//!
//! The helper contracts pin the analytic membership and show the sliver
//! between a circle and its 64-chord inscribed polygon: at the angle halfway
//! between two sampled vertices (`π/64`), the sampled chord is the apothem
//! `5·cos(π/64) ≈ 4.993977`, so a radius-4.999 point is outside the sampled
//! polygon and inside the true circle. The end-to-end fixture replaces the unit
//! box's top face loops and uses the shared fake modeler from `hole_face.rs`.

use super::*;
use cad_domain::{BrepCurve, BrepLoop, BrepPlacement, Point3};

use super::extrude_profile::{exact_target, refusal_text};
use super::hole::{run_hole, select, stored_shell_id, BODY};
use super::hole_face::{
    face_fixture, face_hole, face_of, top_face_mut, transform_of, with_exact, SHIFTED_SHELL,
};
use super::solids::{p, plane_face};

use crate::app_hole::face_region::face_distance::FaceFrame;
use crate::app_hole::face_region::face_inside::exact_point_strictly_inside_loop;
include!("exact_membership.rs");
include!("hole_face_refuses_centroid.rs");
