//! The LWPOLYLINE parameter model shared by BREAK, BREAKATPOINT, DIVIDE, LENGTHEN
//! and TRIM.
//!
//! Split out of `divide.rs` so every module stays inside the code-size limit.
//! The parameter is `u ∈ [0, segments]`, one unit per segment.

#![allow(unused_imports, unused_macros)]
use super::trim_curves::{cut_tolerance, norm_tau};
use super::*;
use cad_geometry::{arbitrary_axis, bulge_arc_geometry};

mod point_on_segment;
mod polyline_refusal;
pub(crate) use point_on_segment::{in_plane_direction, sub_bulge};
pub(crate) use polyline_refusal::{polyline_refusal, PolylineCurve};
