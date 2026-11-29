//! ARRAYPATH (2D path array v1) contracts.
//!
//! The first selected entity is the path and the remaining entities are the
//! items; every item is copied to `count` equal arc-length positions along the
//! path. Split out of `drawing/array.rs` so both suites stay inside the
//! 1000-line code gate.

#![allow(unused_imports, unused_macros)]
use super::array::{all_lines, array_app, entity_count, one_line_app, undo_depth};
use super::*;

use cad_db::{BlockDefinition, DrawingDatabaseBuilder, Layout};
use cad_domain::{BlockId, InstancePath, LayoutId, SpaceId};

// ---------------------------------------------------------------------------
// ARRAYPATH (2D path array v1): the first payload ref is the path, the rest are
// items placed at equal arc-length positions. `count` is the number of copies.
// ---------------------------------------------------------------------------

mod arraypath_payload;
mod arraypath_refusals_write_nothing;
pub(crate) use arraypath_payload::{
    all_circles, all_inserts, arraypath_a_single_position_lands_at_the_path_start,
    arraypath_align_rotates_each_copy_by_the_local_tangent_delta, arraypath_payload,
    arraypath_straight_path_places_every_item_at_equal_arc_length_positions, finish_test_app,
    insert_item_app, near, z_axis,
};
pub(crate) use arraypath_refusals_write_nothing::arraypath_refusals_write_nothing;
