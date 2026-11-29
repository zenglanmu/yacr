//! Contract tests for the IFC4 writer.
//!
//! **Evidence boundary.** The "roundtrip" test below proves *self-consistency*
//! only: the bytes this writer produces are read back by the pinned IFC reader
//! in this crate (`crate::IfcImporter`) with the same triangle count. It is not
//! a golden file, not an external IFC checker, not a vendor application opening
//! the file and not a certification.

#![allow(unused_imports, unused_macros)]
use std::sync::Arc;

use cad_connector_core::{
    ExportJob, ExportLimits, ExportSpace, Exporter, ImportLimits, ImportRequest, Importer,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer, Layout};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, CadError, Completeness, DatabaseId, DocumentId,
    EntityId, LayerId, LayoutId, Mesh, ObjectId, Point3, Precision, Revision, SemanticGeometry,
    SpaceId, SupportStatus, Unit, UnitContext,
};

use super::*;

mod a_textured_mesh_reports_the_texture_not_written;
mod exporter;
pub(crate) use a_textured_mesh_reports_the_texture_not_written::{
    a_body_with_colours_and_stored_edges_counts_two_conversions,
    a_body_with_stored_edges_reports_the_edge_loss_and_writes_the_same_bytes,
    a_dropped_entity_reports_its_texture_loss_only_once, a_layered_mesh_reports_the_layer_loss,
    a_textured_mesh_reports_the_texture_not_written_and_writes_the_same_bytes,
    a_wire_body_is_dropped_by_name_and_not_counted_as_written, an_edge_less_body_stays_complete,
    an_empty_database_writes_a_valid_skeleton_and_reports_complete,
};
pub(crate) use exporter::{
    a_line_is_reported_dropped_and_the_report_is_missing,
    a_mesh_with_colours_and_normals_writes_but_reports_both_losses,
    a_mismatched_format_id_is_refused_by_name,
    a_triangle_exports_as_an_ifc4_spatial_structure_with_a_face_set,
    a_triangleless_mesh_is_reported_dropped, database, display_body, entity, export, exporter,
    exporting_twice_is_byte_identical, job, millimetre_coordinates_are_written_in_metres,
    stored_edges, the_written_bytes_round_trip_through_the_pinned_reader, triangle_database,
    triangle_mesh, unknown_units_are_refused_by_name, wire_body,
};
