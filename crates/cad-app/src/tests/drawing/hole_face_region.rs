//! `HOLE FACE` area centroid and face-region containment contracts.
//!
//! The selected planar face is synthesized by replacing the unit-box top face
//! loops (the same fixture shape `hole_face.rs` uses for a slanted face). The
//! fake modeler records the cutter `Transform`, so the hole centre is pinned
//! independently of the kernel; the real kernel is not linked here.
//!
//! The face centre is the area centroid of the face region (shoelace polygon
//! area/centroid, inner loops subtracted), not the old average of boundary
//! samples. The hole circle, with radius `max(main, CBORE, CSINK mouth)`, must
//! lie inside the outer loop and outside every inner loop with every boundary
//! edge at least `radius - 1e-9` away; otherwise `hole.face_bounds` and zero
//! writes.
//!
//! Ring topology is validated before the centroid arithmetic: `HOLE FACE`
//! requires exactly one outer loop that strictly contains every other loop and
//! pairwise-disjoint, non-nested inner loops. An illegal topology (for example
//! an inner loop equal to the outer loop) is now `hole.face_loops` and zero
//! writes, while a valid topology that cannot hold the hole circle stays
//! `hole.face_bounds`. The topology contracts live in `hole_face_loops.rs`.

use super::*;
use cad_domain::{BrepCurve, BrepLoop, Point3};

use super::extrude_profile::{exact_target, refusal_text};
use super::hole::{run_hole, select, stored_shell_id, BODY};
use super::hole_face::{
    approx, expect_point, face_fixture, face_hole, face_of, top_face_mut, transform_of, with_exact,
    FaceHoleCall, SHIFTED_SHELL, TRANSFORMED_SHELL,
};
use super::solids::{p, plane_face};
include!("hole_face_uses_area.rs");
include!("hole_face_refuses_degenerate.rs");
