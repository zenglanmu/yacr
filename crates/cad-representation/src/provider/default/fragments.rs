//! The chord/tessellation half of the default provider.
//!
//! Split out of `default.rs` for the file-size ceiling (`check-file-size.py`).
//! Everything here is the *derived display* of one entity's geometry: the chord
//! budget ([`chord_tessellation_params`]), the analytic conic a curve maps to
//! ([`conic_from_geometry`]) and the two fragment builders every fallback path
//! ends in. `DefaultRepresentationProvider` stays the only place that decides
//! *which* path an entity takes.

#![allow(unused_imports, unused_macros)]
use crate::*;

mod chord_tessellation_params;
mod triangle_edge_segments;
pub(crate) use chord_tessellation_params::{
    body_edge_segments, body_fragment, chord_tessellation_params, conic_from_geometry,
    push_mesh_fragment,
};
pub(crate) use triangle_edge_segments::{
    push_chord_fragment, soften_edge_segments, triangle_edge_segments,
};
