//! Contract tests for the BIM-aware IFC4 export path (ADR-0042 Phase 2, D10).
//!
//! **Evidence boundary.** The "roundtrip" here is *self-consistency* only: the
//! bytes this writer produces are read back by the pinned IFC reader in this
//! crate. It is not a golden file, not an external IFC checker, not a vendor
//! application opening the file, and not a certification. The GlobalId
//! roundtrip uses a GlobalId copied from the synthetic IFC fixture, not a real
//! model.

#![allow(unused_imports, unused_macros)]
use std::sync::Arc;

use cad_connector_core::{
    ExportJob, ExportLimits, ExportSpace, Exporter, ImportLimits, ImportRequest, Importer,
};
use cad_db::{
    BimDefinition, BimDefinitions, BimElement, BimEvidence, BimProperty, BimPropertySet, BimSource,
    BimValue, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer, Layout,
};
use cad_domain::{
    Completeness, DatabaseId, DocumentId, EntityId, LayerId, LayoutId, Mesh, ObjectId, Point3,
    Revision, SemanticGeometry, SpaceId, SupportStatus, UnitContext,
};
use ifc_lite_export::plan::PropertyValue;

use super::*;
use crate::export::bim_value::{convert_psets, decode_global_id, real_value};
use crate::IfcExporter;

mod tests_bim_fixture_wall_global_id;
mod tests_bim_ifc_global_id_round_trips_through_the_database;
pub(crate) use tests_bim_fixture_wall_global_id::{
    a_bim_database_writes_storeys_types_psets_and_materials,
    a_bim_free_database_exports_the_same_bytes_as_before, bim_database, bim_source,
    default_bim_database, definitions, entity, export, exporter, fnv,
    ifc_global_id_round_trips_through_the_encoder, plain_database, slab, text, triangle_mesh, wall,
    FIXTURE_DOCUMENT_ID, FIXTURE_WALL_GLOBAL_ID,
};
pub(crate) use tests_bim_ifc_global_id_round_trips_through_the_database::{
    a_derived_type_class_outside_the_whitelist_is_skipped_not_faked,
    a_duplicate_source_global_id_falls_back_and_reports,
    a_heuristic_pset_is_skipped_by_default_and_included_on_request,
    a_null_property_is_skipped_and_reported,
    a_real_value_converts_its_unit_and_refuses_an_unknown_one,
    an_inconsistent_declared_type_class_is_skipped_not_replaced,
    an_invalid_source_global_id_falls_back_and_reports,
    an_unknown_category_falls_back_to_proxy_and_reports,
    an_unresolved_storey_leaves_the_element_in_the_building,
    every_writable_category_is_canonical_and_has_a_known_shape,
    ifc_global_id_round_trips_through_the_database,
};
