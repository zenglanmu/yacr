//! `BOMSET` / `BOMDELETE` / `BOMCLEAR` / `BOMRENUMBER` / `BOMINSERT` /
//! `BOMCOPY` / `BOMMOVEUP` / `BOMMOVEDOWN` / `BOMSORT`: edit the inserted
//! drawing BOM rows.
//!
//! The row set is session metadata (`SessionState.drawing_bom`, persisted as
//! `tables/drawing-bom.json`); the paper table is rebuilt from it in one
//! transaction. The row edit itself is not an undo patch (documented): an undo
//! restores the previous paper geometry, while the table remains the last edit.
//! Every row-editing command follows that same rule: undo restores the paper
//! rows, but the session row is left at the last edit rather than being reverted
//! with the geometry.
//!
//! `BOMINSERT` appends a new `max + 1` row, `BOMCOPY` duplicates one, the move
//! pair swaps a row with its neighbour and `BOMSORT` orders the rows by part name
//! (case-insensitive ascending) or quantity (descending). The move and sort
//! commands renumber afterwards, and an already-ordered table is a named
//! `unchanged` no-op with no revision bump and no undo entry.

use crate::app_drawing::next_transaction_id;
use crate::app_layout::paper_writes::unchanged_outcome;
use crate::*;

use cad_db::DbEntity;
use cad_history::{drawing_patch, DrawingPatch, DrawingUndoRecord};
include!("bom_order.rs");
include!("bom_insert.rs");
