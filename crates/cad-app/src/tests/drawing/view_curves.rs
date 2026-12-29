//! `DRAWVIEW` exact orthographic projection of model CIRCLE/ARC geometry:
//! edge-on planes project to LINE segments (a circle's diameter, an arc's
//! parameter-range span), paper-parallel planes project to CIRCLE/ARC (with
//! the parameter mirrored under a reflection), tilted planes project to exact
//! ELLIPSE / elliptical arcs.

use super::view_curves_helpers::*;
use super::*;
include!("drawview_projects.rs");
include!("drawview_standard.rs");
