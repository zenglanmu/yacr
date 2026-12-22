//! Shared host wiring: application + session + one document slot.
//!
//! Spec v2.0 §2.1(4), §4.2, §9: every platform host (Android, Web, CLI)
//! assembles the same core objects and drives them through the same
//! `Application::execute` command path. Hosts own platform I/O (files, GPU,
//! lifecycle); this module owns the business path so hosts cannot drift apart.

#![allow(unused_imports, unused_macros)]
use std::sync::Arc;

use cad_connector_acadrust::ImportedDrawing;
use cad_db::{
    transform_geometry, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer,
};
use cad_domain::*;
use cad_measure::{MeasurementEngine, SnapCandidate, SnapTarget};

use crate::{
    AppMode, Application, Command, CommandOutcome, Document, DrawToolKind, InputSnap, SessionState,
    Viewport,
};

mod databases;
mod display_switches;
mod documents;
mod domain;
mod draw_create;
mod draw_intent_map;
mod draw_pick;
mod export_options;
mod import_constraints;
mod make2d;
mod mesh;
mod multiple;
mod navigation;
mod open_import;
mod point_cloud;
mod properties;
mod render_edit;
mod report_json;
pub mod resources;
mod snapshot;
mod solids;
mod tolerance;
mod ucs;
mod vendor_properties;
mod vendor_semantics;

#[cfg(test)]
mod tests;

/// The import report type read via [`HostController::last_import_report`].
pub use cad_connector_acadrust::ImportReport;
/// External-reference loading policy and host file access.
///
/// Re-exported because [`HostController::open_bytes_with_xref`] and
/// [`HostController::begin_async_open_with_xref`] take it: host-side code should
/// not need a direct `cad-connector-acadrust` dependency to pass the policy.
pub use cad_connector_acadrust::XrefOptions;
/// External-reference file source trait and error.
///
/// Re-exported so host adapters and shared-layer tests can install an
/// in-memory or platform [`XrefOptions`] source without a direct
/// `cad-resources` dependency edge.
pub use cad_resources::{XrefFileSource, XrefSourceError};
/// A connector's compatibility report and export result (bytes + report).
pub use cad_connector_core::{CompatReport, ExportOutput};
pub use databases::{
    blank_database, demo_database, snap_candidates_near, snap_candidates_near_uncached,
    snap_candidates_near_with_policy,
};
/// The Save-As export option types (ACIS payload version, DXF container).
///
/// Re-exported so host-side code can name the option types without a direct
/// `cad-connector-acadrust` dependency, exactly like [`XrefOptions`].
pub use export_options::{AcisVersion, DxfTarget, ExportOptions};
pub use make2d::Make2DJobPoll;
pub use mesh::MeshJobPoll;
pub use point_cloud::PointCloudAttachPoll;
/// The background solid boolean and mesh job poll results (ADR-0036 / ADR-0061).
pub use solids::SolidBooleanPoll;

mod opened_drawing;
mod set_active_layer;
mod set_selection;
mod with_demo_document;
pub use opened_drawing::{HostController, NewDrawing, OpenedDrawing};
/// The owner-thread snapshot input the recovery worker encodes off-thread.
pub use snapshot::SnapshotInput;
