//! Kernel records kept on solidcore results, and the next lift they serve.
//!
//! Round 168 found that a boolean result could not be measured (or booleans a
//! second time) because the neutral writer re-derived a record whose uses were
//! not in solidcore's canonical order. Keeping the kernel's own record with a
//! **single unplaced shell** fixes that; multi-shell and placed results must not
//! carry one (their next lift keeps the existing refusal/recompute path).
//!
//! This file is the real-kernel contract for that behaviour:
//!
//! - A: the user-visible `MASSPROP` command after a blind `EXTRUDECUT`;
//! - B: `ExtrudeProfile`, `Fillet`, `Chamfer` and `OffsetFace` results keep the
//!   record and their next `MassProperties` lift still matches the closed form;
//! - C: an `EXTRUDE` body's record survives a snapshot install and measures the
//!   same volume after reopen;
//! - D: a multi-shell result stays record-free (the crate unit test
//!   `ops::tests::keep_record_writes_only_for_a_single_unplaced_shell`, plus the
//!   existing `solid_boolean_multi_shell` integration test).
//!
//! **Evidence boundary**: Linux x86-64 contract only (real `solidcore`, no GPU,
//! no window, no carrier). It is not visual/pixel/performance evidence and says
//! nothing about non-Linux modeler wiring.

use std::f64::consts::PI;
use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    Command, CommandId, CommandPayload, ExtendedCommandId, PersistenceState, SelectionSet,
    ToolParameter, ToolValue,
};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    BrepCurve, BrepData, DatabaseId, DocumentId, EntityId, InstancePath, LayerId, ObjectId, Point3,
    Revision, SelectionRef, SemanticGeometry, SpaceId, TaskStamp,
};
use cad_kernel_adapter::{
    execute_solid, PrimitiveSpec, SolidEdgeSelector, SolidFaceSelector, SolidModeler,
    SolidOperation, SolidOutcome, SolidRequest,
};
use cad_kernel_solidcore::{SolidCoreModeler, SolidCoreTessellator};
include!("solid_kernel_record_lift_chunks/massprop_command.rs");
