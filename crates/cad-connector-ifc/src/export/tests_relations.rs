//! Contract tests for relation export (ADR-0042 D10 leftovers, D3 tail).
//!
//! **Evidence boundary.** The roundtrip is *self-consistency* only: the bytes
//! this writer produces are read back by the pinned IFC reader in this crate
//! (`crate::IfcImporter`). It is not a golden file, not an external IFC checker,
//! not a vendor application opening the file, and not a certification.

#![allow(unused_imports, unused_macros)]
use std::sync::Arc;

use cad_connector_core::{
    ExportJob, ExportLimits, ExportSpace, Exporter, ImportLimits, ImportRequest, Importer,
};
use cad_db::{
    BimDefinition, BimDefinitions, BimElement, BimEvidence, BimKey, BimRelation, BimRelationKind,
    BimRelations, BimSource, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer,
    Layout,
};
use cad_domain::{
    Completeness, DatabaseId, DocumentId, EntityId, LayerId, LayoutId, Mesh, ObjectId, Point3,
    Revision, SemanticGeometry, SpaceId, SupportStatus, UnitContext,
};

use super::*;
use crate::IfcExporter;

mod tests_relations_a_nesting_order_does_not_orphan_a_shared_type;
mod tests_relations_fixture_document_id;
pub(crate) use tests_relations_a_nesting_order_does_not_orphan_a_shared_type::{
    a_database_without_relations_exports_the_same_bytes_as_before,
    a_nesting_order_does_not_orphan_a_shared_type,
    a_relation_endpoint_missing_is_skipped_and_counted,
    a_relation_table_alone_does_not_change_the_mesh_bytes,
    an_aggregate_relation_is_reported_not_faked, relations_round_trip_through_the_importer,
};
pub(crate) use tests_relations_fixture_document_id::{
    aggregates_referencing, bim_database, bim_source,
    contained_relation_places_the_element_in_its_source_storey, container_of, containment_records,
    database, definitions, entity, export, exporter, fnv, import, key, layers, layout,
    mesh_database, nest_records, nested_relation_writes_ifcrelnests, plain_database, refs,
    relation, slab, step_id, text, triangle_mesh, wall, FIXTURE_DOCUMENT_ID, LEVEL0_GID,
    LEVEL1_GID, SLAB_GID, TYPE_GID, WALL2_GID, WALL_GID,
};
