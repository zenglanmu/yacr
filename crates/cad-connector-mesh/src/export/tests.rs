//! Contract tests: determinism, importer round-trips, losses, limits.

#![allow(unused_imports, unused_macros)]
use std::sync::Arc;

use crate::{
    ObjImporter, OffImporter, PlyImporter, StlImporter, DESCRIPTOR_OBJ, DESCRIPTOR_OFF,
    DESCRIPTOR_PLY, DESCRIPTOR_STL,
};
use cad_connector_core::{
    ConnectorDescriptor, ExportJob, ExportLimits, ExportOutput, ExportSpace, Exporter,
    ImportLimits, ImportRequest, ImportedDrawing, Importer,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer, Layout};
use cad_domain::{
    BlockId, Body3d, BodyDisplay, BodyExact, BodyKind, CadError, Completeness, DatabaseId,
    DocumentId, EntityId, LayerId, LayoutId, Mesh, ObjectId, Point3, Precision, Revision,
    SemanticGeometry, SpaceId, SupportStatus, UnitContext,
};

use super::{MeshExporter, MeshFormat};

mod non_mesh_entity_is_a_named_drop;
mod quad_colors;
mod stored_edges;
pub(crate) use non_mesh_entity_is_a_named_drop::{
    assert_space_is_not_exported, block_space_mesh_is_a_named_drop, body,
    body_display_mesh_is_exported, empty_document_is_refused_for_every_format,
    empty_mesh_and_empty_body_share_the_empty_mesh_code, entity_limit_refuses_by_name,
    mismatched_format_id_is_refused, non_mesh_entity_is_a_named_drop,
    obj_reports_normals_dropped_when_they_are_incomplete, paper_space_mesh_is_a_named_drop,
    stl_exact_count_excludes_meshes_with_dropped_facets,
    triangle_limit_is_checked_before_copying_each_mesh, triangle_limit_refuses_by_name,
    units_are_reported_as_notes,
};
pub(crate) use quad_colors::{
    a_textured_mesh_reports_the_texture_not_written_and_writes_the_same_bytes, database,
    descriptor, each_textured_mesh_entity_gets_its_own_texture_entry, entity,
    every_format_is_byte_identical_across_runs, export_output, import, in_space, job,
    mesh_database, obj_round_trips, off_round_trips_and_keeps_colours, one_mesh,
    ply_round_trip_keeps_the_second_mesh_vertex_indices, ply_round_trips_and_keeps_colours, quad,
    stl_and_obj_report_dropped_colours, stl_ascii_round_trips, stl_binary_round_trips, textured,
    translated, QUAD_COLORS,
};
