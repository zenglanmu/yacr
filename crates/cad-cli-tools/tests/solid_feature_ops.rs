//! Feature-history operations on a real `solidcore` feature chain:
//! `FEATURESUPPRESS`/`FEATUREUNSUPPRESS`, `ROLLBACK`/`ROLLFORWARD`,
//! `FEATUREDELETE` and `FEATUREREORDER`, with exact volumes from `MASSPROP`,
//! history rows, revision/undo bookkeeping and snapshot reopen.
//!
//! Fixture (copied from `solid_feature_edit_cut.rs`, r177):
//! - base: real `EXTRUDE` of a 40 × 30 rectangle 20 thick (volume 24000);
//! - blind cut: real `EXTRUDECUT 8` of a r = 5 circle at (20, 15, 0)
//!   (volume 24000 − 200π ≈ 23371.681);
//! - second blind cut: real `EXTRUDECUT 5` of a r = 4 circle at (10, 10, 0);
//!   the two circles are disjoint (centre distance √125 ≈ 11.18 > 5 + 4), so
//!   the pair removes 280π (volume 24000 − 280π ≈ 23120.354).
//!
//! Semantics pinned against the module docs and the fake-modeler tests in
//! `crates/cad-app/src/tests/drawing/extrude_profile/`:
//! - `FEATURESUPPRESS`/`FEATUREUNSUPPRESS` hide the target body (explicit 0.0
//!   transparency) until no suppressed row remains (`ByLayer`), and suppress
//!   is a real chain edit: the target body is rebuilt from its base `EXTRUDE`
//!   through the rows strictly before the first suppressed row. Suppressing the
//!   cut row therefore rebuilds the base extrusion only, so its `MASSPROP`
//!   volume becomes 24000 instead of 24000 − 200π; `live_feature_history` keeps
//!   the row marked `suppressed` and filters later rows on the same target.
//!   Undo restores the pre-suppression B-rep and display state in one step (and
//!   `reconcile_suppression` clears the flag), so the blind-cut volume returns.
//! - `ROLLBACK <order>` must name an applied row strictly before the last row
//!   (`ROLLBACK 1` on a base+cut chain is refused `feature.rollback_tail`);
//!   `ROLLBACK 0` rebuilds the base only (volume 24000), keeps both history
//!   rows, and stores the per-target marker; `ROLLFORWARD` clears the marker
//!   and rebuilds the full chain (volume 24000 − 200π).
//! - `FEATUREDELETE 1` removes the cut row and rebuilds the base (volume 24000);
//!   undo restores the pre-delete B-rep (volume 24000 − 200π) but the removed
//!   row stays removed (history is session metadata).
//! - `FEATUREREORDER 2 1` swaps the two cut rows and replays the chain; because
//!   the two cuts are disjoint the volume is unchanged, the rows' orders and
//!   inputs swap, undo restores the pre-swap B-rep while the swap stays, and
//!   `FEATUREREORDER 1 2` swaps back.
//! - invalid orders refuse by name before any write; a self-reorder is the
//!   named `feature.reorder_unchanged` no-op.
//!
//! **Evidence boundary**: Linux x86-64 contract only (real `solidcore`, no GPU,
//! no window, no carrier). It is not visual/pixel/performance evidence and says
//! nothing about non-Linux modeler wiring.

mod common;

use cad_app::{
    live_feature_history, CommandId, CommandPayload, FeatureOrderInput, FeatureReorderInput,
    FeatureRollbackMark,
};
use cad_db::FeatureOperation;
use cad_domain::{ObjectId, Revision};
use common::solid_feature_ops_helpers::*;
include!("solid_feature_ops_chunks/suppressing_cut.rs");
include!("solid_feature_ops_chunks/invalid_feature.rs");
