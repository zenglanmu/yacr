//! Capture-candidate tint contracts (TRIM/EXTEND).
//!
//! While an entity-pick step is pending the drawing tool owns the pointer, so
//! idle hover is suppressed. The entity under the cursor is published on
//! `DrawPreview::candidate`, and the host feeds it through the existing
//! `OverlayInputs::hovered` / `FLAG_HOVERED` channel. These tests drive the real
//! host request path (no UI, no GPU) against a controlled drawing.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_app::{AppMode, DrawPreview};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Layout, PaperViewport};
use cad_domain::{
    Completeness, DatabaseId, EntityId, LayerId, LayoutId, ObjectId, Revision, SemanticGeometry,
    Transform3,
};

mod a_candidate_only_tint_is_flags_only_while_the_pr;
mod install_trim_fixture;
pub(crate) use a_candidate_only_tint_is_flags_only_while_the_pr::{
    a_candidate_only_tint_is_flags_only_while_the_preview_cursor_is_visual,
    a_mid_capture_edit_that_keeps_the_candidate_refreshes_the_tint,
    a_mid_capture_erase_drops_the_tinted_candidate_without_a_highlight_unresolved,
    erasing_a_picked_entity_mid_capture_drops_its_tint_and_confirm_refuses,
    the_committed_picks_and_the_pending_candidate_are_tinted_together,
};
pub(crate) use install_trim_fixture::{
    a_pointer_leave_clears_the_capture_candidate_but_preserves_the_capture,
    a_space_mode_or_document_change_clears_the_candidate_tint, begin_trim,
    cancel_and_confirm_both_clear_the_candidate_tint,
    candidate_follows_the_second_step_after_the_first_pick, capture_world, entity_ref,
    fixture_entity, has_unresolved_highlight,
    idle_hover_stays_suppressed_and_leaves_no_tint_after_the_capture_ends, install_trim_fixture,
    line, move_cursor, preview_candidate,
    trim_capture_tints_the_candidate_and_clears_over_empty_space, trim_core,
};
