//! `DETAILVIEW ELLIPSE cx cy rx ry [angle-deg]` with a rotation angle: the
//! clipped copies, the exact ELLIPSE border (major axis rotated by the angle),
//! the rotated AABB fitted into the detail viewport, and the parent-view `A`
//! label anchored at the rotated parametric 45° point.
//!
//! The fixture model is centered at the origin with crossing lines: `y = 0`
//! and `x = 0` (`-20..20`), the diagonal `y = x`, a short fully inside segment
//! `(0,0)-(1,1)` and the polyline `(-20,5)-(20,5)-(20,15)` (its second segment
//! lies outside every rotated ellipse of this fixture).

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("ellipse_detail_rotated.rs");
include!("ellipse_detail_normalises.rs");
