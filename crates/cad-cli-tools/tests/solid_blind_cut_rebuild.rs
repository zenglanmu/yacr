//! `EXTRUDE` + blind `EXTRUDECUT <depth>` + `FEATUREEDIT` replay through the
//! **real** `solidcore` modeler.
//!
//! `crates/cad-app/tests/extrude_cut_rebuild.rs` pins the command-layer rebuild
//! contract with a fake modeler: editing the base extrusion re-runs the
//! downstream cut at its recorded blind depth or recomputes a through-all
//! reach. This file closes the real-kernel gap:
//!
//! - the base is a real `EXTRUDE` body built from four LINE rows;
//! - the blind cut is a real `EXTRUDECUT` with `CommandPayload::ExtrudeCutDepth`;
//! - `FEATUREEDIT` of the base re-runs the real extrusion and the real blind
//!   cut, so the volume is the closed form of the *rebuilt* base minus the
//!   cylinder of the **unchanged** recorded depth;
//! - a bare through-all cut under the same edit removes the full new height,
//!   so blind and through-all rebuilds visibly diverge;
//! - one undo restores the pre-edit blind-cut body and re-derives the base
//!   distance from the restored geometry;
//! - a snapshot reopen keeps the base/cut rows and still rebuilds blind.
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
include!("solid_blind_cut_rebuild_chunks/real_extrude.rs");
include!("solid_blind_cut_rebuild_chunks/blind_cut.rs");
