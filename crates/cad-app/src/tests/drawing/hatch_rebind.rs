//! HATCH boundary association S5 P0: automatic rebuild / degradation on
//! boundary edits through the shared transaction write path.
//!
//! Topology rules pinned here:
//!
//! * editing a boundary that still closes the loop (MOVE) rebuilds the stored
//!   loops, keeps the association and lands in the command's one transaction
//!   and one undo step (undo restores boundary and hatch together);
//! * a boundary that stops closing the loop, is deleted or is exploded clears
//!   only the association record, keeps the previously stored hatch geometry
//!   verbatim (no partial loop write) and reports `hatch.association_lost`;
//! * a hatch on a locked/frozen layer skips the update and keeps its
//!   association; a boundary on an off/frozen layer still rebuilds and keeps
//!   the association;
//! * shared boundaries update every associated hatch, a multi-loop hatch
//!   rebuilds only the changed loop, and a non-associative hatch is never
//!   touched.

#![allow(unused_imports, unused_macros)]
use super::hatch::{circle, entity_count, hatch_app, run, square, the_hatch, undo_depth};
use super::*;

use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, LayerAttributes};
include!("move_closed.rs");
include!("hatch_locked.rs");
