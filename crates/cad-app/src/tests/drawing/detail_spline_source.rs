//! `DETAILVIEW` model source SPLINE (r189): an XY-plane spline whose sampled
//! points all lie inside the detail boundary with a `1e-6` margin is copied as
//! an exact SPLINE entity (same degree, knots, control points, weights and
//! closed flag; only the id, `DETAIL_<id>` layer and draw order change) and
//! emits no `drawing.detail_approx`. A spline touching or crossing the
//! boundary is sampled into clipped LINE chords and counted once by
//! `drawing.detail_approx`; a spline wholly outside contributes nothing.
//! Splines outside the model XY plane and splines with invalid NURBS data are
//! skipped without copying or counting.

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("open_spline.rs");
include!("spline_wholly.rs");
