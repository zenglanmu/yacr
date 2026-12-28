//! Wave 4 real-edit contracts: `CENTERMARK`, `CENTERLINE`, `NCOPY`,
//! `COPYTOLAYER`, `-COPYTOLAYER`, `CDORDER`, `FLATTEN`, `XPLODE`, `BTRIM`,
//! `BEXTEND`, `CHANGE`, `CHPROP`.
//!
//! Each test asserts the **actual database effect** (entity count/layer/z/draw
//! order), exactly one transaction / one undo step for a write, and the Viewer
//! refusal for the Work-only gate. No command may fake success.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, EntityColor,
    EntityRenderAttributes, Layer,
};

mod centermark_and_centerline_refuse_bad_options_wit;
mod every_wave4_write_is_refused_in_viewer_mode_with;
mod p3;
pub(crate) use centermark_and_centerline_refuse_bad_options_wit::{
    bextend_extends_to_the_selected_insert_members, block_app, boundary_app,
    btrim_trims_against_the_selected_insert_members,
    cdorder_rewrites_draw_order_by_colour_index_in_one_step,
    centermark_and_centerline_refuse_bad_options_without_writing,
    copytolayer_copies_the_rest_onto_the_first_entity_layer_without_touching_originals,
    dash_copytolayer_is_the_same_behaviour, flatten_sets_z_to_zero_and_refuses_mesh_by_name,
    ncopy_copies_member_geometry_at_the_world_transform_and_keeps_the_source,
    ncopy_refuses_a_non_insert_selection_by_name,
    xplode_reuses_explode_and_reports_the_decomposition,
};
pub(crate) use every_wave4_write_is_refused_in_viewer_mode_with::every_wave4_write_is_refused_in_viewer_mode_without_writing;
pub(crate) use p3::{
    build, centerline_creates_one_midway_line_spanning_the_overlap,
    centerline_creates_the_angle_bisector_for_non_parallel_lines,
    centermark_arm_and_centerline_extension_gap_options_apply,
    centermark_creates_two_crossing_lines_per_circle_and_undoes_once,
    centermark_refuses_a_non_circle_selection_by_name_and_writes_nothing, drawing_of, insert, line,
    model_count, p3, part, revision, run, run_payload, select, undo_depth,
};
