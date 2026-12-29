//! Unit tests for the conical-face/conical-face tangent delta
//! (`mate_tangent_cone_pair.rs`) and the pairing rules it must not disturb.
//!
//! The two tangent-plane families are fixed by `flipped`: the unflipped family
//! uses `s = +1` and the flipped family `s = -1` in
//! `n = s sin(theta1) d1 + cos(theta1) w1`. Each test recomputes the expected
//! plane normal and contact ruling from the first cone, checks the second
//! cone's target axis and apex, checks the two cones sit on opposite sides of
//! the plane and share the positive ruling direction, then re-solves the
//! settled pair (the identity) and repeats the solve (a bitwise-identical
//! matrix).

use super::mate_tangent::{tangent_delta, tangent_is_plane_cylinder, tangent_pair_supported};
use super::mate_tangent_cone::{tangent_delta_cone, tangent_pair_supported_cone};
use super::MateRef;
use cad_domain::{Point3, Transform3};
include!("cone_second.rs");
include!("plane_cone_sphere.rs");
