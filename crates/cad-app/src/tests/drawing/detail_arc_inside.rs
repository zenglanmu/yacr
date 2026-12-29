//! `DETAILVIEW` tests for the arc-segment inside decision (r179): a model ARC
//! that lies wholly inside the detail boundary is copied as an exact ARC even
//! when its full circle leaves the boundary (r174 copied it only when the
//! whole circle was inside). The circle and rectangle boundaries are exact;
//! the ellipse and polygon boundaries sample the arc conservatively. Full-turn
//! arcs keep the whole-circle decision, and negative sweeps and arcs crossing
//! angle 0 are judged on their actual parameter interval.

use super::*;
use crate::tests::inquiry::app_from_builder;
use std::f64::consts::{FRAC_PI_2, PI, TAU};
include!("circle_boundary.rs");
include!("full_turn.rs");
