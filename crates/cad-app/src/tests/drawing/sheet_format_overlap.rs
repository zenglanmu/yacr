//! `SHEETFORMAT` clears every standard sheet-format template and stale
//! standard-anchor title text, not only the current format's.
//!
//! A sheet can carry more than one complete or residual standard frame (copied,
//! hand-drawn or left behind by earlier behaviour). The migration deletes every
//! layer-0 paper LINE matching any of the five standard templates (70 segments),
//! writes the target's 14 lines once, moves each field's first TEXT from the old
//! format's anchor to the target anchor, and deletes every other TEXT at a
//! standard format anchor for that field. A field without text at its old
//! anchor keeps the first TEXT already at the target anchor, else moves the
//! first TEXT at any other standard anchor to the target anchor; a field with
//! no standard-anchor text is left untouched. Non-template paper lines, other
//! layers, model-space rows, viewports and off-anchor text keep their
//! coordinates.

use super::*;
use crate::app_drawing_sheet::sheet_size;
use crate::drawing_title::{paper_text, DrawingTitleField};
use crate::tests::inquiry::app_from_builder;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Layout};
include!("single_frame.rs");
include!("overlapping_complete.rs");
