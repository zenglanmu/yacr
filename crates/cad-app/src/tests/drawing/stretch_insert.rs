//! STRETCH contract tests for `INSERT` (block reference) partial enclosures.
//!
//! Pins the declared rule documented in `crate::app_drawing::stretch` and
//! `docs/compatibility.md`:
//!
//! * a **partially** enclosed block reference is translated **rigidly** by the
//!   drag delta **iff** its insertion point (the transformed block-space origin)
//!   lies inside the crossing window — the linear part of the placement
//!   (rotation / scale / mirror columns) and the block id stay **bit-identical**,
//!   so the reference is never re-fitted;
//! * otherwise the reference is left **bit-identically** unchanged and the reason
//!   is named (`drawing.stretch.insert_outside`), with nothing staged;
//! * a **fully** enclosed reference keeps the ordinary whole-move path, and a
//!   reference outside the window is not touched at all.
//!
//! Every moving case asserts the transaction/undo shape (one transaction for the
//! whole window, one `update_entity` per changed entity, one undo entry, undo
//! restoring the stored placement bit-exactly); every non-moving case asserts
//! that **nothing** was written (revision unchanged, undo depth 0, geometry
//! bit-identical).

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_db::BlockDefinition;

mod build;
mod stretch_rotated_scaled_insert_moves_rigidly_and;
pub(crate) use build::{
    build, diagnostic_message, ent_in, geometry_of, has_code, insert_app, insert_of, linear_part,
    plain_insert_app, rotated_scaled_placement, stretch,
    stretch_fully_enclosed_insert_still_moves_whole,
    stretch_insert_moves_rigidly_when_the_insertion_point_is_inside_the_window,
    stretch_insert_with_the_insertion_point_outside_the_window_is_unchanged_and_named,
    translation_column, undo_depth, window,
};
pub(crate) use stretch_rotated_scaled_insert_moves_rigidly_and::{
    stretch_command_moves_a_partially_enclosed_insert,
    stretch_insert_and_line_in_one_window_share_one_transaction_and_one_undo,
    stretch_rotated_scaled_insert_moves_rigidly_and_is_not_refitted,
};
