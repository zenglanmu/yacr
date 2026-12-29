//! `DRAWVIEW` exact orthographic projection of model SPLINE geometry.
//!
//! A NURBS curve is affinely invariant: the view rotation maps every control
//! point and the paper plane flattens its z to 0, so the copy keeps the same
//! degree, knot vector, weights and `closed` flag with the projected control
//! polygon. Nothing is sampled and no new field/diagnostic is produced.
//! `DRAWVIEW` itself does not validate the NURBS definition, but a malformed
//! projected copy (control-point count below the degree, empty or mismatched
//! weight vector) is refused by the document geometry validation when the
//! copies are applied, with no view layers written. The viewport fit uses the
//! flattened control polygon's axis-aligned box (a conservative control-hull
//! bound, not the exact curve AABB).

use super::view_curves_helpers::*;
use super::*;
include!("drawview_top_keeps.rs");
include!("drawview_standard_projects.rs");
