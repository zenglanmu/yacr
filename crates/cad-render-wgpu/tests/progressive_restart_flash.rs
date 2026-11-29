//! **Regression fence: a progressive restart must never make already-drawn
//! geometry vanish.**
//!
//! Progressive rendering is always on for the native session. Before the fix,
//! [`Renderer::render`] restarting with `progressive_frame == None` cleared the
//! color target at cursor 0 and then drew only page 0. Two mutation paths dropped
//! the cached frame even though the resident geometry was unchanged or only the
//! suffix changed, so a hover (flag-row update) or an overlay-suffix commit made
//! the next presented frame show **page 0 alone** until the walk caught up — the
//! user-observed TCH flicker at 142,399 ordered batches.
//!
//! These tests pin the base/overlay architecture at the renderer boundary with a
//! 6-batch base whose page budget holds exactly one batch per page:
//!
//! * a **flag-row change** (hover/selection tint) restarts the base walk at
//!   cursor 0, loads the retained base colour and clears only depth, so every
//!   page's pixels survive the first frame and the tint is applied as the walk
//!   redraws (the overlay is recomposited on top every frame), and
//! * a **suffix-only overlay commit** changes only the transient overlay: the
//!   base target and the base walk are untouched, and the overlay is composited
//!   on top of the copied base on the very next frame.
//!
//! A GPU is required; without an adapter every test skips with a clear message
//! rather than pretending to pass. Run serially:
//!
//! ```text
//! cargo test -p cad-render-wgpu --test progressive_restart_flash --locked -- --test-threads=1
//! ```

#![allow(unused_imports, unused_macros)]
use cad_domain::{DocumentId, EntityId, InstancePath, Point3, SelectionRef};
use cad_render_wgpu::headless::{create_headless_gpu, HeadlessGpu, RgbaImage};
use cad_render_wgpu::{BackendPreference, Camera2d, RenderTarget, Renderer, FLAG_SELECTED};
use cad_scene::{RenderBatch, RenderTopology};

#[path = "progressive_restart_flash/progressive_restart_flash_batch_count.rs"]
mod progressive_restart_flash_batch_count;
#[path = "progressive_restart_flash/progressive_restart_flash_suffix_overlay_commit_recomposites_ove.rs"]
mod progressive_restart_flash_suffix_overlay_commit_recomposites_ove;
pub(crate) use progressive_restart_flash_batch_count::{
    assert_all_base_lines_drawn, assert_line_drawn, base_batches, camera_2d,
    flag_row_update_preserves_drawn_pages_and_redraws_the_tint, gpu, init, line_batch, line_luma,
    line_pixel, line_row, line_y, paged_renderer,
    retained_overlay_keeps_the_base_page_and_a_camera_change_still_redraws, settle, source,
    BACKGROUND_LUMA, BATCH_COUNT, FIRST_Y, LAST_ENTITY, OVERLAY_Y, STEP_Y, TARGET_SIZE,
};
pub(crate) use progressive_restart_flash_suffix_overlay_commit_recomposites_ove::{
    suffix_commit_does_not_clear_the_base_pixels_or_reset_the_walk,
    suffix_overlay_commit_recomposites_over_the_untouched_base_walk,
};
