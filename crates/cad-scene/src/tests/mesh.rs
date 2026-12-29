//! Mesh and line batch construction and topology.

#![allow(unused_imports, unused_macros)]
use super::*;

mod lines_batch_has_no_triangles_or_normals;
mod mesh_batch_is_indexed_and_carries_normals_and_ed;
mod pbr_mesh_emits_no_edge_overlay;
pub(crate) use lines_batch_has_no_triangles_or_normals::{
    a_pbr_material_with_bad_or_out_of_range_factors_is_dropped_whole,
    a_pbr_texture_without_uvs_is_dropped_but_the_scalar_factors_survive,
    a_texture_with_misaligned_or_invalid_uvs_is_sanitised_not_panicked,
    line_topologies_do_not_consume_the_triangle_budget, lines_batch_has_no_triangles_or_normals,
    mesh_batch_carries_the_converted_pbr_material,
    mesh_batch_carries_uvs_and_a_resource_key_for_a_textured_mesh,
    mesh_texture_keys_are_deduplicated_and_sorted,
    mesh_texture_keys_collect_the_base_colour_and_all_four_pbr_keys, pbr_material,
    pbr_material_bytes_charge_the_keys_and_the_tangent_stream, pbr_quad,
    textured_mesh_upload_bytes_and_cpu_bytes_charge_the_uv_stream, textured_quad,
    untextured_mesh_uploads_no_uv_stream_even_when_it_carries_uvs, EMISSIVE_KEY, MR_KEY,
    NORMAL_KEY, OCCLUSION_KEY, TEXTURE_KEY,
};
pub(crate) use mesh_batch_is_indexed_and_carries_normals_and_ed::{
    a_mesh_with_only_shared_edges_has_no_boundary_and_is_not_a_text_glyph,
    body_edges_only_fragment_becomes_a_line_batch_with_no_triangles,
    body_mesh_batch_uses_its_stored_edges_not_the_triangle_derived_ones,
    body_stored_edges_are_deduplicated_and_degenerate_segments_dropped,
    body_stored_edges_are_relative_to_the_batch_local_origin,
    body_xray_splits_a_translucent_mesh_batch_and_an_opaque_edge_batch,
    body_wireframe_edges_only_fragment_is_a_line_batch_with_no_triangles,
    filled_mesh_can_disable_its_edge_overlay_without_changing_triangle_topology,
    mesh_batch_is_indexed_and_carries_normals_and_edges,
    mesh_with_stored_edges_but_no_usable_segment_keeps_the_triangle_overlay,
    quad_overlay_is_the_surface_boundary_without_the_diagonal,
    text_glyph_class_is_an_indexed_mesh_without_edge_overlay,
    text_glyph_is_explicit_and_stored_edges_are_never_text,
};
pub(crate) use pbr_mesh_emits_no_edge_overlay::{
    a_body3d_still_emits_its_stored_edges, pbr_mesh_emits_no_edge_overlay,
};
