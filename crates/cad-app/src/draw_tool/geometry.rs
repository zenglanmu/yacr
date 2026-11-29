//! Pure geometry helpers for the drawing tools.
//!
//! Split out of [`super`] to keep the state-machine module inside the code-size
//! limit. Every item here is a pure function or value type over `Point3` /
//! `Transform3`: no capture state, no database handle, no UI type. The re-exports
//! in [`super`] keep the historical `crate::draw_tool::<name>` paths (and the
//! public `cad_app::circle_radius`, re-exported by `lib.rs`) valid.

#![allow(unused_imports, unused_macros)]
use cad_domain::{CadError, CadResult, Point3, Transform3};

mod circumscribed_polygon_vertices;
mod rotation_transform;
pub use circumscribed_polygon_vertices::{circumscribed_polygon_vertices, spline_control_points};
pub use rotation_transform::{
    arc_parameters, circle_radius, ellipse_parameters, polygon_vertices, ArcParameters,
    EllipseParameters, DEFAULT_POLYGON_SIDES, MAX_POLYGON_SIDES, MIN_POLYGON_SIDES,
};
pub(crate) use rotation_transform::{
    finite, mirror_transform, polygon_radius_floor, rotation_transform, scale_transform,
    MIN_ELLIPSE_AXIS_EXTENT, MIN_POLYGON_RADIUS,
};
