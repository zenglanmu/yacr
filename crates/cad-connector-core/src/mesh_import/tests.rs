#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::EntityTransparency;
use cad_domain::{BodyDisplay, BodyExact, BodyKind, DatabaseId, DocumentId, Point3, Precision};

mod tests_each_inserted_type_key_gets_its_own_capability_r;
mod tests_request;
pub(crate) use tests_each_inserted_type_key_gets_its_own_capability_r::{
    a_single_key_import_still_reports_exactly_one_capability_row,
    an_import_that_inserted_nothing_reports_no_capability_row,
    declared_edge_snap_measure_is_partial_only_for_keys_that_stored_edges,
    each_inserted_type_key_gets_its_own_capability_row, measure_of,
    only_the_body_key_of_an_edge_only_insert_is_reported,
    stored_display_edges_stay_unsupported_without_an_explicit_declaration,
};
pub(crate) use tests_request::{
    a_body_with_no_drawable_geometry_is_refused_by_name, a_non_image_is_refused_by_name,
    a_png_and_a_jpeg_get_deterministic_content_addressed_keys,
    a_textured_mesh_reaches_the_finished_database,
    a_wire_body_without_triangles_inserts_from_edges_alone, bim, body,
    each_texture_budget_is_a_named_refusal_that_keeps_state, edge_polyline,
    finish_carries_the_bytes_into_the_database, identical_bytes_are_stored_once, is_texture_key,
    jpeg, png, push_body_with_attributes_keeps_the_display_edges,
    push_mesh_keeps_the_documented_bylayer_defaults,
    push_mesh_with_attributes_stores_an_explicit_opacity, request, request_with,
    set_entity_bim_for_an_unknown_entity_reports_and_fails,
    set_entity_bim_reaches_the_finished_database, triangle,
};
