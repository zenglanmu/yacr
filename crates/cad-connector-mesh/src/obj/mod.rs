//! Wavefront OBJ import adapter.
//!
//! OBJ is a triangle/polygon soup with no document model, no layers, no units
//! and no external references. Every `tobj` model becomes one
//! [`SemanticGeometry::Mesh`] entity on layer `0` in model space, with
//! `UnitContext::drawing_units()` (OBJ is unitless) and empty
//! [`ImportedDrawing::vendor_records`]. The shared database scaffolding lives in
//! [`cad_connector_core::MeshImport`], so STL and a future STEP tessellation path
//! publish identical capability rows.
//!
//! Losses are never silent:
//! * `tobj` is asked to `triangulate`, so it fan-triangulates every face with
//!   more than three vertices and leaves `face_arities` empty. The raw OBJ text
//!   is therefore scanned for `f` records with more than three corners; finding
//!   any is recorded as [`DIAG_NGON_FAN`] and makes the import
//!   `Completeness::Partial`, because fan triangulation can be wrong for
//!   concave n-gons.
//! * Degenerate (repeated-index or zero-area) triangles are dropped and
//!   reported as [`DIAG_DEGENERATE_TRIANGLE`] rather than written to `cad-db`.
//! * A referenced `mtllib` is not loaded: the import contract is bytes-only and
//!   has no file source. `tobj` returns the geometry with the material `Result`
//!   in error; that loss is reported as [`DIAG_MTL_NOT_LOADED`] and the entity
//!   colour falls back to `ByLayer`.
//! * Texture coordinates (`vt`) and texture materials are **not** imported
//!   (ADR-0038 D6): the MTL/image bytes never reach this importer, so there is
//!   nothing to sample. The file is scanned for `vt`/`mtllib` records and one
//!   document-level [`DIAG_TEXTURE_NOT_IMPORTED`] keeps that loss explicit; the
//!   mesh's `uvs`/`texture` stay empty rather than carrying coordinates no
//!   texture can use.

#![allow(unused_imports, unused_macros)]
use std::io::Cursor;

use cad_connector_core::{
    compute_identity, ConnectorDescriptor, ExportCapability, FidelityLevel, ImportCapability,
    ImportLimits, ImportPhase, ImportProgress, ImportProgressSink, ImportReport, ImportRequest,
    ImportedDrawing, Importer, MeshImport, NoopProgress, SpecVisibility,
};
use cad_db::EntityColor;
use cad_domain::{CadError, CadResult, Diagnostic, Mesh, Point3, UnitContext};
use tobj::{LoadOptions, Material, Model};

#[cfg(test)]
mod tests;

mod diag_ngon_fan;
mod map_normals;
pub(crate) use diag_ngon_fan::{build_mesh, check_mesh_limits, is_zero_area, push_triangle, Group};
pub use diag_ngon_fan::{
    ObjImporter, DIAG_DEGENERATE_TRIANGLE, DIAG_EMPTY_OBJECT, DIAG_MTL_NOT_LOADED, DIAG_NGON_FAN,
    DIAG_TEXTURE_NOT_IMPORTED, OBJ_MESH_TYPE_KEY,
};
pub use map_normals::DESCRIPTOR_OBJ;
pub(crate) use map_normals::{
    count_ngon_faces, declares_texture_data, map_colors, map_normals, material_color, merge_mesh,
    unit_to_u8,
};
