//! Undo/redo over the drawing database (spec v2.0 §4.7, §16.3).
//!
//! Undo stores explicit before/after patches; it never re-executes a command,
//! so a non-deterministic recomputation can never produce a different result.
//! Undo and redo publish a [`ChangeSet`] like any other commit.

#![allow(unused_imports, unused_macros)]
use cad_db::{DbEntity, EntityDisplayState};
use cad_domain::*;
use std::collections::{HashSet, VecDeque};

mod bytes;
mod group_patch_bytes;
mod param_bytes;
mod record;
mod record_bytes;

#[cfg(test)]
mod param_tests;

#[path = "lib/lib_drawing_patch.rs"]
mod lib_drawing_patch;
#[path = "lib/lib_new.rs"]
mod lib_new;
#[path = "lib/lib_validate.rs"]
mod lib_validate;
#[cfg(test)]
mod tests;
pub use lib_drawing_patch::{
    dim_style_patch, drawing_patch, drawing_patch_deleted, layer_patch, layout_patch,
    linetype_patch, mleader_style_patch, style_patch, style_patch_with_attributes,
    DrawingHistoryStep, DrawingPatch, DrawingUndoRecord,
};
pub(crate) use lib_new::{PendingDrawing, UndoDirection};
pub use lib_validate::History;
