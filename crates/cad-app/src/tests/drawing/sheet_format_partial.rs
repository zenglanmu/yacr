//! `current_sheet_format` / `SHEETFORMAT` on a sheet with an incomplete border.
//!
//! A complete four-line border still wins first in `SheetFormat::ALL` order.
//! Without one, the format is recognised from whichever standard border edges
//! remain (a single edge is already unique among the twenty template border
//! segments); a tie between formats or no border line at all stays unrecognised
//! (`drawing.sheet_frame_missing`). `SHEETFORMAT` then replaces every remaining
//! old template line with the target's fourteen lines, keeps every non-template
//! row, and moves only the title texts still at their old anchors.

use super::*;
use crate::app_drawing_sheet::sheet_size;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Layout};
include!("complete_frames.rs");
include!("partial_border.rs");
