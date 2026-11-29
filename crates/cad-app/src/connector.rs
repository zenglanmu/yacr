//! The connector registry: one ordered dispatch table for every drawing format.
//!
//! Imports are decided by an **ordered probe list** (first claiming connector
//! wins) and exports by a `format_id` lookup. The order preserves exactly the
//! decisions the old hardcoded `match` in [`crate::import`] made:
//!
//! `SKP → DGN V7 → OLE (DGN V8 via the DGN adapter's own `sniff`, else RVT) →
//! DWG → DXF → IFC (Part 21 `FILE_SCHEMA`) → STEP → glTF → STL → PLY → OFF → OBJ`,
//! and nothing claims bytes it cannot read (the caller then gets
//! [`unclaimed_input`]).
//!
//! A build may compile a subset of the lanes out (`formats-*` features). Every
//! absent adapter is gated here, and the bytes it would have claimed are answered
//! by [`absent_import_reason`] instead: a compiled-out format is a named
//! `unsupported-runtime` refusal, never a generic "not a drawing".
//!
//! Descriptors are `const`s owned by whichever crate implements the format; this
//! module only wires them together, so the UI can list capabilities without
//! naming an adapter crate.
//!
//! One [`FormatConnector`] per format holds both directions: an optional import
//! lane with its ordered probes, and the export keys this build wires. A
//! descriptor declares `export: Some(..)` iff it has at least one export key; a
//! compiled-in format with no writer is an **explicit**
//! `export.<id>.not_implemented`, never an empty success.
//!
//! Evidence note: the descriptors' version strings are documentation. The only
//! verification this repository has for the readers is the committed fixture /
//! contract tests and the bounded runs listed in `docs/compatibility.md`; no
//! entry here is a vendor-compatibility claim.

#![allow(unused_imports, unused_macros)]
use cad_connector_acadrust::export::{AcadrustExporter, AcisVersion, DxfTarget, ExportFormat};
use cad_connector_acadrust::AcadrustImporter;
use cad_connector_core::{
    detect_format, ConnectorDescriptor, DrawingFormat, ExportJob, ExportOutput, Exporter,
    ImportProgressSink, ImportRequest, ImportedDrawing, Importer, SpecVisibility,
};
#[cfg(feature = "formats-dgn")]
use cad_connector_dgn::DgnImporter;
#[cfg(feature = "formats-gltf")]
use cad_connector_gltf::{GltfContainer, GltfExporter, GltfImporter};
#[cfg(feature = "formats-ifc")]
use cad_connector_ifc::{IfcExporter, IfcImporter};
#[cfg(feature = "formats-mesh")]
use cad_connector_mesh::{
    MeshExporter, MeshFormat, ObjImporter, OffImporter, PlyImporter, StlImporter,
};
#[cfg(feature = "formats-rvt")]
use cad_connector_rvt::RvtImporter;
#[cfg(feature = "formats-skp")]
use cad_connector_skp::{SkpExporter, SkpImporter};
#[cfg(feature = "formats-step")]
use cad_connector_step::StepImporter;
use cad_domain::{CadError, CadResult};
use std::sync::LazyLock;

// Each format crate owns its descriptor; this module only wires the constants
// into the registry. `pub use` keeps the historical `cad_app::DESCRIPTOR_*`
// paths (and the crate-root re-exports) working. A descriptor is only visible
// when its adapter is compiled in, so a slim registry cannot name a format it
// cannot back.
pub use cad_connector_acadrust::export::{DESCRIPTOR_DWG, DESCRIPTOR_DXF};
#[cfg(feature = "formats-dgn")]
pub use cad_connector_dgn::DESCRIPTOR_DGN;
#[cfg(feature = "formats-gltf")]
pub use cad_connector_gltf::DESCRIPTOR_GLTF;
#[cfg(feature = "formats-ifc")]
pub use cad_connector_ifc::DESCRIPTOR_IFC;
#[cfg(feature = "formats-mesh")]
pub use cad_connector_mesh::{DESCRIPTOR_OBJ, DESCRIPTOR_OFF, DESCRIPTOR_PLY, DESCRIPTOR_STL};
#[cfg(feature = "formats-rvt")]
pub use cad_connector_rvt::DESCRIPTOR_RVT;
#[cfg(feature = "formats-skp")]
pub use cad_connector_skp::DESCRIPTOR_SKP;
#[cfg(feature = "formats-step")]
pub use cad_connector_step::DESCRIPTOR_STEP;

mod all_formats_compiled;
pub(crate) mod builtin;
mod is_step;
#[cfg(test)]
mod slim_tests;
#[cfg(test)]
mod table_tests;
#[cfg(test)]
mod tests;
pub(crate) use all_formats_compiled::ACADRUST;
#[cfg(feature = "formats-dgn")]
pub(crate) use all_formats_compiled::DGN;
#[cfg(feature = "formats-gltf")]
pub(crate) use all_formats_compiled::GLTF;
#[cfg(feature = "formats-ifc")]
pub(crate) use all_formats_compiled::IFC;
#[cfg(feature = "formats-rvt")]
pub(crate) use all_formats_compiled::RVT;
#[cfg(feature = "formats-skp")]
pub(crate) use all_formats_compiled::SKP;
#[cfg(feature = "formats-step")]
pub(crate) use all_formats_compiled::STEP;
pub use all_formats_compiled::{
    absent_export_reason, absent_import_reason, unclaimed_input, ConnectorRegistry, ExportLane,
    ExportSettings, FormatConnector, ImportLane, OpenedSource, ALL_FORMATS_COMPILED,
    KNOWN_EXPORT_KEYS,
};
#[cfg(feature = "formats-mesh")]
pub(crate) use all_formats_compiled::{OBJ, OFF, PLY, STL};
#[cfg(feature = "formats-ifc")]
pub(crate) use builtin::is_ifc;
#[cfg(any(feature = "formats-dgn", feature = "formats-rvt"))]
pub(crate) use builtin::is_ole;
#[cfg(feature = "formats-skp")]
pub(crate) use builtin::is_skp;
pub use builtin::opened_source;
#[cfg(feature = "formats-dgn")]
pub(crate) use builtin::{is_dgn, is_dgn_v8};
pub(crate) use builtin::{is_dwg, is_dxf};
#[cfg(feature = "formats-ifc")]
pub(crate) use is_step::export_ifc;
#[cfg(feature = "formats-skp")]
pub(crate) use is_step::export_skp;
#[cfg(feature = "formats-step")]
pub(crate) use is_step::is_step;
pub(crate) use is_step::{export_dwg, export_dxf};
#[cfg(feature = "formats-gltf")]
pub(crate) use is_step::{export_glb, export_gltf, export_gltf_container, is_gltf};
#[cfg(feature = "formats-mesh")]
pub(crate) use is_step::{
    export_mesh, export_obj, export_off, export_ply, export_stl_ascii, export_stl_binary, is_obj,
    is_off, is_ply, is_stl,
};
