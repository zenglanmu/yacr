//! Contract tests for the RVT preview lane.
//!
//! Unit 1 (`rvt` -> GLB) runs against the committed upstream `rvt` scaffold
//! fixture: Apache-2.0, metadata-only, and honestly **zero** geometry. Unit 2
//! (GLB -> mesh) runs against a synthetic two-node GLB authored in this
//! repository; it is the test that proves node world transforms are applied.

#![allow(unused_imports, unused_macros)]
use std::io::{Cursor, Write};
use std::path::Path;
use std::sync::Arc;

use cad_connector_core::{detect_format, DrawingFormat, ImportLimits, ImportRequest};
use cad_domain::{CadError, DatabaseId, DocumentId, MeshPbr, SupportStatus};
use serde_json::{json, Value};

use super::*;
use crate::glb::{linear_to_srgb_byte, validate_factor};

mod a_texture_reference_marks_the_import_partial_wit;
mod fixture;
mod oversized_input_is_an_invalid_input_with_counts;
mod pbr;
pub(crate) use a_texture_reference_marks_the_import_partial_wit::{
    a_family_shaped_container_imports_metadata_without_fake_geometry,
    a_family_with_unreadable_part_atom_is_still_refused,
    a_glb_without_materials_keeps_every_entity_bylayer,
    a_non_finite_base_color_factor_keeps_bylayer,
    a_project_without_part_atom_is_readable_but_a_missing_elem_table_is_not,
    a_texture_reference_marks_the_import_partial_with_its_own_code,
    an_exporter_chosen_opacity_is_stored_and_counted,
    an_ole_container_without_revit_streams_is_not_a_revit_file,
    an_out_of_range_base_color_factor_keeps_bylayer,
    an_out_of_range_material_index_is_refused_at_parse_without_panicking,
    decode_cancellation_is_honoured_before_the_rvt_run, family_classification_uses_byte_signals,
    linear_base_colours_use_the_srgb_transfer_function, material_losses_become_stable_diagnostics,
    materials_become_srgb_colour_opacity_or_bylayer,
    progress_reports_reading_then_parsing_before_the_no_geometry_refusal,
    the_rvt_scaffold_decodes_to_an_empty_glb_without_claiming_geometry,
    the_rvt_scaffold_import_is_an_explicit_refusal_not_an_empty_success,
};
pub(crate) use fixture::{
    a_degenerate_triangle_is_dropped_and_counted, a_glb_without_a_scene_is_refused,
    a_node_cycle_is_refused, a_real_revit_project_imports_when_supplied,
    a_sparse_accessor_is_refused_by_name, an_external_buffer_is_refused, assert_mesh_invariants,
    bounds, cancellation_during_the_walk_is_honoured,
    detection_recognises_the_ole_magic_as_the_ole_container, entity_limit_names_the_instance_count,
    face_index_limit_names_the_real_count, face_limit_names_the_real_count, fixture, glb_fixture,
    glb_texture_references_are_counted_not_ignored, import_error, materials_glb_fixture,
    normals_are_rotated_and_normalised, patch_a_position_to_nan_is_rejected, placed, request,
    two_nodes_keep_distinct_world_bounds,
};
pub(crate) use oversized_input_is_an_invalid_input_with_counts::{
    a_verified_ceiling_still_never_claims_measurability, cfb_with, family_container,
    family_container_with_atom, glb_parts, oversized_input_is_an_invalid_input_with_counts,
    rebuild_glb, release_status_is_the_capability_ceiling,
};
