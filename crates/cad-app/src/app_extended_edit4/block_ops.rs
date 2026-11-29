//! Block-member and flatten helpers for the Wave 4 extended edits.
//!
//! Split out of `app_extended_edit4.rs` to keep every file inside the 1000-line
//! code gate. The parent module routes NCOPY/FLATTEN/BTRIM/BEXTEND here; the
//! geometry math is still the shared `transform_geometry` surface and the
//! shared TRIM/EXTEND planner.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_history::DrawingUndoRecord;

mod insert_member_geometry;
mod ncopy;
pub(crate) use insert_member_geometry::{
    flatten_geometry, flatten_insert, flatten_normal, insert_member_geometry, insert_members_flat,
};
pub(crate) use ncopy::{
    best_effort_midpoint, extend_pick, hatch_pick, map_target_error, trim_pick,
};
