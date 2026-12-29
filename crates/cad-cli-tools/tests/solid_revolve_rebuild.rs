//! `REVOLVE` base feature-history rebuild through the **real** `solidcore`
//! modeler.
//!
//! Fixtures (the kernel is real; no GPU, window or carrier):
//! - base: `REVOLVE` of a rectangle x ∈ [0, 10], y ∈ [1, 4] in z = 0 about the
//!   world X axis (the command default axis code 0) by 360° → an annular tube
//!   of radii 1..4 and length 10: volume π(16 − 1)·10 = **150π**; 180° → 75π;
//!   90° → 37.5π;
//! - downstream cut 1: bare `EXTRUDECUT` (through-all) of the rectangle
//!   x ∈ [9, 11], y ∈ [−5, 5] in the plane z = −5. The cutter spans the whole
//!   tube height and removes the x ∈ [9, 10] ring slice (area 15π) → **135π**;
//! - downstream cut 2: the same through-all form at x ∈ [−1, 1] in z = −5
//!   removes the x ∈ [0, 1] slice → **120π**;
//! - the construction-axis fixture: a rectangle x ∈ [2, 4], y ∈ [0, 6] in
//!   z = 0 plus a construction LINE (0, 0, 0)–(0, 6, 0) as the axis → a tube
//!   of radii 2..4 and length 6: volume π(16 − 4)·6 = **72π**; 180° → 36π.
//!
//! Pinned semantics:
//! - the `REVOLVE` row records operation `revolve`, the profile inputs (plus
//!   the construction axis when one is selected), the angle as `value`, and is
//!   not symmetric;
//! - `FEATUREEDIT <base> <angle>` replays the recorded inputs/axis at the new
//!   angle (the real volume changes 150π → 75π → 37.5π) and updates the row;
//!   invalid angles (0, −1, 360.1, NaN, +∞) are refused by `revolve.angle_invalid`
//!   before any write; undo restores the previous B-rep while the revolve row
//!   keeps its session-side angle until the next rebuild;
//! - `FEATURESUPPRESS`/`FEATUREUNSUPPRESS` on a downstream cut replays the
//!   revolve base and the cut, with the target hidden while any row is
//!   suppressed; suppressing the base row stays display-only;
//! - `ROLLBACK 0`/`ROLLFORWARD` rebuild the revolve base alone and the full
//!   chain; `FEATUREEDIT`/`FEATUREREORDER`/`FEATUREDELETE` on downstream cuts
//!   replay through the revolve base; `FEATUREDELETE` on the base drops the
//!   body and every row, and undo restores only the body;
//! - a snapshot reopen restores the revolve row (operation, inputs, angle) and
//!   a further real-kernel `FEATUREEDIT` rebuilds from it.
//!
//! **Evidence boundary**: Linux x86-64 contract only (real `solidcore`, no GPU,
//! no window, no carrier). Not visual/pixel/performance evidence and says
//! nothing about non-Linux modeler wiring.

mod common;

use std::f64::consts::PI;
use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{CommandId, CommandPayload, ExtendedCommandId, FeatureEditInput, SelectionSet};
use cad_db::{
    DbEntity, DbObject, DrawingDatabaseBuilder, EntityRenderAttributes, FeatureOperation, Layer,
};
use cad_domain::{
    DatabaseId, EntityId, InstancePath, LayerId, ObjectId, Point3, Revision, SelectionRef,
    SemanticGeometry, SpaceId,
};
use cad_kernel_adapter::SolidModeler;
use cad_kernel_solidcore::{SolidCoreModeler, SolidCoreTessellator};

use common::solid_feature_ops_helpers as helper;
include!("solid_revolve_rebuild_chunks/revolve_base.rs");
include!("solid_revolve_rebuild_chunks/editing_reordering.rs");
