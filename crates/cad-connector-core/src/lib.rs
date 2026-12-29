//! Format-neutral import contract shared by every drawing importer.
//!
//! Spec v2.0 §7.1: the request/limits/progress/report vocabulary a carrier uses
//! to drive an import lives here, and a concrete format adapter (for example the
//! DWG/DXF adapter) implements [`Importer`] on top of it. Nothing in
//! this crate knows a file format, a parser crate or a UI toolkit, so a second
//! format can reuse the exact same call-site contract.
//!
//! `cad-db` stays the sole authority: [`ImportedDrawing::database`] is the built
//! database, and every other field is derived metadata about that build.

mod connector;
pub use connector::{
    Connector, ConnectorDescriptor, ExportCapability, FidelityLevel, ImportCapability,
    ReportDirection, SpecVisibility,
};

mod detect;
pub use detect::{detect_format, ifc_schema, step_file_schema, DrawingFormat, OFF_FAMILY_PREFIXES};

pub mod export;
include!("ifc_schema.rs");

mod mesh_import;
pub use mesh_import::{MeshImport, MeshImportOutcome, DIAG_BIM_ENTITY_REFUSED};

use std::path::{Path, PathBuf};
use std::sync::Arc;

use cad_db::DrawingDatabase;
use cad_domain::{
    CadResult, Completeness, DatabaseId, Diagnostic, DocumentId, DocumentIdentity,
    EntityCapability, UnitContext,
};
use cad_resources::{ResourceLimits, XrefFileSource};
include!("max_file.rs");
include!("file_limit.rs");
