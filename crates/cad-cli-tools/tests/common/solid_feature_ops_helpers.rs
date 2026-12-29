//! Shared real-kernel fixture and assertion helpers for the feature-history
//! operation tests (`solid_feature_ops.rs`).
//!
//! This module lives under `tests/common/` so Cargo does not compile it as a
//! test binary; the test file opts in with `mod common;`. The fixture is copied
//! from `solid_feature_edit_cut.rs` (r177) and `solid_blind_cut_rebuild.rs`
//! (r171): a 40 × 30 rectangle extruded 20 thick, then r = 5 / r = 4 circles cut
//! blind into it with the real `solidcore` modeler.
#![allow(dead_code)]

use std::f64::consts::PI;
use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    Command, CommandId, CommandPayload, ExtendedCommandId, FeatureOrderInput, FeatureReorderInput,
    PersistenceState, SelectionSet, ToolParameter, ToolValue,
};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, FeatureOperation, Layer};
use cad_domain::{
    BrepData, DatabaseId, DocumentId, EntityId, EntityTransparency, InstancePath, LayerId,
    ObjectId, Point3, Revision, SelectionRef, SemanticGeometry, SpaceId,
};
use cad_kernel_adapter::SolidModeler;
use cad_kernel_solidcore::{SolidCoreModeler, SolidCoreTessellator};
include!("rect_width.rs");
include!("body_hidden.rs");
