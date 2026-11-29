//! intersect module.

#![allow(unused_imports, unused_macros)]
use super::*;

mod analytic_intersections;
mod segment_segment_intersection_3d;
pub(crate) use analytic_intersections::analytic_intersections;
pub(crate) use segment_segment_intersection_3d::{
    angle_on_arc, circle_circle_points, conic_of, push_unique, segment_circle_points,
    segment_ellipse_points, segment_segment_intersection_3d, Conic,
};
pub use segment_segment_intersection_3d::{infinite_line_intersection, LineIntersection};
