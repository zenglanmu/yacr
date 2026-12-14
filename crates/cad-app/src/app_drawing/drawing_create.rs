#![allow(unused_imports, unused_macros)]
use super::text_policy::{has_line_break, single_line_newline_error};
// The authored-geometry validators of PLINE live next to the draw variants so
// `drawing_create` stays inside the file-size limit; they are the single validation
// point of the programmatic `Geometry` payload arm. ELLIPSE/SPLINE live there too
// (`create_ellipse` / `create_spline`).
use super::draw_variants::authored_polyline_geometry;
use super::*;

mod create_arc;
mod create_slot;
mod create_text;
mod drawing_command;
pub(crate) use create_text::{
    polyline_geometry, polyline_width_from_session, rectangle_geometry,
    MIN_POLYLINE_VERTEX_SEPARATION, MIN_RECTANGLE_EXTENT,
};
