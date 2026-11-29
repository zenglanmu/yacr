//! LENGTHEN's open-polyline, elliptical-arc and open-spline length solvers.
//!
//! Split out of `lengthen.rs` so both files stay inside the code-size limit.
//! These are only reached through [`super::lengthen_geometry`]; the settings,
//! refusals and transaction shape stay in the parent module.

#![allow(unused_imports, unused_macros)]
use super::super::arc_length::ArcLengthTable;
use super::super::polyline_curve::PolylineCurve;
use super::super::trim_curves::cut_tolerance;
use super::super::trim_spline::SplineTarget;
use super::spline_extend::{extend_spline, outward_tangent};
use super::{error_detail, new_line_length, refusal, LengthenMode, LengthenSettings};
use cad_domain::{CadResult, Point3, SemanticGeometry};
use cad_geometry::distance;

mod lengthen_polyline;
mod lengthen_spline;
pub(crate) use lengthen_polyline::{
    ellipse_arc_length, ellipse_frame, ellipse_point, is_finite_point, lengthen_ellipse,
    lengthen_polyline, polyline_end_tangent, polyline_param_at_distance,
};
pub(crate) use lengthen_spline::{dynamic_spline, lengthen_spline, spline_length};
