//! `HOLE FACE` exact cross-ring intersection contracts (`face_intersect`).
//!
//! `an inner loop crosses the outer loop` and `inner loops overlap` now test
//! every pair of `Line`/`Circle`/`Arc` edges analytically on the true curves,
//! with a fallback to the sampled polygon `rings_intersect` only when a loop
//! has an edge without an exact 2D line/circle/arc description. The outer/inner
//! classification's "strictly contains the other ring's vertices" test also
//! uses the exact point-in-loop membership of the candidate ring (per sampled
//! vertex, sampled fallback).
//!
//! The leaked r127 defect: an inner circle of radius 4.995 at centre distance 5
//! from a radius-10 outer circle is 0.005 inside the true outer circle, while
//! the inner circle's sampled 64-gon vertices near the offset direction fall
//! outside the outer circle's 64-chord polygon. The sampled classification and
//! the sampled cross-ring intersection both refused the face; the exact tests
//! accept it and still refuse true tangency, crossing and overlapping inner
//! loops.
//!
//! The planar-face fixtures replace the unit box's top face loops and use the
//! shared fake modeler from `hole_face.rs`, so every refusal is pinned before
//! any kernel call or transaction.

use super::*;
use cad_domain::{BrepCurve, BrepLoop, BrepPlacement, Point3};

use super::extrude_profile::{exact_target, refusal_text};
use super::hole::{run_hole, select, stored_shell_id, BODY};
use super::hole_face::{
    face_fixture, face_hole, face_of, top_face_mut, transform_of, with_exact, SHIFTED_SHELL,
};
use super::solids::p;

use crate::app_hole::face_region::face_distance::FaceFrame;
use crate::app_hole::face_region::face_intersect::exact_rings_intersect;
include!("exact_rings.rs");
include!("exact_rings_intersect.rs");
