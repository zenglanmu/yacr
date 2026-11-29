//! HATCHEDIT v1 contract tests (AutoCAD 2026).
//!
//! The typed option subset is `ANGLE <degrees>`, `SCALE <factor>`, `SOLID` and
//! `GRADIENT` against exactly one directly addressable model-space hatch. These
//! tests read the **stored** fill back (pattern angle/scale, fill variant), pin
//! the preserved entity fields and the one-transaction/one-undo shape, and check
//! every refusal writes nothing.

#![allow(unused_imports, unused_macros)]
use super::hatch::{
    circle, entity_count, hatch_app, run, set_flag, set_number, square, the_hatch, undo_depth,
};
use super::*;

use crate::HatchEditOption;
use cad_domain::{HatchFill, HatchGradient, HatchPatternType};

use crate::HatchDrawOrder;
use cad_db::EntityColor;
use cad_domain::HatchStyle;

mod hatchedit_pattern_type_custom_writes_group_76_tw;
mod select;
mod stored_layer;
pub(crate) use hatchedit_pattern_type_custom_writes_group_76_tw::hatchedit_pattern_type_custom_writes_group_76_two_and_keeps_the_fill;
pub(crate) use select::{
    a_gradient_hatch_can_be_turned_solid_and_back_to_the_default_gradient,
    angle_edit_rebuilds_the_pattern_and_preserves_the_entity,
    angle_on_a_solid_fill_and_bad_scale_are_refused,
    bare_and_unknown_edits_are_refused_writing_nothing, edit, pattern, pattern_hatch,
    scale_edit_rebuilds_the_pattern_and_keeps_the_angle, select,
    selection_and_addressability_refusals_write_nothing,
    solid_to_gradient_and_gradient_to_solid_convert_the_fill, stored_hatch,
    the_rebuilt_display_is_fresh_not_a_stale_copy,
    unchanged_values_are_named_no_ops_without_a_transaction,
    viewer_mode_refuses_hatchedit_and_writes_nothing,
};
pub(crate) use stored_layer::{
    hatchedit_color_and_transparency_edits_write_the_entity_display_attributes,
    hatchedit_draw_order_moves_the_selected_hatch_behind_and_in_front,
    hatchedit_global_capability_refusals_are_named_and_write_nothing,
    hatchedit_layer_edits_move_every_target_and_refuse_an_unknown_layer,
    hatchedit_one_run_edits_every_selected_hatch_in_one_undo,
    hatchedit_recreate_boundary_inserts_one_closed_polyline_per_loop,
    hatchedit_separate_hatches_splits_a_multi_loop_hatch_into_one_hatch_per_loop,
    hatchedit_style_and_pattern_type_edits_change_the_stored_properties, layered_hatch_app,
    square_geometry, stored_layer, stored_order,
};
