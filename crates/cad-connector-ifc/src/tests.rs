//! IFC contract tests: both schemas, placement, opening subtraction, units,
//! refusal channels, limits, cancellation, mesh invariants and detection.

#![allow(unused_imports, unused_macros)]
use std::cell::Cell;
use std::sync::Arc;

use super::*;
use cad_connector_core::{
    detect_format, DrawingFormat, ImportLimits, ImportPhase, IFC_SCHEMA_REFUSED,
};
use cad_connector_step::StepImporter;
use cad_domain::{
    CadError, Completeness, DatabaseId, DocumentId, EntityCapability, Mesh, SemanticGeometry,
    SupportStatus,
};

mod request_bytes;
mod textured_tessellation;
pub(crate) use request_bytes::{
    an_opening_without_a_host_is_reported_not_drawn,
    an_unresolved_length_unit_is_drawing_units_and_partial, assert_mesh_invariants, bounds,
    cancellation_is_honoured, diagnostic_codes,
    every_element_refused_is_an_error_not_an_empty_success, extent, fixture,
    garbage_bytes_are_corrupt_data, ifc2x3_two_walls_keep_distinct_placed_bounds,
    ifc4_wall_imports_one_mesh_in_metres, ifc_detection_differs_from_step_by_file_schema,
    ifc_never_reaches_the_step_importer, import_fixture,
    mesh_invariants_hold_for_every_imported_fixture, meshes, opening_subtraction_adds_triangles,
    over_limit_file_size_is_invalid_input, over_limit_triangle_count_is_invalid_input,
    progress_reaches_every_phase_with_real_counts, real_ifc_from_env_is_imported, request_bytes,
    triangle_total, truncated_ifc_is_corrupt_data, Bounds,
};
pub(crate) use textured_tessellation::{
    a_textured_product_cut_by_an_opening_reports_the_void_fallback,
    a_textured_tessellation_imports_uvs_and_an_embedded_png,
    an_external_image_texture_is_reported_and_never_read, decode_png, import_textured,
    textured_tessellation, textured_tessellation_with,
    the_ifc_png_encoder_round_trips_into_register_texture, EXTERNAL_IMAGE_TEXTURE, OPENING_RECORDS,
    PIXEL_TEXTURE_2X1,
};
