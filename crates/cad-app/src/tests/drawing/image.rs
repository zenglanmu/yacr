//! `IMAGE` / `-IMAGE` / `IMAGEATTACH` / `IMAGECLIP` contract tests.
//!
//! `IMAGEADJUST` lives in the sibling `image_adjust` module (file-size gate).
//!
//! The report is read-only (no transaction, revision, history or `ChangeSet`) and
//! Viewer-legal; attach inserts one real `SemanticGeometry::Image` through the
//! shared create funnel; clip rewrites one selected image's pixel-space clip in
//! one transaction / one undo step. Every refusal is checked to leave the
//! revision and undo stack untouched.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DrawingDatabaseBuilder, Layer, Layout};
use cad_history::History;

use crate::command_payload::{ImageAttachCommand, ImageClipCommand};

mod an_image_survives_move_with_its_non_geometric_st;
mod imageclip_refusals_write_nothing;
mod undo_depth;
pub(crate) use an_image_survives_move_with_its_non_geometric_st::an_image_survives_move_with_its_non_geometric_state_intact;
pub(crate) use imageclip_refusals_write_nothing::{
    empty_image_report_is_a_successful_image_none,
    image_report_counts_images_inside_block_definitions,
    image_report_lists_model_and_paper_images_and_writes_nothing, imageclip_refusals_write_nothing,
};
pub(crate) use undo_depth::{
    attach_default, attach_payload, clip_payload, image_app, image_geometry,
    imageattach_builds_the_exact_image_entity_in_one_undo_step, imageattach_refusals_write_nothing,
    imageclip_off_clears_the_clip_and_an_identical_clip_is_unchanged,
    imageclip_sets_a_two_vertex_pixel_space_clip_in_one_undo_step, stored_image, undo_depth,
};
