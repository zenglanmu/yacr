//! Unit tests for the planar, cylindrical and spherical tangent mate deltas
//! and the pairing rules in `mate_tangent.rs`.

use super::assembly_mate::{dot, MateRef};
use super::mate_tangent::{sub, tangent_delta, tangent_pair_supported};
use cad_domain::{MateKind, Point3, Transform3};
include!("face_axis.rs");
include!("sphere_axis.rs");
