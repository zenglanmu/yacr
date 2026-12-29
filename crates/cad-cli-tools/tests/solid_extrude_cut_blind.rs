//! Blind `EXTRUDECUT <depth>` geometry through the **real** `solidcore` modeler.
//!
//! `crates/cad-app/tests/extrude_cut_depth.rs` pins the command-layer cutter
//! arithmetic with a fake modeler; `solid_extrude_cut.rs` drills a real
//! through-all circle but only asserts the shape changed. This file closes the
//! gap for the real kernel: every blind direction/placement removes the exact
//! cylinder volume from the real box (measured through the kernel's
//! `MassProperties`), keeps the box bounds, records the blind depth in the
//! applied-history row, and survives undo and a snapshot round trip.
//!
//! **Evidence boundary**: Linux x86-64 contract only (real kernel, no GPU, no
//! window, no carrier). It is not visual/pixel/performance evidence.

use std::f64::consts::PI;
use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    Command, CommandId, CommandPayload, ExtendedCommandId, PersistenceState, SelectionSet,
};
use cad_db::FeatureOperation;
use cad_domain::{
    CadError, EntityId, InstancePath, Point3, Revision, SelectionRef, SemanticGeometry, TaskStamp,
};
use cad_kernel_adapter::{execute_solid, SolidModeler, SolidOperation, SolidRequest};
use cad_kernel_solidcore::{SolidCoreModeler, SolidCoreTessellator};
include!("solid_extrude_cut_blind_chunks/bare_extrudecut.rs");
include!("solid_extrude_cut_blind_chunks/invalid_blind.rs");
