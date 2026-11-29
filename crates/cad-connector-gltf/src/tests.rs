//! Contract tests: hand-built GLB / `.gltf` bytes, frame conversion, honest
//! refusals and the connector descriptor. No external fixtures.

#![allow(unused_imports, unused_macros)]
use std::sync::Arc;

use base64::Engine as _;
use cad_connector_core::{FidelityLevel, ImportLimits, ImportRequest, ImportedDrawing};
use cad_domain::{
    CadError, Completeness, DatabaseId, DocumentId, Point3, SemanticGeometry, SupportStatus,
    UnitContext,
};

use super::*;

// PBR channel cases (ADR-0039 D4), one per authored channel family.
mod a_second_uv_set_is_noted_as_ignored;
mod data_uri_gltf_imports_the_same_geometry;
mod pbr;
mod triangle_primitive;
pub(crate) use a_second_uv_set_is_noted_as_ignored::{
    a_non_repeat_sampler_wrap_is_named_not_reinterpreted,
    a_repeat_or_absent_sampler_wrap_is_not_reported, a_second_uv_set_is_noted_as_ignored,
    a_textured_primitive_with_vertex_colours_keeps_both, with_sampler,
};
pub(crate) use data_uri_gltf_imports_the_same_geometry::{
    a_blend_material_keeps_an_alpha_below_one, a_data_uri_image_imports_the_same_texture,
    a_glb_base_colour_texture_is_imported_with_its_uvs,
    a_glb_with_a_non_2x_json_version_is_refused, a_mask_material_is_imported_opaque_and_reported,
    a_non_2x_asset_version_is_refused_by_name,
    a_primitive_without_a_material_keeps_the_layer_colour,
    a_uv_count_mismatch_drops_the_uv_set_and_the_texture,
    an_external_image_keeps_uvs_and_reports_the_missing_bytes,
    an_opaque_material_ignores_the_factor_alpha, data_uri_gltf_imports_the_same_geometry,
    descriptor_names_both_directions, document_without_a_scene_is_refused,
    external_buffer_is_refused_by_name, sniff_rejects_other_formats,
    triangle_strip_primitive_is_skipped_as_partial,
    vertex_colours_are_multiplied_by_the_material_factor,
    vertex_colours_without_a_material_keep_their_authored_linear_value,
};
pub(crate) use triangle_primitive::{
    binary, codes, color_bytes, color_document_json, colored_binary, document_json,
    draco_compressed_glb_decodes_into_a_mesh, draco_json_gltf_with_an_embedded_buffer_decodes, glb,
    glb_triangle_imports_in_the_cad_frame, import, index_bytes, meshes, only_style, png,
    position_bytes, request, textured_triangle, triangle_json, uv_bytes, with_data_uri_buffer, Bin,
    TextureImage, COLORED_MATERIAL_PRIMITIVE, COLORED_PRIMITIVE, MATERIAL_PRIMITIVE,
    STRIP_PRIMITIVE, TRIANGLE_PRIMITIVE,
};
