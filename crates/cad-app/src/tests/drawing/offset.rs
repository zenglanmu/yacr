#![allow(unused_imports, unused_macros)]
use super::*;

use crate::command_payload::{OffsetGapType, OffsetLayer, OffsetMode, OffsetOptions};

mod layered_block_source_app;
mod offset_line_creates_a_parallel_line_on_the_picke;
mod offset_options_payload_reaches_the_option_entry;
pub(crate) use layered_block_source_app::{
    layered_block_source_app, line_y, offset_command, offset_copies_the_source_layer_and_space,
    offset_display_state_survives_undo_redo,
    offset_explicit_distance_uses_the_pick_only_for_the_side,
    offset_multiple_erase_and_current_layer_are_one_undo_step,
    offset_refuses_a_degenerate_line_source, offset_reports_sub_element_and_instance_refs,
    two_layer_line_app, undo_depth,
};
pub(crate) use offset_line_creates_a_parallel_line_on_the_picke::{
    app_with_drawing, offset_carries_the_source_render_attributes,
    offset_circle_grows_outward_and_shrinks_inward, offset_is_refused_in_viewer,
    offset_line_creates_a_parallel_line_on_the_picked_side, offset_line_on_the_opposite_side,
    offset_line_with_a_point_on_the_line_is_refused, offset_refuses_unsupported_geometry,
    offset_requires_exactly_one_selection,
};
pub(crate) use offset_options_payload_reaches_the_option_entry::{
    offset_ellipse_and_elliptical_arc_produce_a_spline_not_an_ellipse,
    offset_options_payload_reaches_the_option_entry_point_through_dispatch,
    offset_spline_source_offsets_to_a_spline_and_refuses_a_non_planar_one,
};
