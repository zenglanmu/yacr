//! Persisted construction guides (`tables/guides.json`, `.ymodel` minor 26).
//!
//! A guide is a **non-entity** infinite construction line: it has no layer,
//! draw order or export representation, and it is not a pick target. The model
//! stores one point and a normalized direction; the renderer draws a bounded
//! segment derived from the drawing's own extents (this build has no infinite
//! line primitive in the render batch).
//!
//! Guides are shared by Tape Measure (`DIST GUIDE`) and the Protractor
//! (`PROTRACTOR GUIDE`). The table is capped at [`GUIDE_CAP`] rows; a new row at
//! the cap is refused by name instead of evicting one.

#![allow(unused_imports, unused_macros)]
use std::fmt;

use serde_json::{Map, Value};

use crate::Point3;

/// Stable refusal markers.
pub mod markers {
    /// The guide table holds more rows than [`super::GUIDE_CAP`].
    pub const GUIDE_TABLE_TOO_LARGE: &str = "guide.table_too_large";
    /// A new guide would exceed [`super::GUIDE_CAP`].
    pub const GUIDE_CAP_EXCEEDED: &str = "guide.cap_exceeded";
    /// A point/direction is not finite or the direction is zero.
    pub const GUIDE_INVALID: &str = "guide.invalid";
    /// The optional style row/colour is malformed.
    pub const GUIDE_STYLE_INVALID: &str = "guide.style_invalid";
}

mod decode_style;
mod guide_cap;
pub(crate) use decode_style::{decode_point, decode_style, encode_point, finite, length};
pub use guide_cap::{Guide, GuideError, GuideLine, GuidePoint, GuideStyle, GuideTable, GUIDE_CAP};
