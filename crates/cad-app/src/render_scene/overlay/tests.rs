#![allow(unused_imports, unused_macros)]
use super::selection::same_entity_instance;
use super::*;
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    BlockId, DatabaseId, EntityId, InstancePath, LayerId, Mesh, ObjectId, Precision, Revision,
    SemanticGeometry, SpaceId, SubElementId, Transform3,
};

mod transient_identity;

mod a_face_and_its_entity_produce_one_overlay_batch;
mod ellipse_preview;
mod empty_box_segments_yield_no_batch_and_empty_inpu;
mod marker_sizing;
mod p;
mod point_styles;
mod polygon_preview;
mod polyline_preview;
mod rectang_preview;
mod snap_glyphs;
mod spline_preview;
pub(crate) use a_face_and_its_entity_produce_one_overlay_batch::{
    a_face_and_its_entity_produce_one_overlay_batch_and_one_flag,
    axes_overlay_draws_a_symmetric_origin_cross_below_the_highlight,
    cancelling_a_preview_makes_it_disappear, crossing_box_is_green_at_the_same_draw_order,
    each_snap_kind_produces_a_distinct_marker_shape, empty_preview_yields_no_batches,
    empty_snap_hints_yield_no_batch, entity_flags_fingerprint_tracks_hover_and_hidden, hint,
    measurement_cursor_extends_the_chain_to_the_last_point,
    measurement_preview_produces_n_minus_one_segments_and_markers,
    overlay_fingerprint_tracks_each_visibility_flag, overlay_fingerprint_tracks_snap_hints,
    overlay_fingerprint_tracks_sub_element_selection_and_cursor, segment_pairs, selection_box,
    snap_hint_kinds, snap_hint_markers_scale_with_the_marker_size,
    snap_hint_overlay_is_one_bounded_batch_above_the_cursor,
    snap_hints_false_suppresses_measurement_markers_but_keeps_the_chain,
    window_box_is_one_blue_batch_at_the_box_selection_draw_order,
};
pub(crate) use empty_box_segments_yield_no_batch_and_empty_inpu::{
    empty_box_segments_yield_no_batch_and_empty_inputs,
    entity_flags_fingerprint_ignores_the_box_selection,
    overlay_fingerprint_tracks_every_box_endpoint,
};
pub(crate) use p::{
    a_sub_element_selection_still_gets_an_overlay_batch, block_child_ref, drawing,
    empty_selection_yields_no_batches, entity,
    entity_level_selection_is_flags_not_an_overlay_batch, face, flags_inputs,
    insert_root_is_unresolved_for_the_flags_resolver, legacy_representation_for_item,
    legacy_selection_highlight, mesh_child_ref, mesh_insert_drawing, model_ref, p,
    resolve_only_selected_refs_matches_the_full_scan_for_sub_elements, stamp,
    sub_element_highlight_is_identical_across_a_camera_settle, two_face_mesh,
    two_insert_instances_flag_independently,
    unresolved_entity_level_ref_is_reported_by_the_flags_resolver,
};
