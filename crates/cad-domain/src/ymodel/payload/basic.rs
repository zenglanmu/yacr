//! The analytic / textual / image payload classes (ADR-0037 D4).
//!
//! Covers `cad:Line`, `cad:Polyline`, `cad:Circle`, `cad:Arc`, `cad:Ellipse`,
//! `cad:Spline`, `cad:Point`, `cad:Insert`, `cad:Text`, `cad:Shape`,
//! `cad:Opaque`, `cad:Compound`, `cad:Image`, `cad:Mask` and `cad:PointCloud`.
//!
//! These are the classes whose Rust payload is plain data with public fields, so
//! the codec needs no restore constructor: it builds the variant directly. The
//! four families with derived display caches live in their own modules.
//!
//! Enum-valued fields are written as canonical lowercase tokens
//! (`"left"`, `"at_least"`, …); reading an unknown token is an error, never a
//! default.

#![allow(unused_imports, unused_macros)]
use serde_json::Value;

use super::{fields, id_ref_value, object, PayloadError};
use crate::ymodel::id::IdKind;
use crate::ymodel::json::{self, ObjectReader};
use crate::{
    BlockId, ImageAdjust, ImageClip, Point3, SemanticGeometry, StyleId, TextAlignH, TextAlignV,
    TextLineSpacing, TextLineSpacingStyle, Transform3,
};

// ---------------------------------------------------------------------------
// Line / Polyline / conics / spline / point.
// ---------------------------------------------------------------------------

mod decode_opaque;
mod encode_line;
mod pointcloud;
pub(crate) use decode_opaque::{
    align_v_token, decode_align_h, decode_align_v, decode_compound, decode_image,
    decode_image_adjust, decode_image_clip, decode_line_spacing, decode_mask, decode_opaque,
    encode_align_h, encode_compound, encode_image, encode_image_adjust, encode_image_clip,
    encode_line_spacing, encode_mask, encode_vec_f64, encode_vec_point3,
};
pub(crate) use encode_line::{
    decode_arc, decode_circle, decode_ellipse, decode_insert, decode_line, decode_point,
    decode_polyline, decode_shape, decode_spline, decode_text, decode_transform3, encode_arc,
    encode_circle, encode_ellipse, encode_insert, encode_line, encode_opaque, encode_point,
    encode_polyline, encode_shape, encode_spline, encode_text, encode_transform3,
};
pub(crate) use pointcloud::{decode_pointcloud, encode_pointcloud};
