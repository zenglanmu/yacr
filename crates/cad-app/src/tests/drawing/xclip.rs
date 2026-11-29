//! `XCLIP` contract tests: refusals, the three switch forms, the read-only
//! report, the block-local ↔ world mapping, and the one-undo-step write.
//!
//! The clip is a **display** attribute on the INSERT, so every assertion reads
//! it back from `entity_render_attributes` (never from the entity geometry). A
//! refusal must leave the revision, the undo stack and the stored clip
//! untouched; a write bumps the revision once and records exactly one undo step
//! that restores the previous display state.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::command_payload::XClipCommand;
use cad_domain::BlockClip;

mod an_identical_clip_is_a_no_op;
mod payload;
pub(crate) use an_identical_clip_is_a_no_op::{
    a_polygon_is_stored_and_rendered_as_a_region,
    a_refused_depth_range_leaves_the_stored_band_untouched,
    a_rotated_reference_accepts_a_rectangle_and_reports_its_quad, an_identical_clip_is_a_no_op,
    block_local_corners_map_to_world_for_a_translated_and_scaled_insert,
    clipdepth_sets_and_clears_the_band_in_one_undo_step,
    redefining_the_boundary_keeps_the_stored_depth_band, the_boundary_follows_a_translated_insert,
    the_report_reads_the_stored_boundary_without_writing,
};
pub(crate) use payload::{
    every_xclip_refusal_writes_nothing, insert_app, insert_transform, payload, rect,
    rect_on_off_and_delete_are_one_undo_step_each, rotation_z, stored_clip, tilt_out_of_plane,
    undo_depth, viewer_mode_is_refused_without_a_write, xclip_app, RefusalCase,
};
