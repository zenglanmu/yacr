//! The `cad:Hatch` payload (ADR-0037 D8).
//!
//! A hatch stores its boundary loops (hatch-plane 2D points, bulges, raw flag
//! word and the optional analytic source edges), the plane, the style/fill
//! definition, seeds, pixel size, pattern type and phase displacement **and the
//! derived display geometry**.
//!
//! Phase 1 persists `display` verbatim: [`HatchGeometry::new`] validates a
//! boundary this build can represent today and rebuilds the display, and
//! `from_import` rebuilds it too. Restoring through either would replace stored
//! display data on the first save (ADR-0037 D8) and could reject a legacy row,
//! so the reader calls `HatchGeometry::from_persisted`, which takes every field
//! as stored.
//!
//! [`HatchGeometry::new`]: crate::HatchGeometry::new

#![allow(unused_imports, unused_macros)]
use serde_json::Value;

use super::{fields, object, PayloadError};
use crate::hatch::GradientStop;
use crate::ymodel::json::{self, ObjectReader};
use crate::{
    BoundaryEdge, HatchFill, HatchGeometry, HatchGradient, HatchLoop, HatchLoopFlags, HatchPattern,
    HatchPatternLine, HatchPatternType, HatchPlane, HatchStyle, Point3, SemanticGeometry,
};

// ---------------------------------------------------------------------------
// The entity.
// ---------------------------------------------------------------------------

mod encode_gradient;
mod encode_hatch;
pub(crate) use encode_gradient::{decode_stops, encode_gradient, encode_stops};
pub(crate) use encode_hatch::{
    decode_edge, decode_fill, decode_hatch, decode_loop, decode_pattern_line, decode_pattern_type,
    decode_plane, decode_style, encode_edge, encode_fill, encode_hatch, encode_loop,
    encode_pattern_line, encode_pattern_type, encode_plane, encode_style,
};
