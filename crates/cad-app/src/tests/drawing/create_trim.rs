#![allow(unused_imports, unused_macros)]
use super::*;

mod create_line_inserts_one_entity_and_one_undo_step;
mod viewer_mode_rejects_all_drawing_commands_without;
pub(crate) use create_line_inserts_one_entity_and_one_undo_step::{
    create_circle_uses_edge_distance_and_rejects_zero_radius,
    create_line_inserts_one_entity_and_one_undo_step,
    create_on_missing_layer_is_refused_without_change, move_insert_composes_its_transform,
    trim_arc_with_no_interior_cut_is_refused_and_changes_nothing,
    trim_deletes_a_line_fully_inside_a_closed_boundary, trim_line_against_line_keeps_the_pick_side,
    trim_refuses_an_unsupported_target_geometry,
    trim_with_no_intersection_is_reported_and_changes_nothing,
};
pub(crate) use viewer_mode_rejects_all_drawing_commands_without::{
    copy_empty_selection_is_refused_without_change, copy_in_viewer_mode_is_refused,
    copy_untransformable_entity_is_refused_without_change,
    drawing_commands_are_work_only_in_the_catalogue,
    empty_move_selection_is_refused_without_change,
    erase_empty_selection_is_refused_without_change,
    viewer_mode_rejects_all_drawing_commands_without_change,
};
