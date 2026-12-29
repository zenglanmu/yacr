//! `DETAILVIEW ELLIPSE cx cy rx ry`: an axis-aligned elliptical detail boundary
//! (angle omitted / 0; the rotated form is covered in
//! `detail_ellipse_rotated`) clips the top model geometry, writes one exact
//! ELLIPSE border (and one on the parent marker layer), and adds the same
//! paper viewport / `DETAIL A` label as the circle, rectangle and polygon
//! forms.
//!
//! The fixture ellipse is centered at `(50, 30)` with `rx = 30`, `ry = 20` on a
//! 100x60 model: a horizontal crossing line, a vertical crossing line, a fully
//! inside segment, a fully outside segment, a diagonal crossing the center, a
//! polyline (two inside segments and one clipped segment), a point inside the
//! ellipse and a circle fully inside it: the point is copied as a POINT and the
//! circle wholly inside the ellipse is copied as an exact CIRCLE entity, so no
//! `drawing.detail_approx` diagnostic is emitted.

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("ellipse_detail.rs");
include!("ellipse_detail_marks.rs");
