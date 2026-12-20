//! The 2026-11-07 layer batch: `LAYMCH`, `LAYMRG`, `LAYDEL`, `LAYERSTATE`,
//! `LAYERPMODE`, `LTSCALE` and `LAYWALK`.
//!
//! Split out of `layer_commands` / `application` so every file stays inside the
//! 1000-line code gate; the command semantics are documented per method.
//!
//! Submodules (same split, second round — `LAYMCH`/`LAYMRG`/`LAYDEL`/`LAYWALK`
//! and the two helpers stay here):
//!
//! * `state` — `LAYERSTATE`, `LAYERPMODE` and `LTSCALE`.
//!
//! ## Writes and undo
//!
//! * `LAYMCH`, `LAYMRG` and `LAYDEL` stage their entity rows through the
//!   established `begin_drawing_transaction` → `update_entity` /
//!   `delete_entity` → `commit` → `publish_candidate` pattern: **one transaction
//!   and one undo step** for the entity rows.
//! * Layer-**table** writes (`delete_layer`, `set_layer_attributes`) raise the
//!   revision once per changed row, and the command records the matching
//!   before/after [`cad_db::LayerPatch`] rows in the **same** `DrawingUndoRecord`
//!   as the entity patches. A merge/delete is therefore one atomic undo step:
//!   undo restores the deleted layer rows before (and together with) the entity
//!   rows, and redo re-applies both. The published `ChangeSet` still spans the
//!   entity commit plus the layer-table bumps. `LAYMRG`/`LAYDEL` prune the
//!   per-viewport overrides naming the removed layers as [`cad_db::LayoutPatch`]
//!   rows of that same record; `LAYDEL` also deletes entities in **every** space
//!   (model, paper, block member — one `entities` table).
//! * `LAYERSTATE RESTORE` applies only the stored attributes checked by the
//!   state's restore mask with `set_layer_attributes` (one revision bump per
//!   changed layer) and records all changed rows as one layer-patch undo step;
//!   the same rows are pushed as one `LAYERP` step before the session overrides
//!   are replaced. Missing saved rows are skipped and reported; the restored
//!   active layer, override set and written-back mask are session/store state
//!   and are not part of history.
//! * `LTSCALE` writes the drawing header (`$LTSCALE`): one revision bump, **no**
//!   undo entry (there is no header-variable patch kind).
//! * `LAYERPMODE` writes the document header (`document.json` →
//!   `variables.layer_pmode`; one revision, header-only `ChangeSet`, no undo —
//!   `cad-history` has no header patch kind), because AutoCAD saves the gate in
//!   the drawing. `LAYWALK` is session state only: no database write, no
//!   revision bump, no history. `LAYWALK` takes layer names or the same
//!   `*`/`?` name filters `-LAYER ?` uses.

#![allow(unused_imports, unused_macros)]
mod state;
mod state_import;

use std::collections::BTreeSet;

use cad_db::{ChangeScope, DbEntity, TableKind, DEFAULT_LAYER_NAME};
use cad_domain::SelectionRef;

use super::layer_commands::{
    ensure_drawing_space_addressable, ensure_no_payload, invalid, selected_distinct_layers,
    selection_snapshot,
};
use super::layer_edit::resolve_layer;
use super::layer_record::layer_row;
use super::layout_record::layout_row;
use super::*;

mod laydel;
mod layer_extended_command;
pub(crate) use laydel::{laydel_layer_of, prune_views};
