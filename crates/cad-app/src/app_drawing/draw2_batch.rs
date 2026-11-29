//! The 2026-11-07 draw batch: `DONUT`, `SOLID`, `HELIX`, `MLINE` and
//! `MLSTYLE`.
//!
//! Every creating command validates its input **before** touching the drawing
//! and then goes through the shared create funnel
//! ([`Application::commit_new_entities`]): one transaction, one undo step on the
//! session's active layer. `MLSTYLE` writes no drawing data at all — it only
//! maintains the session-only bounded style store that `MLINE` reads.
//!
//! Full contracts: [`crate::command_id::draw2`].

#![allow(unused_imports, unused_macros)]
use super::*;

mod donut_mesh;
mod helix_segments_per_turn;
pub(crate) use donut_mesh::{
    donut_mesh, helix_points, mline_geometries, quad_crosses, segments_cross,
};
pub(crate) use helix_segments_per_turn::{
    refusal, solid_mesh, DONUT_SEGMENTS, HELIX_SEGMENTS_PER_TURN, MAX_HELIX_VERTICES,
    MAX_MLINE_VERTICES, MIN_BATCH_SEPARATION, MIN_SOLID_AREA, MLINE_JOIN_EPS,
};
