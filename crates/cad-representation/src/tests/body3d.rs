//! `SemanticGeometry::Body3d` display mapping.
//!
//! A body is displayed from its derived cache only: a filled mesh when the
//! cache has triangles, otherwise its boundary/feature edges as independent
//! segments. Precision and completeness are the body's own; the geometry source
//! distinguishes an exact body (`KernelMesh`) from a display-only one
//! (`DirectMesh`).

#![allow(unused_imports, unused_macros)]
use super::*;

mod clipped_body_rep;
mod plane_mesh;
pub(crate) use clipped_body_rep::{
    body_with_edges, body_with_neither_mesh_nor_edges_is_missing_not_an_empty_success,
    clipped_body_mesh_falls_back_to_triangle_edges_with_a_named_diagnostic, clipped_body_rep,
    fully_inside_clipped_body_keeps_its_stored_edges_and_reports_nothing,
    unavailable_exact_body_reports_direct_mesh_and_keeps_its_completeness,
    wire_body_draws_its_edges_as_segments_without_a_mesh,
};
pub(crate) use plane_mesh::{
    an_edge_colour_splits_the_stored_overlay_into_a_coloured_line_fragment,
    body_edges_off_hides_a_wire_only_body, body_edges_off_keeps_the_fill_without_the_overlay,
    body_entity, body_mesh_without_stored_edges_keeps_the_plain_mesh_primitive,
    body_stored_edges_are_flattened_to_independent_pairs,
    body_wireframe_wins_over_xray_when_both_flags_are_set,
    body_wireframe_emits_the_stored_edges_as_segments_only,
    body_wireframe_leaves_a_wire_body_as_its_line_segments,
    body_wireframe_off_keeps_the_mesh_with_stored_edges,
    body_wireframe_without_stored_edges_derives_unique_triangle_segments,
    body_xray_keeps_the_fill_translucent_and_edges_opaque,
    body_xray_with_edges_off_keeps_only_the_translucent_fill,
    body_xray_without_stored_edges_derives_an_opaque_overlay,
    exact_sheet_body_mesh_keeps_kernel_source_and_body_precision, expanded_body,
    expanded_body_with, plane_mesh, transforming_a_body_primitive_moves_its_stored_edges,
};
