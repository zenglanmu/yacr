//! `SHELLBOX` and `FEATUREEDIT` on an applied `Shell` row through the **real**
//! `solidcore` modeler.
//!
//! `solid_shell.rs` proves `SHELLBOX` on a kernel box primitive;
//! `solid_feature_edit_cut.rs` proves `FEATUREEDIT` on a `BooleanSubtract` row.
//! This file closes the complementary gap: a real `EXTRUDE` base box, the
//! `SHELLBOX` command recording a `Shell` row with the computed wall, and
//! `FEATUREEDIT` changing that wall through the rebuild chain.
//!
//! Fixture geometry and the derived volumes:
//!
//! - base: real `EXTRUDE` of a 40 × 30 rectangle 20 thick → volume 24000;
//! - `SHELLBOX` with a whole-body selection uses `DEFAULT_OPENING = +Z` and a
//!   wall of 10 % of the smallest extent (0.1 × 20 = 2). The cavity box spans
//!   x ∈ [2, 38], y ∈ [2, 28], z ∈ [2, 22] (it extends one wall past the top so
//!   the top face is the opening). Subtracted from the base body the removed
//!   region is 36 × 26 × 18 = 16848 → volume **7152** (a closed cavity of
//!   36 × 26 × 16 would be 9024; the top opening is pinned by 7152);
//! - `FEATUREEDIT` order 1 wall 2 → 3: cavity region 34 × 24 × 17 = 13872 →
//!   volume **10128** (a fully closed cavity would be 12576);
//! - snapshot reopen keeps wall 3 and a further real-kernel `FEATUREEDIT`
//!   wall 3 → 4 gives 32 × 22 × 16 = 11264 → volume **12736**;
//! - downstream cut: r = 5 circle at (20, 15, 0) cut blind `EXTRUDECUT 8` into
//!   the shelled body. The circle lies entirely inside the cavity footprint, so
//!   the cutter removes only the bottom slab of height `wall` (wall < 8):
//!   wall 2 → 7152 − 50π; after the shell edit wall 3 → 10128 − 75π;
//! - two targets: a second real `EXTRUDE` (20 × 10 rectangle at x ∈ [100, 120]
//!   extruded 5 → volume 1000) keeps its exact B-rep when the first target's
//!   shell row is edited.
//!
//! `FEATUREEDIT` on a `Shell` row validates the wall before the kernel:
//! 0, −1, NaN, +∞ and 1_000_000.1 are refused with `feature.edit_value`; the
//! accepted value 1000 exceeds half the base extent and is refused by the
//! shell rebuild with `shell.wall_too_large` (before the cavity kernel call),
//! leaving the body, history, revision and undo untouched. The 1_000_000
//! inclusive upper bound is pinned at the fake modeler layer in
//! `crates/cad-app/tests/extrude_cut_rebuild.rs`
//! (`editing_a_shell_row_validates_the_wall_before_the_kernel`); a 1e6 wall is
//! deliberately not run through the real kernel here.
//!
//! Undo semantics follow the cut-row precedent: undo restores the pre-edit
//! B-rep exactly and re-derives only the `Extrude` row value; the non-extrude
//! `Shell` row keeps its session-side requested wall (3) until the next
//! rebuild. Redo restores the edited B-rep exactly.
//!
//! **Evidence boundary**: Linux x86-64 contract only (real `solidcore`, no GPU,
//! no window, no carrier). It is not visual/pixel/performance evidence and says
//! nothing about non-Linux modeler wiring.

#![allow(unused_imports, unused_macros)]

mod common;

use std::f64::consts::PI;
use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    CommandId, CommandOutcome, CommandPayload, ExtendedCommandId, FeatureEditInput, SelectionSet,
    ToolParameter, ToolValue,
};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, FeatureOperation, Layer};
use cad_domain::{
    BrepData, DatabaseId, EntityId, InstancePath, LayerId, ObjectId, Point3, Revision,
    SelectionRef, SemanticGeometry, SpaceId,
};
use cad_kernel_adapter::SolidModeler;
use cad_kernel_solidcore::{SolidCoreModeler, SolidCoreTessellator};

use common::solid_feature_ops_helpers as helper;
include!("solid_feature_edit_shell_chunks/shellbox_extruded.rs");
include!("solid_feature_edit_shell_chunks/undo_after.rs");
