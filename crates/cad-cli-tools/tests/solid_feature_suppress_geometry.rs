//! Real-kernel (`solidcore`) `FEATURESUPPRESS`/`FEATUREUNSUPPRESS` geometry:
//! suppression rebuilds the target body from its base `EXTRUDE` through the
//! rows strictly before the first suppressed row, hides the target body, and
//! unsuppressing replays the remaining prefix or the full chain.
//!
//! Fixtures (all real `SolidCoreModeler`/`SolidCoreTessellator` through
//! `common::solid_feature_ops_helpers`):
//! - base + blind cut: `EXTRUDE 20` of a 40 × 30 rectangle (24000) + `EXTRUDECUT
//!   8` of a r = 5 circle at (20, 15, 0) → 24000 − 200π ≈ 23371.681;
//! - base + shell + cut: `SHELLBOX` default +Z opening, wall 2 → 7152; r = 5
//!   blind cut 8 inside the cavity footprint removes only the 2-thick bottom
//!   slab → 7152 − 50π ≈ 6994.920;
//! - base + two disjoint blind cuts: r = 5 depth 8 at (20, 15) and r = 4 depth 5
//!   at (10, 10) → 24000 − 280π ≈ 23120.354.
//!
//! Pinned semantics:
//! - suppressing a downstream row hides the target (`Explicit(0.0)` opacity)
//!   and rebuilds the prefix before the first suppressed row: suppressing the
//!   cut of base+cut leaves 24000; suppressing the cut of base+shell+cut leaves
//!   7152; suppressing the shell leaves the base 24000 (the downstream cut is
//!   skipped too);
//! - unsuppressing a non-base row rebuilds the remaining prefix (24000 − 200π
//!   while the second cut row is still suppressed) or the full chain once no
//!   suppressed row remains; the target opacity stays `Explicit(0.0)` while any
//!   suppressed row remains and returns to `ByLayer` when none does;
//! - suppressing the **base** row stays display-only (the stored B-rep is not
//!   rebuilt and its volume stays 24000 − 200π); releasing it leaves no
//!   suppressed row, and because the chain has a downstream row the full chain
//!   is replayed (only a base-only target restores the display alone);
//! - undo/redo restore the body entity and display state in one step;
//!   `reconcile_suppression` then syncs every row of the target to the target's
//!   opacity (so after a redo of a suppression both rows read suppressed);
//! - a suppressed chain roundtrips through a snapshot reopen; suppressing a
//!   non-base row without a modeler refuses with `solid-modeler` and writes
//!   nothing, while the base row keeps the display-only fallback.
//!
//! **Evidence boundary**: Linux x86-64 contract only (real `solidcore`, no GPU,
//! no window, no carrier). Not visual/pixel/performance evidence.

mod common;

use std::f64::consts::PI;

use cad_app::host::HostController;
use cad_app::{
    live_feature_history, CommandId, CommandPayload, ExtendedCommandId, SelectionSet,
    ToolParameter, ToolValue,
};
use cad_db::FeatureOperation;
use cad_domain::{EntityId, InstancePath, ObjectId, Point3, SelectionRef};
use common::solid_feature_ops_helpers as helper;
include!("solid_feature_suppress_geometry_chunks/suppressing_cut.rs");
include!("solid_feature_suppress_geometry_chunks/suppressing_cut_rows.rs");
