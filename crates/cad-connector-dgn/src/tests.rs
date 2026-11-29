//! Contract tests for the DGN vector importer.
//!
//! The two committed fixtures are GDAL autotest files (`fixtures/dgn/`): a V7
//! design file and a V8 (OLE) model with a shared cell, a raster-less tag and an
//! unmodelled multi-line element. Synthetic `cadkit_core::Document`s cover the
//! degradation paths that the fixtures do not contain. Device rendering,
//! pixels and performance are **not** covered here.

#![allow(unused_imports, unused_macros)]
use std::sync::Arc;

use cad_connector_core::{
    compute_identity, ImportLimits, ImportReport, ImportRequest, ImportedDrawing, Importer,
};
use cad_db::DrawingDatabase;
use cad_domain::{
    CadError, DatabaseId, DocumentId, Point3, SemanticGeometry, TransactionId, Unit, UnitContext,
};
use cadkit_core::{
    Block as KitBlock, Entity, EntityKind, Layer as KitLayer, LengthUnit, Model, ModelKind,
    Point3 as KitPoint3, Units, Vec3,
};

use crate::map::Mapper;
use crate::{
    DgnImporter, BLOCK_MISSING, DEPTH_LIMIT, ENTITY_LIMIT, GEOMETRY_REJECTED,
    LEVEL_SYMBOLOGY_UNDECODED, LINETYPE_PATTERN_UNSCALED, NOT_A_DGN_FILE, NO_GEOMETRY,
    RASTER_NOT_LOADED, SPLINE_FIT_POINTS, TAGS_NOT_STORED, UNKNOWN_ELEMENT, UNKNOWN_ELEMENTS_ONLY,
};

mod cell_definition;
mod request;
pub(crate) use cell_definition::{
    a_cyclic_cell_graph_is_not_emitted_recursively,
    a_degenerate_ellipse_is_dropped_with_a_diagnostic,
    a_document_with_no_entity_refuses_with_no_geometry, a_fit_point_only_spline_becomes_a_polyline,
    a_full_ellipse_keeps_its_full_turn, a_raster_is_image_geometry_with_per_pixel_vectors,
    a_raster_without_a_pixel_size_is_an_opaque_placeholder,
    a_spline_with_no_usable_curve_data_is_dropped_with_a_diagnostic,
    a_zero_sweep_arc_is_dropped_with_a_diagnostic,
    an_insert_without_a_block_definition_is_skipped_not_invented,
    an_unknown_only_document_is_unsupported_not_empty_success, cell_definition,
};
pub(crate) use request::{
    a_paper_linetype_without_a_master_unit_is_reported_not_guessed,
    cancellation_stops_before_reading, cell_insert, close, codes,
    every_imported_entity_is_writable_through_the_validated_path, find, fixture, import_fixture,
    kit_point, line, map_document, not_a_dgn_file_is_refused_by_name,
    over_entity_limit_is_a_named_invalid_input, over_file_limit_is_invalid_input, request,
    synthetic, v7_imports_text_circle_polyline_line,
    v8_imports_metres_block_insert_and_flattens_groups,
    v8_level_flags_are_reported_and_never_become_layer_attributes,
    v8_linetype_pattern_is_converted_from_paper_millimetres,
};
