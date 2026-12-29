//! `SECTIONPROPS`: read-only section properties of closed planar profiles.
//!
//! The HATCH- and spline-bounded cases live in `section_props_hatch_spline`;
//! they import the fixture helpers marked `pub(super)` here.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_domain::{
    HatchFill, HatchGeometry, HatchLoop, HatchLoopFlags, HatchPatternType, HatchPlane, HatchStyle,
};
use cad_geometry::clamped_uniform_knots;
include!("section_props_reports.rs");
include!("section_props_unifies.rs");
