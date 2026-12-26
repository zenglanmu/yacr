//! Constraint graph persistence contract: the session relations are written to
//! `tables/constraints.json` in the snapshot and restored into `SessionState` by
//! `install_snapshot`, with the loaded graph re-solved against the saved lines.

#![allow(unused_imports, unused_macros)]
use cad_app::host::HostController;
use cad_app::{
    Command, CommandId, CommandPayload, ExtendedCommandId, PersistenceState, SelectionSet,
    SketchConstraint, SketchDimensionKind,
};
use cad_domain::{EntityId, InstancePath, Point3, SelectionRef};

#[path = "constraint_roundtrip/constraint_roundtrip_axis_and_coordinate_dimensions_survive_snap.rs"]
mod constraint_roundtrip_axis_and_coordinate_dimensions_survive_snap;
#[path = "constraint_roundtrip/constraint_roundtrip_concentric_and_distance.rs"]
mod constraint_roundtrip_concentric_and_distance;
#[path = "constraint_roundtrip/constraint_roundtrip_controller.rs"]
mod constraint_roundtrip_controller;
#[path = "constraint_roundtrip/constraint_roundtrip_fix.rs"]
mod constraint_roundtrip_fix;
#[path = "constraint_roundtrip/constraint_roundtrip_midpoint_arc.rs"]
mod constraint_roundtrip_midpoint_arc;
#[path = "constraint_roundtrip/constraint_roundtrip_more.rs"]
mod constraint_roundtrip_more;
#[path = "constraint_roundtrip/constraint_roundtrip_pierce.rs"]
mod constraint_roundtrip_pierce;
#[path = "constraint_roundtrip/constraint_roundtrip_pierce_arc.rs"]
mod constraint_roundtrip_pierce_arc;
#[path = "constraint_roundtrip/constraint_roundtrip_pierce_ellipse.rs"]
mod constraint_roundtrip_pierce_ellipse;
#[path = "constraint_roundtrip/constraint_roundtrip_pierce_ellipse_arc.rs"]
mod constraint_roundtrip_pierce_ellipse_arc;
#[path = "constraint_roundtrip/constraint_roundtrip_symmetric_lines.rs"]
mod constraint_roundtrip_symmetric_lines;
#[path = "constraint_roundtrip/constraint_roundtrip_symmetric_radials.rs"]
mod constraint_roundtrip_symmetric_radials;
#[path = "constraint_roundtrip/constraint_roundtrip_tangent.rs"]
mod constraint_roundtrip_tangent;
#[path = "constraint_roundtrip/constraint_roundtrip_tangent_ellipse.rs"]
mod constraint_roundtrip_tangent_ellipse;
#[path = "constraint_roundtrip/constraint_roundtrip_tangent_side.rs"]
mod constraint_roundtrip_tangent_side;
pub(crate) use constraint_roundtrip_axis_and_coordinate_dimensions_survive_snap::{
    axis_and_coordinate_dimensions_survive_snapshot_install,
    end_point_coordinates_survive_snapshot_install, point_coordinates_survive_snapshot_install,
};
pub(crate) use constraint_roundtrip_concentric_and_distance::{
    aligned_distance_between_two_points_drives_and_persists,
    aligned_distance_refuses_a_line_pair_by_name,
    aligned_distance_refuses_a_mixed_or_wrong_count_selection,
    concentric_on_two_circles_persists_one_relation_and_solves_centers,
    concentric_refuses_a_non_circle_selection_by_name,
};
pub(crate) use constraint_roundtrip_controller::{
    a_constraint_graph_survives_snapshot_install, a_driving_dimension_survives_snapshot_install,
    a_radial_dimension_survives_snapshot_install, an_angular_dimension_survives_snapshot_install,
    constrain, controller, deleting_the_dimension_persists_an_empty_table,
    erasing_a_constrained_line_drops_the_relation_before_save, execute, line, select,
};
pub(crate) use constraint_roundtrip_fix::{
    delconstraint_drops_fix_and_unlocks_the_entity, fix_circle_and_arc_pin_center_and_radius,
    fix_is_refused_in_viewer_mode_without_writing, fix_line_locks_its_endpoints_and_persists,
    fix_line_then_midpoint_stays_put, fix_point_pins_the_point,
    fix_refuses_wrong_selections_by_name, fix_replaces_the_stored_targets_on_the_same_entity,
    fix_rows_reject_missing_and_bad_fixed_values,
};
pub(crate) use constraint_roundtrip_midpoint_arc::{
    delconstraint_drops_midpoint_arc_and_frees_the_point,
    midpoint_arc_conflict_leaves_geometry_and_relations_untouched,
    midpoint_arc_is_refused_in_viewer_mode_without_writing,
    midpoint_arc_refuses_wrong_selections_by_name, midpoint_on_arc_is_idempotent_for_the_same_pair,
    midpoint_point_and_arc_normalize_point_first_and_persist,
    midpoint_point_on_a_fixed_arc_lands_on_the_mid_sweep_point,
    midpoint_point_on_a_rotated_reversed_arc_uses_the_mid_sweep_angle,
};
pub(crate) use constraint_roundtrip_more::{
    delconstraint_drops_midpoint_and_symmetric_relations_without_moving_geometry,
    midpoint_and_symmetric_are_refused_in_viewer_mode_without_writing,
    midpoint_and_symmetric_refuse_wrong_selections_by_name,
    midpoint_conflict_leaves_geometry_and_relations_untouched,
    midpoint_drives_the_point_to_the_line_midpoint_and_persists,
    midpoint_lands_on_a_pinned_line_at_the_line_midpoint,
    symmetric_conflict_leaves_geometry_and_relations_untouched,
    symmetric_keeps_the_point_order_and_is_idempotent_for_the_same_pair,
    symmetric_pairs_two_points_about_the_line_axis_and_persists,
};
pub(crate) use constraint_roundtrip_pierce::{
    delconstraint_drops_pierce_and_frees_the_point,
    fixed_off_line_point_conflicts_with_pierce_without_writing,
    pierce_is_refused_in_viewer_mode_without_writing,
    pierce_point_onto_arc_uses_the_arc_segment_and_keeps_the_span,
    pierce_point_onto_circle_moves_point_or_radius,
    pierce_point_onto_line_solves_writes_back_and_persists,
    pierce_refuses_wrong_selections_by_name,
};
pub(crate) use constraint_roundtrip_pierce_arc::{
    delconstraint_drops_pierce_arc_and_frees_the_point,
    pierce_arc_conflict_leaves_geometry_and_relations_untouched,
    pierce_on_arc_is_idempotent_for_the_same_pair,
    pierce_point_inside_fixed_arc_lands_on_the_segment,
    pierce_point_onto_arc_in_sweep_solves_on_the_segment_and_persists,
    pierce_point_onto_full_turn_arc_uses_the_whole_circle,
    pierce_point_outside_arc_sweep_lands_on_the_nearest_endpoint,
    undo_restores_point_and_arc_after_pierce_on_arc,
};
pub(crate) use constraint_roundtrip_pierce_ellipse::{
    delconstraint_drops_pierce_ellipse_and_frees_the_point,
    fixed_off_ellipse_point_conflicts_with_pierce_without_writing,
    pierce_ellipse_is_refused_in_viewer_mode_without_writing,
    pierce_ellipse_refuses_wrong_selections_and_tilted_plane_by_name,
    pierce_point_onto_ellipse_solves_writes_back_and_persists,
    pierce_point_onto_partial_ellipse_uses_the_ellipse_segment,
    pierce_point_onto_rotated_ellipse_keeps_the_axis_direction,
};
pub(crate) use constraint_roundtrip_pierce_ellipse_arc::{
    delconstraint_drops_pierce_ellipse_arc_and_frees_the_point,
    pierce_ellipse_arc_conflict_leaves_geometry_and_relations_untouched,
    pierce_ellipse_arc_is_refused_in_viewer_mode_without_writing,
    pierce_on_ellipse_arc_is_idempotent_for_the_same_pair,
    pierce_point_inside_quarter_ellipse_projects_onto_the_arc,
    pierce_point_outside_quarter_ellipse_lands_on_the_nearest_endpoint_and_persists,
    pierce_point_onto_full_ellipse_keeps_the_supporting_ellipse_result,
    pierce_quarter_ellipse_with_negative_z_normal_uses_cross_normal_major_for_minor_axis,
    pierce_reverse_sweep_quarter_ellipse_uses_the_same_segment,
    pierce_tiny_sweep_ellipse_lands_on_its_endpoint,
    undo_restores_point_after_pierce_on_ellipse_arc,
};
pub(crate) use constraint_roundtrip_symmetric_lines::{
    delconstraint_drops_symmetric_lines_and_frees_the_lines,
    symmetric_lines_are_refused_in_viewer_mode_without_writing,
    symmetric_lines_conflict_leaves_geometry_and_relations_untouched,
    symmetric_lines_keep_selection_order_and_are_idempotent,
    symmetric_lines_mirror_two_fixed_lines_about_a_fixed_axis,
    symmetric_lines_pair_two_lines_about_the_axis_and_persist,
    symmetric_lines_refuse_wrong_selections_by_name,
};
pub(crate) use constraint_roundtrip_symmetric_radials::{
    delconstraint_drops_symmetric_radials_and_frees_the_radials,
    symmetric_radials_accept_circle_arc_and_arc_pairings_preserving_spans,
    symmetric_radials_are_refused_in_viewer_mode_without_writing,
    symmetric_radials_conflict_leaves_geometry_and_relations_untouched,
    symmetric_radials_keep_selection_order_and_are_idempotent,
    symmetric_radials_mirror_a_fixed_circle_about_a_fixed_axis,
    symmetric_radials_pair_two_circles_about_the_axis_and_persist,
    symmetric_radials_refuse_wrong_selections_by_name,
};
pub(crate) use constraint_roundtrip_tangent::{
    delconstraint_drops_a_tangent_relation_without_moving_geometry,
    repeating_the_same_tangent_keeps_one_relation, tangent_accepts_an_arc_and_preserves_its_span,
    tangent_conflict_leaves_geometry_and_relations_untouched,
    tangent_is_refused_in_viewer_mode_without_writing,
    tangent_keeps_the_minus_side_for_a_below_line_circle,
    tangent_line_and_circle_solves_line_first_and_persists,
    tangent_refuses_selections_that_are_not_one_line_and_one_arc,
};
pub(crate) use constraint_roundtrip_tangent_ellipse::{
    delconstraint_drops_tangent_ellipse_and_frees_the_line,
    repeating_tangent_ellipse_refreshes_the_stored_side_from_current_geometry,
    tangent_ellipse_conflict_leaves_geometry_and_relations_untouched,
    tangent_ellipse_is_refused_in_viewer_mode_without_writing,
    tangent_ellipse_legacy_row_without_a_side_keeps_the_current_side,
    tangent_ellipse_partial_and_rotated_use_the_supporting_ellipse,
    tangent_ellipse_refuses_wrong_selections_and_tilted_plane_by_name,
    tangent_ellipse_side_minus_drives_the_other_side_and_persists,
    tangent_line_and_ellipse_solves_line_first_and_persists,
};
pub(crate) use constraint_roundtrip_tangent_side::{
    conflicting_stored_side_on_pinned_geometry_refuses_the_load,
    repeating_tangent_refreshes_the_stored_side_from_current_geometry,
    stored_side_is_used_when_the_loaded_graph_is_solved_again,
    tangent_legacy_row_without_a_side_loads_and_keeps_the_current_side,
    tangent_side_survives_snapshot_install_and_keeps_the_side,
    tangent_stores_the_current_side_in_the_relation_and_the_row,
};
