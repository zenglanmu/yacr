//! `DRAWVIEW` exact orthographic projection of model ELLIPSE geometry:
//! paper-parallel ellipses keep their shape, circular images become
//! CIRCLE/ARC, edge-on planes collapse to LINE segments spanning the projected
//! parameter range, and tilted planes project to exact ELLIPSE / elliptical
//! arcs. Point assertions compare each copied parameter point with the
//! authored view projection (`TOP`/`FRONT`/...).

use super::view_curves_helpers::*;
use super::*;
include!("drawview_top.rs");
include!("drawview_projects_partial.rs");
