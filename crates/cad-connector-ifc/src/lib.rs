//! IFC (ISO 10303-21, `IFC2X3` / `IFC4` / `IFC4X3`) import adapter.
//!
//! IFC carries a parametric/B-rep building model. This adapter uses
//! [`ifc_lite_core`] to scan and decode the Part 21 records and
//! [`ifc_lite_geometry`]'s [`GeometryRouter`] to mesh every geometry-bearing
//! product. The resulting triangles are written through the shared
//! [`cad_connector_core::MeshImport`] scaffold, so IFC publishes the same
//! capability rows as OBJ/STL/STEP: draw/pick `Verified`, measure `Unsupported`
//! (a mesh is not a MEASURE target, and the exact B-rep is discarded).
//!
//! The four facts below were read from the verified `ifc-lite-core` /
//! `ifc-lite-geometry` **28.3.0** source, not assumed:
//!
//! * **API sequence.** `build_entity_index` → `EntityDecoder::with_index` →
//!   `EntityScanner::next_entity` (`src/parser/scanner.rs:116`) filtered by
//!   `is_geometry_job` → `GeometryRouter::with_units` →
//!   `process_element_with_voids_parts` (`src/router/voids/mod.rs:131`).
//!   A returned `Mesh` is `positions: Vec<f32>`, `normals: Vec<f32>` (parallel
//!   to positions, i.e. one normal per vertex), `indices: Vec<u32>`.
//! * **Units.** The router's `unit_scale` is applied by `scale_positions`
//!   (`src/router/processing.rs:55`: "Scale mesh positions from file units to
//!   meters"), and placements are scaled by the same factor
//!   (`src/router/transforms/mod.rs:108`). `with_units`
//!   (`src/router/mod.rs:283`) resolves the project's declared length unit to a
//!   metre scale via `project_unit_scale` (`src/router/unit_admission.rs:75`). Returned positions are therefore **metres**, not
//!   the file's declared unit. An unresolved unit chain leaves the scale at
//!   `1.0`, so the coordinates are raw file units and are reported as
//!   [`UnitContext::drawing_units`] — never silently as millimetres.
//! * **Placement.** `process_element*` walks the element's
//!   `IfcLocalPlacement` chain (`resolve_object_placement`,
//!   `src/router/transforms/mod.rs:108`) and bakes it into the vertices
//!   (`place_mesh` / `place_sub_meshes`, same file). The returned mesh is in
//!   **world** metres; the test `two_walls_keep_distinct_placed_bounds` pins
//!   that two placed walls do not stack at the origin. A mesh may still carry a
//!   non-zero `Mesh::origin` when the router relativised f32 coordinates for
//!   precision; this adapter folds `origin` back into every vertex, so the
//!   database always holds absolute world coordinates.
//! * **Void subtraction.** `process_element_with_voids_parts` subtracts the
//!   host's `IfcRelVoidsElement` openings (`void_index_from_content` +
//!   `propagate_voids_to_parts`); the test
//!   `opening_subtraction_adds_triangles` pins that a wall with an opening
//!   produces more triangles than the same wall without one. CSG is best-effort:
//!   boolean failures are drained from the router and reported as
//!   [`DIAG_CSG_FAILURE`], never presented as an uncut success.
//!
//! Losses are never silent:
//! * An element whose mesh fails to build is reported with
//!   [`DIAG_ELEMENT_FAILED`] and makes the import `Partial`; an element that
//!   meshes to no triangle is [`DIAG_ELEMENT_EMPTY`].
//! * A file whose every geometry-bearing product fails is
//!   [`CadError::Unsupported`] with [`ALL_ELEMENTS_FAILED`], never an empty
//!   success. A file with no geometry-bearing product at all is
//!   [`CadError::CorruptData`] with [`NO_GEOMETRY_PRODUCTS`].
//! * Style/material colour (`IfcStyledItem`) is not imported: entity colour
//!   falls back to `ByLayer`, reported by [`DIAG_STYLE_NOT_IMPORTED`] and
//!   `Partial`.
//! * Base-colour textures **are** imported (ADR-0038): an embedded
//!   `IfcBlobTexture`/`IfcPixelTexture` becomes a document-owned PNG and the
//!   mesh carries its UV0. An `IfcImageTexture` names an external file and is
//!   reported by [`DIAG_EXTERNAL_TEXTURE_UNAVAILABLE`], never read; a textured
//!   product that is cut by an opening keeps the void path and reports
//!   [`DIAG_TEXTURED_VOID_FALLBACK`] (upstream's CSG cut cannot carry UVs).
//!   Untextured products keep the colour path unchanged.
//! * `vendor_records` is empty and `ImportRequest::xref` is ignored: IFC has
//!   neither Tianzheng records nor CAD external references.
//!
//! There is **no glTF exposure in this crate**. The IFC4 writer lives in the
//! [`export`] module of this same connector and is declared as an L1 lossy
//! export on [`DESCRIPTOR_IFC`].

#![allow(unused_imports, unused_macros)]
use cad_connector_core::{
    compute_identity, ifc_schema as ifc_file_schema, ConnectorDescriptor, ExportCapability,
    FidelityLevel, ImportCapability, ImportPhase, ImportProgress, ImportProgressSink, ImportReport,
    ImportRequest, ImportedDrawing, Importer, MeshImport, NoopProgress, SpecVisibility,
};
use cad_db::EntityColor;
use cad_domain::{CadError, CadResult, Diagnostic, Unit, UnitContext};
use ifc_lite_core::{
    build_entity_index, is_geometry_job, resolve_length_unit, EntityDecoder, EntityScanner, IfcType,
};
use ifc_lite_geometry::{
    build_texture_index, propagate_voids_to_parts, void_index_from_content, GeometryRouter,
    Mesh as IfcMesh, TextureAttachment,
};

pub mod export;
mod mesh;
mod semantics;
mod texture;
pub use export::{BimExportPolicy, IfcExporter};
use mesh::element_mesh;
use semantics::IfcSemantics;
pub use texture::{
    DIAG_EXTERNAL_TEXTURE_UNAVAILABLE, DIAG_TEXTURED_VOID_FALLBACK, DIAG_TEXTURE_ENCODE_FAILED,
    DIAG_UVS_DROPPED,
};

#[cfg(test)]
mod tests;

#[path = "lib/lib_diag_units_canonicalised.rs"]
mod lib_diag_units_canonicalised;
#[path = "lib/lib_import.rs"]
mod lib_import;
#[path = "lib/lib_resolve_units.rs"]
mod lib_resolve_units;
pub use lib_diag_units_canonicalised::{
    IfcImporter, ALL_ELEMENTS_FAILED, DIAG_BIM_BUDGET_EXCEEDED, DIAG_BIM_ELEVATION_UNRESOLVED,
    DIAG_BIM_MATERIAL_UNRESOLVED, DIAG_BIM_PROPERTY_SET_UNSUPPORTED,
    DIAG_BIM_PROPERTY_VALUE_UNSUPPORTED, DIAG_BIM_QUANTITY_SET_NOT_STORED,
    DIAG_BIM_QUANTITY_SET_STORED, DIAG_BIM_RELATION_BUDGET_EXCEEDED,
    DIAG_BIM_RELATION_ENDPOINT_MISSING, DIAG_BIM_SOURCE_ID_MISSING, DIAG_BIM_STOREY_UNRESOLVED,
    DIAG_BIM_TYPE_UNRESOLVED, DIAG_CONTENT_HASH_DROP, DIAG_CSG_FAILURE, DIAG_DEGENERATE_TRIANGLE,
    DIAG_ELEMENT_EMPTY, DIAG_ELEMENT_FAILED, DIAG_ENTITY_UNDECODABLE, DIAG_ITEM_UNSUPPORTED,
    DIAG_NORMALS_DROPPED, DIAG_OPENING_WITHOUT_HOST, DIAG_STYLE_NOT_IMPORTED,
    DIAG_UNITS_CANONICALISED, DIAG_UNITS_UNKNOWN, IFC_MESH_TYPE_KEY, NO_GEOMETRY_PRODUCTS,
    UNITS_REFUSED,
};
pub(crate) use lib_diag_units_canonicalised::{Job, Stats, Units};
pub use lib_resolve_units::DESCRIPTOR_IFC;
pub(crate) use lib_resolve_units::{
    declares_length_unit, drain_router_diagnostics, record_units, resolve_units, unit_context,
    unit_display,
};
