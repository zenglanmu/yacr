//! `HOLE FACE` exact area and area centroid for `Line`/`Circle`/`Arc` boundary
//! loops (closed-form Green-theorem integrals).
//!
//! The helper contracts pin the exact loop integrals against analytic values
//! and show where they differ from the 64-chord sampled polygon; the
//! end-to-end contracts pin the cutter `Transform` translation (the hole
//! centre) for a circular inner loop, a pure semicircle, a full circle and a
//! line+arc slot. Ring topology (simplicity, nesting and outer/inner
//! classification) is exact on the true curves for `Line`/`Circle`/`Arc` loops
//! since r128/r129; the hole centre's material membership is exact for
//! `Line`/`Circle`/`Arc` loops (`hole_face_inside.rs`) and the hole-circle fit
//! measures the exact curve distance (`hole_face_fit.rs`), so the fit-only
//! cases live there.

use super::*;
use cad_domain::{BrepCurve, BrepLoop, BrepPlacement, Point3};

use super::extrude_profile::{exact_target, refusal_text};
use super::hole::{run_hole, select, stored_shell_id, BODY};
use super::hole_face::{
    face_fixture, face_hole, face_of, top_face_mut, transform_of, with_exact, SHIFTED_SHELL,
};
use super::solids::{p, plane_face};
include!("loop_area.rs");
include!("hole_face_uses.rs");
