//! Autodesk Revit (`.rvt` / `.rte`) **preview** import adapter.
//!
//! This is a preview path, not a measurement path. [`rvt`] 0.29.0 recovers
//! Revit element records and exports them as glTF; on Revit **2008–2023** an
//! element's body is its **bounding box** (cut at readable joins), 2024/2025
//! are `partial`, 2026/2027 are `experimental`, and `.rfa`/`.rft` family files
//! yield `PartAtom` metadata (family/types/parameters) while family geometry is
//! still experimental (most families yield none). Its own README says not to
//! rely on the output for measurement or coordination, so:
//!
//! * the GLB is an **implementation detail** (not a user-visible format and
//!   never in detection or pickers);
//! * `rvt`'s per-release status is this import's **status ceiling** — `partial`
//!   becomes [`SupportStatus::Partial`], `experimental`/`unknown` become
//!   [`SupportStatus::Unverified`], never a flattened "supported";
//! * every successful import is `Completeness::Partial`, measure is always
//!   [`SupportStatus::Unsupported`], and a decode with no geometry is an
//!   explicit refusal, never an empty success.
//!
//! The lane is split into two independently testable halves:
//!
//! 1. [`decode`] — Revit bytes -> GLB bytes + coverage facts (tested with the
//!    upstream `rvt` scaffold fixture, which honestly yields **zero** geometry);
//! 2. [`glb`] — GLB bytes -> world-space [`Mesh`]es (tested with a synthetic
//!    two-node GLB authored in this repository, which proves node world
//!    transforms are applied and the nodes do not stack at the origin).
//!
//! Units are metres: glTF 2.0 is metres/+Y up and `rvt`'s root matrix applies
//! its `0.3048` feet-to-metre scale. See [`DIAG_UNITS_METRES`].

#![allow(unused_imports, unused_macros)]
mod decode;
pub mod family;
mod glb;
mod pbr;
mod semantics;
mod source_views;

#[cfg(test)]
mod tests;

pub use decode::{
    classify_document, decode_to_glb, part_atom_declares_family_table, DocumentKind, RvtDecode,
};
pub use family::{
    read_family, read_family_bytes, FamilyMetadata, FamilyParameter, FamilyTaxonomy, FamilyType,
};
pub use glb::{read_glb, GlbScene, MaterialLosses, PlacedMesh};
pub use semantics::{map_model, normalize_ifc_category, RvtSemantics, SemanticsCounts};
pub use source_views::{
    map_catalog, DIAG_SOURCE_VIEWS_BUDGET, DIAG_SOURCE_VIEWS_STORED, DIAG_SOURCE_VIEWS_UNAVAILABLE,
};

use cad_connector_core::{
    compute_identity, ConnectorDescriptor, ImportCapability, ImportPhase, ImportProgress,
    ImportProgressSink, ImportReport, ImportRequest, ImportedDrawing, Importer, MeshImport,
    NoopProgress, SpecVisibility,
};
use cad_db::{EntityColor, EntityRenderAttributes, EntityTransparency};
use cad_domain::{CadError, CadResult, Diagnostic, EntityCapability, SupportStatus, UnitContext};

#[path = "lib/lib_family_no_geometry.rs"]
mod lib_family_no_geometry;
#[path = "lib/lib_record_decode.rs"]
mod lib_record_decode;
pub(crate) use lib_family_no_geometry::{apply_ceiling, weaker};
pub use lib_family_no_geometry::{
    ceiling_for, RvtImporter, DECODE_FAILED, DIAG_ALPHA_CHOSEN,
    DIAG_BIM_AGGREGATE_PARTS_NOT_GROUPED, DIAG_BIM_BUDGET_EXCEEDED, DIAG_BIM_MATERIAL_UNRESOLVED,
    DIAG_BIM_PROPERTY_VALUE_UNSUPPORTED, DIAG_BIM_SOURCE_ID_MISSING, DIAG_BIM_STOREY_UNRESOLVED,
    DIAG_BIM_TYPE_NAME_MISSING, DIAG_BIM_UNVERIFIED, DIAG_CONFIDENCE, DIAG_COVERAGE,
    DIAG_DEGENERATE_TRIANGLE, DIAG_EMPTY_NODE, DIAG_EXPORT_NOTES, DIAG_EXPORT_WARNINGS,
    DIAG_FAMILY_EXPORT_FAILED, DIAG_FAMILY_METADATA, DIAG_FAMILY_METADATA_ONLY,
    DIAG_MATERIAL_IGNORED, DIAG_NORMALS_DROPPED, DIAG_PBR_HEURISTIC, DIAG_PBR_IGNORED,
    DIAG_PREVIEW_GEOMETRY, DIAG_PRIMITIVE_MODE_SKIPPED, DIAG_RELEASE_STATUS, DIAG_SKIPPED_ELEMENTS,
    DIAG_TEXTURE_NOT_IMPORTED, DIAG_UNITS_METRES, DIAG_UNREAD_STREAMS, DIAG_UNSUPPORTED_FEATURES,
    EMPTY_GLB, EXTERNAL_BUFFER, FAMILY_NO_GEOMETRY, GLB_INVALID, INDEX_OUT_OF_RANGE,
    INVALID_TRANSFORM, MESH_WITHOUT_POSITIONS, NODE_CYCLE, NON_FINITE_VERTEX, NOT_A_REVIT_FILE,
    NO_GEOMETRY, NO_SCENE, RELEASE_UNSUPPORTED, RVT_MESH_TYPE_KEY, RVT_OPEN_LIMITS,
    SPARSE_ACCESSOR,
};
pub use lib_record_decode::DESCRIPTOR_RVT;
pub(crate) use lib_record_decode::{
    record_decode, record_material_losses, record_scene, summarize,
};
