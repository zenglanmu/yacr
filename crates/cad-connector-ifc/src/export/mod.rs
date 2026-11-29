//! IFC4 export writer: neutral `cad-db` meshes to `IfcTriangulatedFaceSet`.
//!
//! The writer is a thin adapter from the shared [`cad_connector_core::Exporter`]
//! contract onto `ifc-lite-export`'s export-plan executor:
//!
//! 1. every model-space mesh entity is collected (a [`cad_domain::Mesh`] body,
//!    or a [`cad_db::DbEntity`]'s 3D body display cache);
//! 2. one empty IFC4 file is built with [`ifc_lite_export::plan::skeleton`]
//!    (project / site / building, SI metres);
//! 3. each mesh is added as an `IfcBuildingElementProxy` contained in the
//!    building, with its triangles as an `IfcTriangulatedFaceSet`;
//! 4. the executor's output is returned with a [`cad_connector_core::CompatReport`]
//!    that names every written mesh and every drop.
//!
//! # Units
//!
//! The skeleton is SI metres, so `cad-db` coordinates are converted **once**,
//! at this boundary, by the job's `UnitContext::source` factor
//! (`mm` 0.001 … `ft` 0.3048). A missing context, or `Unit::DrawingUnits`, is a
//! named refusal ([`UNITS_UNKNOWN`]): the writer never assumes millimetres.
//!
//! # Determinism and evidence
//!
//! No clock, no RNG: the skeleton's GlobalIds and every added object's GlobalId
//! come from fixed role tags and the `cad-db` `ObjectId`, and the plan header
//! carries no timestamp. The same database always produces byte-identical
//! output, which the crate's tests pin.
//!
//! The only validation of the produced bytes is a **self-consistency**
//! roundtrip through this crate's own reader (the pinned reader reads back the
//! same triangle count). That is not vendor acceptance, not a golden file and
//! not a certification: no external IFC checker or vendor application was run.
//!
//! What the writer does not represent: per-vertex colours, normals, materials,
//! property sets, layers, blocks, paper space and analytic (non-mesh) geometry.
//! Every source entity it cannot write is reported, never silently skipped; an
//! attribute that cannot ride along with a written mesh is reported once by kind
//! (`export.ifc.colors_dropped`, `export.ifc.normals_dropped`,
//! `export.ifc.layers_dropped`) and moves the verdict to `Partial`.
//!
//! A body that still writes its triangles but also carries stored display-edge
//! polylines (`BodyDisplay::edges`) gets one per-entity `Partial` conversion
//! (`export.ifc.stored_edges_not_written`) naming the real polyline/segment
//! counts; its `IfcTriangulatedFaceSet` is still written and stays exact. A body
//! with stored edges but no triangles is a wire body the writer cannot carry at
//! all, so it is a named drop (`export.ifc.wire_body_not_written`) and is never
//! double-reported as written-geometry edge loss.
//!
//! An empty database is not an error: the writer still emits the valid IFC4
//! skeleton and reports `Complete`, because there was no geometry to lose.
//!
//! `WriteReport::findings` from the executor are provenance notes (the skeleton
//! writes no `IfcApplication`, so added objects name a deterministic synthesized
//! owner history). They are not geometry losses and are not copied into the
//! compatibility report; refusals are.

#![allow(unused_imports, unused_macros)]
use std::collections::{BTreeMap, BTreeSet};

use cad_connector_core::{
    CompatCounts, CompatEntry, CompatReport, Connector, ConnectorDescriptor, ExportJob,
    ExportOutput, Exporter, FidelityLevel, ReportDirection,
};
use cad_domain::{
    CadError, CadResult, Completeness, EntityId, ObjectId, SemanticGeometry, SpaceId,
    SupportStatus, Unit, UnitContext,
};
use ifc_lite_export::plan::{
    execute, skeleton, Disposition, ExportPlan, GlobalId, IfcClass, NewObject, NewPlacement,
    ObjectRef, PlanContext, Representation, Skeleton, SkeletonRoot, TriangleMesh, IDENTITY,
};

mod bim;
mod bim_relations;
mod bim_value;

pub use bim::BimExportPolicy;

mod collect_meshes;
mod format_id;
#[cfg(test)]
mod tests;
pub(crate) use collect_meshes::{
    collect_meshes, compat_report, mesh_global_id, plain_plan, skeleton_roots, stable_global_id,
    PlannedExport,
};
pub(crate) use format_id::{
    carries_layer_attributes, count_edge_segments, metre_factor, AttributeLoss, CollectedMesh,
    DropRecord, StoredEdgeLoss, TextureLoss,
};
pub use format_id::{
    IfcExporter, ADD_REFUSED, COLORS_DROPPED, EMPTY_MESH, ENTITY_LIMIT, EXECUTE_FAILED, FORMAT_ID,
    LAYERS_DROPPED, NORMALS_DROPPED, SKELETON_FAILED, SPACE_NOT_EXPORTED, STORED_EDGES_NOT_WRITTEN,
    TEXTURE_NOT_WRITTEN, TRIANGLE_LIMIT, UNITS_UNKNOWN, UNSUPPORTED_GEOMETRY,
    WIRE_BODY_NOT_WRITTEN,
};
