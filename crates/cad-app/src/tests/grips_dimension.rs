//! `DIMENSION` definition-point grip contract tests (`crate::grips`).
//!
//! Pins the whole dimension family of the grip model: the per-subtype handle order
//! (indices and bit-exact positions), the drag rule (one stored DXF point replaced,
//! then a **re-synthesis** with the entity's own style and text override), the
//! degenerate-definition refusals, and the hit-testing/tie-break behaviour.
//!
//! Fixtures use binary-exact, non-round coordinates (`0.5`, `-1.75`, `12.25`, …) so
//! "every other field is bit-identical" and "the measurement is this exact value"
//! are real comparisons. The two angular measurements are degrees of an `atan2`
//! sweep, i.e. transcendental, so those are asserted to `1e-12` instead of by bits.

#![allow(unused_imports, unused_macros)]
use super::grips::{assert_bits_eq, assert_reason, ent, grip_id, p3};
use super::*;
use cad_db::DbEntity;

use crate::grips::{
    apply_grip, grip_hit, grip_hit_planar, grips_for_entity, GripKind, REASON_DIMENSION_DEGENERATE,
    REASON_NON_FINITE_TARGET, REASON_STALE_HANDLE, REASON_ZERO_DISPLACEMENT,
};
use cad_domain::{
    DimensionDefinition, DimensionGeometry, DimensionKind, DimensionPoints, DimensionStyleValues,
    StyleId,
};

mod dragging_the_linear_second_point_recomputes_the;
mod grip_hit_finds_a_dimension_definition_point;
mod style;
pub(crate) use dragging_the_linear_second_point_recomputes_the::{
    a_kept_text_override_survives_a_definition_point_drag,
    a_non_definition_point_kind_on_a_dimension_is_a_stale_handle,
    a_non_finite_dimension_target_is_refused_before_the_geometry_is_read,
    a_picture_branch_dimension_is_re_synthesized_by_a_drag,
    a_radial_point_on_arc_dragged_onto_the_centre_is_degenerate,
    a_refused_dimension_drag_leaves_the_pure_model_untouched,
    an_angular_arc_location_on_the_vertex_is_degenerate,
    an_index_past_the_subtypes_handle_count_is_a_stale_handle,
    dragging_a_dimension_point_onto_itself_is_zero_displacement,
    dragging_an_angular_2ln_line_end_recomputes_the_angle,
    dragging_an_angular_3pt_second_point_keeps_the_right_angle,
    dragging_the_linear_second_point_recomputes_the_measurement,
    dragging_the_ordinate_feature_recomputes_the_datum_relative_measurement,
    dragging_the_radial_point_on_arc_recomputes_the_measurement,
    dragging_the_text_middle_point_moves_only_that_point,
    two_line_angular_dimension_driven_parallel_is_degenerate,
};
pub(crate) use grip_hit_finds_a_dimension_definition_point::{
    grip_hit_finds_a_dimension_definition_point,
    grip_hit_misses_a_dimension_whose_points_are_out_of_tolerance,
    grip_hit_planar_finds_a_dimension_point_at_another_elevation,
    grip_hit_tie_goes_to_the_lower_dimension_index,
};
pub(crate) use style::{
    aligned_definition, aligned_dimension_uses_the_linear_handle_order, angular_2ln_definition,
    angular_2ln_dimension_exposes_six_definition_point_grips, angular_3pt_definition,
    angular_3pt_dimension_exposes_five_definition_point_grips, assert_handle_list, definitions,
    dimension_entity, dimension_geometry, documented_slots, drag_and_check, dragged_dimension,
    every_documented_slot_of_every_subtype_is_draggable_and_exclusive, linear_definition,
    linear_dimension_exposes_four_definition_point_grips, ordinate_definition,
    ordinate_dimension_exposes_four_definition_point_grips, radial_definition,
    radial_dimension_exposes_center_point_on_arc_and_text_middle, style, target_for, OVERRIDE,
    STYLE_NAME,
};
