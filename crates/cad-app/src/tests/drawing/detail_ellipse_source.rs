//! `DETAILVIEW` model source ELLIPSE (r187): an XY-plane ellipse wholly inside
//! the detail boundary is copied as an exact ELLIPSE entity (same center,
//! normal, major axis, ratio, start and sweep; only the id, `DETAIL_<id>`
//! layer and draw order change) and emits no `drawing.detail_approx`. An
//! ellipse touching or crossing the boundary is sampled into clipped LINE
//! chords and counted once by `drawing.detail_approx`; an ellipse wholly
//! outside contributes nothing. Ellipses outside the model XY plane and
//! ellipses with non-finite/non-positive parameters are skipped.

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("circle_boundary_copies.rs");
include!("rect_rotated.rs");
