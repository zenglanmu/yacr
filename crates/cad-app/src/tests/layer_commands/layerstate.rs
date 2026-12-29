//! `LAYERSTATE` (AutoCAD 2026): bounded named layer states.
//!
//! A snapshot records per-layer attributes, the active layer id and the session
//! visibility overrides. `SAVE`/`LIST`/`DELETE` change only the named-state
//! store (which the `.ymodel` header persists, so they dirty the document
//! header-only without writing a drawing row); `RESTORE` writes
//! the layer table and records **one** undo step with every changed row (undo
//! restores the attributes; the restored active layer/overrides are session state
//! and are not undone). Refusals: an unknown name and a bare selector. A saved
//! row whose layer no longer exists is skipped and reported; a missing saved
//! active layer leaves the current layer unchanged.

use super::*;
use cad_db::DrawingDatabaseBuilder;
include!("layerstate_save.rs");
include!("layerstate_rename.rs");
