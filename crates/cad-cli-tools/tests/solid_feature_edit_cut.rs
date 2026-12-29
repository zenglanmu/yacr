//! `FEATUREEDIT` on an applied blind-cut row through the **real** `solidcore`
//! modeler: edit the cut depth itself (8 → 12), refuse invalid cut values, undo,
//! snapshot reopen, and edit a symmetric (mid-plane) cut row.
//!
//! `crates/cad-cli-tools/tests/solid_blind_cut_rebuild.rs` edits the base
//! extrusion and checks the downstream cut keeps its recorded depth. This file
//! closes the complementary gap: editing the `BooleanSubtract` row changes the
//! real cut geometry, the closed-form volume and the history value.
//!
//! - base: real `EXTRUDE` of a 40 × 30 rectangle 20 thick (volume 24000);
//! - cut: real `EXTRUDECUT 8` of a r = 5 circle at (20, 15, 0);
//! - `FEATUREEDIT` row 1 to 12 → volume `24000 − π·5²·12 = 24000 − 300π`;
//! - invalid edited cut values (0, -1, NaN, +∞, 1_000_000.1) are refused by
//!   `FEATUREEDIT` itself (`feature.edit_value`) before any write;
//! - one undo restores the pre-edit B-rep exactly and the edited cut row keeps
//!   its session-side requested value (undo does not roll back non-extrude
//!   history rows; only the base row is re-derived from the restored body);
//! - a snapshot reopen restores both rows and a further real-kernel edit;
//! - a symmetric through-all cut row (mid-plane, `symmetric = true`) edited to
//!   total width 10 is centered about the profile plane: the cutter spans
//!   z ∈ [-5, +5] against the box z ∈ [0, 20], removing π·5²·5 = 125π.
//!
//! The 1_000_000 upper-bound acceptance is pinned at the command layer with a
//! fake modeler in `crates/cad-app/tests/extrude_cut_rebuild.rs`; a real-kernel
//! 1e6-deep cutter is not exercised here (a 1e6 extrusion/boolean is far past
//! the fixture scale).
//!
//! **Evidence boundary**: Linux x86-64 contract only (real `solidcore`, no GPU,
//! no window, no carrier). It is not visual/pixel/performance evidence and says
//! nothing about non-Linux modeler wiring.

use std::f64::consts::PI;
use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    Command, CommandId, CommandPayload, ExtendedCommandId, FeatureEditInput, PersistenceState,
    SelectionSet, ToolParameter, ToolValue,
};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, FeatureOperation, Layer};
use cad_domain::{
    BrepData, DatabaseId, DocumentId, EntityId, InstancePath, LayerId, ObjectId, Point3, Revision,
    SelectionRef, SemanticGeometry, SpaceId,
};
use cad_kernel_adapter::SolidModeler;
use cad_kernel_solidcore::{SolidCoreModeler, SolidCoreTessellator};
include!("solid_feature_edit_cut_chunks/feature_edit.rs");
include!("solid_feature_edit_cut_chunks/editing_cut.rs");
