//! The `GRIPSTRETCH` fixture and the shared assertions of `tests::drawing::grip`.
//!
//! Split out of `grip.rs` so that file stays well under the 1000-line cap now that
//! every handle family (LINE, POINT, CIRCLE, ARC, ELLIPSE, POLYLINE, SPLINE) has
//! command-level tests. Everything here is fixture/plumbing only — no test lives in
//! this module, and every item is `pub(super)` so the sibling `grip` module sees
//! exactly the same surface it used to define itself.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::grips::{GripId, GripKind};
use crate::GripStretchCommand;
use cad_domain::{
    DimensionDefinition, DimensionGeometry, DimensionKind, DimensionPoints, DimensionStyleValues,
};

mod line;
mod midpoint_of;
pub(crate) use line::{
    dimension_definition, dimension_geometry, dimension_style, drag, endpoints_of, geometry_of,
    grip_app, grip_id, insert_transform, undo_depth, ARC, ARC_RADIUS, ARC_START_ANGLE, ARC_SWEEP,
    CIRCLE, DIMENSION, DIMENSION_ROTATION, DIMENSION_STYLE_NAME, DIMENSION_TEXT_ROTATION, ELLIPSE,
    ELLIPSE_CENTER, ELLIPSE_MAJOR, ELLIPSE_RATIO, INSERT, INSERT_AT, INSERT_ROTATION, INSERT_SCALE,
    LINE, LINE_END, LINE_START, MULTILEADER, PAPER_LINE, POINT, POINT_AT, POLYLINE,
    POLYLINE_BULGES, SPLINE, TEXT, TEXT_AT, TEXT_CONTENT, TEXT_HEIGHT, TEXT_ROTATION, TEXT_WRAP,
};
pub(crate) use midpoint_of::{
    arc_parts, assert_untouched, dimension_definition_of, dimension_display_of,
    dimension_geometry_of, dimension_measurement_of, ellipse_parts, insert_parts, length_of,
    linear_bits, midpoint_of, polyline_parts, position_of, refused, revision_of, text_parts,
};
