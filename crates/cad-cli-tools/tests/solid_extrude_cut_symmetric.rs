//! `EXTRUDECUT SYMMETRIC <total>` geometry through the **real** `solidcore`
//! modeler.
//!
//! The command-layer cutter arithmetic is pinned with a fake modeler in
//! `crates/cad-app/tests/extrude_cut_symmetric.rs`; this file closes the
//! real-kernel gap: an 80 × 60 rectangle extruded 40 (base row order 0) with a
//! r = 15 circle profile at z = 10 is cut with `SYMMETRIC 30`. The centred
//! cutter spans z = -5..25 and opens the bottom face, so the removed volume is
//! the box overlap `π·15²·25` (the solidcore seam maps single shells only and
//! refuses a sealed internal cavity). A one-sided blind depth of 30 from the
//! same profile spans z = 10..40 and removes 30 heights, proving the symmetric
//! form uses the total width. The test also covers an oversized total at the
//! mid-plane (cuts through), a `FEATUREEDIT` of the symmetric row to total
//! width 20, one-undo restoration, a snapshot reopen and invalid totals refused
//! before any write.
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
    BrepData, CadError, DatabaseId, EntityId, InstancePath, LayerId, ObjectId, Point3, Revision,
    SelectionRef, SemanticGeometry, SpaceId, TaskStamp,
};
use cad_kernel_adapter::{execute_solid, SolidModeler, SolidOperation, SolidRequest};
use cad_kernel_solidcore::{SolidCoreModeler, SolidCoreTessellator};
include!("solid_extrude_cut_symmetric_chunks/symmetric_total.rs");
include!("solid_extrude_cut_symmetric_chunks/symmetric_total_width.rs");
