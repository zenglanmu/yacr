//! PLY/OFF contract tests: encodings, property order, losses, limits and
//! explicit refusals.

#![allow(unused_imports, unused_macros)]
use std::sync::Arc;

use super::*;
use cad_connector_core::{ImportRequest, Importer};
use cad_domain::{CadError, Completeness, DatabaseId, DocumentId, Mesh, SemanticGeometry, Unit};

mod coff_float_colours_are_handled;
mod ply_ascii_fixture;
pub(crate) use coff_float_colours_are_handled::{
    ambiguous_off_colours_are_dropped_with_a_diagnostic, coff_float_colours_are_handled,
    off_alpha_and_face_colour_are_reported_as_dropped, off_cancellation_is_honoured,
    off_limits_are_invalid_input_with_real_counts, off_non_finite_coordinate_is_corrupt,
    off_out_of_range_index_is_corrupt, off_short_face_is_reported_partial,
    off_trailing_data_is_corrupt, off_truncated_file_is_corrupt_naming_the_shortfall,
    partial_colour_triple_is_rejected, partial_vertex_colours_are_dropped_with_a_diagnostic,
    unknown_off_variant_is_refused_by_stable_code,
};
pub(crate) use ply_ascii_fixture::{
    a_ply_without_texture_coordinates_stays_complete,
    ascii_little_endian_and_big_endian_ply_are_equivalent, codes,
    committed_ascii_ply_imports_one_entity_with_normals_colours_and_ngon_note,
    committed_coff_imports_colours_and_two_triangles,
    committed_off_imports_one_entity_with_three_triangles, corrupt_with,
    declared_texture_coordinates_are_reported_not_silently_consumed,
    degenerate_triangle_is_dropped_and_reported, float_colour_channels_are_mapped_to_u8,
    invalid_with, meshes, non_finite_vertex_coordinate_is_corrupt, off_error, one_mesh,
    out_of_range_face_index_is_corrupt, ply_cancellation_is_honoured, ply_error,
    ply_limits_are_invalid_input_with_real_counts,
    property_order_permutation_does_not_shift_values, request,
    short_face_is_reported_partial_and_skipped,
    trailing_bytes_after_the_declared_elements_are_corrupt,
    truncated_ascii_payload_is_corrupt_naming_the_shortfall,
    truncated_binary_payload_is_corrupt_not_an_empty_success,
    unsupported_colour_type_is_dropped_with_a_diagnostic,
    unsupported_format_and_property_type_are_explicit_refusals, COFF_FIXTURE, OFF_FIXTURE, OFF_TRI,
    PLY_ASCII_FIXTURE, PLY_BE_FIXTURE, PLY_LE_FIXTURE, TRI_PLY,
};
