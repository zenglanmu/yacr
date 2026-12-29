//! `SECTIONPROPS`: HATCH- and spline-bounded closed planar profiles.
//!
//! Split out of `section_props.rs` for the code-size gate. Each test here pins
//! the exact path (arc-, ellipse- and spline-bounded boundary regions) of the
//! same read-only section-properties report. The shared fixture helpers stay in
//! `section_props.rs` and are imported below; only the helpers used by these
//! tests alone live in this file.

use super::section_props::{app_with, circle, run, select, summary};
use super::*;
use cad_domain::{
    BoundaryEdge, HatchFill, HatchGeometry, HatchLoop, HatchLoopFlags, HatchPatternType,
    HatchPlane, HatchStyle,
};
use cad_geometry::{clamped_uniform_knots, NurbsCurve};
include!("section_props_integrates.rs");
include!("section_props_integrates_mixed.rs");
