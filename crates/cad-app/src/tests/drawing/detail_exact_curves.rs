//! `DETAILVIEW` copies a model CIRCLE whose whole circle (or a model ARC whose
//! arc segment, r179) lies inside the detail boundary as an exact CIRCLE/ARC
//! entity (same center, normal, radius, start and sweep; only the id,
//! `DETAIL_<id>` layer and draw order change) and emits no
//! `drawing.detail_approx` diagnostic for it. Curves crossing or outside the
//! boundary keep the sampled clipped LINE approximation; the conservative
//! inside tests for the circle, rectangle, rotated-ellipse and polygon
//! boundaries are covered here.

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("circle_boundary_copies_wholly.rs");
include!("ellipse_boundaries.rs");
