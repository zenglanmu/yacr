#![allow(unused_imports, unused_macros)]
use super::*;
use crate::layers::LayerOverrideSet;
use crate::selection::SelectionSet;
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer};

mod differential;
mod vendor_pick;

mod candidates;
mod p;
mod two_face_mesh;
pub(crate) use p::{
    a_hidden_layer_entity_is_not_pickable_and_returns_when_shown_again, camera_from,
    degenerate_viewport_has_no_pick_tolerance, drawing, entity, face,
    insert_expansion_carries_distinct_instance_paths, invalid_screen_pixel_is_rejected_not_empty,
    model_entity, p, perspective_pick_hits_3d_geometry_along_the_view_ray,
    pick_tolerance_never_drops_below_the_predicate_tolerance,
    pick_tolerance_scales_inversely_with_perspective_height,
    pick_tolerance_scales_with_orthographic_zoom,
    screen_pick_misses_empty_space_without_a_wrong_hit,
    screen_pick_uses_camera_ray_and_returns_closest, space_entity,
    the_screen_pick_honours_layer_visibility, two_insert_instances_are_separable_by_the_hit,
};
pub(crate) use two_face_mesh::{
    a_face_selection_differs_from_its_entity_and_from_an_edge,
    filter_by_index_keeps_identity_exact, filter_by_index_narrows_a_ray_that_misses_every_item,
    mesh_database, mesh_insert_database, mesh_without_a_face_source_is_unresolved_with_a_reason,
    screen_pick_propagates_a_mesh_edge_sub_element,
    screen_pick_propagates_the_mesh_face_sub_element,
    sub_element_is_stable_across_two_insert_instances, two_face_mesh,
    wire_body_with_only_edges_is_pickable,
};
