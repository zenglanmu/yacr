//! `SWEEP` multi-segment straight path: translated exact section chain.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_geometry::clamped_uniform_knots;
include!("multi_segment.rs");
include!("non_coplanar.rs");
