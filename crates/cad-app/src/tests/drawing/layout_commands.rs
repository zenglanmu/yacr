//! The graduated Wave 2 **paper-space write** contracts:
//! `VPLAYER`, `MVSETUP`, `PSBSCALE`, `PSTSCALE` and the real `VPMAX`/`VPMIN`
//! editing state.
//!
//! Every write is exactly one revision, one `ChangeSet` and one undo step, and
//! every refusal happens before the transaction opens (revision, undo depth and
//! the stored rows are unchanged). The per-viewport layer state is asserted to
//! be **per viewport** and never the global layer table; `VPMAX`/`VPMIN` are
//! asserted to be session-only and to restore the camera bit-for-bit.
//!
//! This module lives beside `tests/drawing/` for grouping but is declared from
//! `tests/extended_refusals.rs` (the batch that used to own these names) so the
//! 1000-line `tests/layout_commands.rs` does not have to grow.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Layout, PaperViewport,
    Scale,
};

mod layout_commands_doc;
mod layout_commands_mvsetup_creates_a_scaled_grid_and_undo_restores;
mod layout_commands_vpmax_enters_a_real_maximized_state_and_vpmin_re;
pub(crate) use layout_commands_doc::{
    codes, command, drawing, empty_fixture, entity, fixture, frozen, insert_geometry,
    plot_settings, point, redo, refusal, revision, select, text_geometry, tokens, undo, undo_depth,
    viewport, viewports, vplayer, vplayer_explicit_index_targets_exactly_one_viewport,
    vplayer_freezes_one_viewport_and_round_trips_through_undo_redo,
    vplayer_numeric_layer_name_is_a_layer_and_not_an_index, vplayer_refusals_write_nothing,
    vplayer_report_is_read_only_and_viewer_legal,
    vplayer_thaw_removes_the_override_and_the_repeat_is_a_named_no_op, DOC,
};
pub(crate) use layout_commands_mvsetup_creates_a_scaled_grid_and_undo_restores::{
    camera, mvsetup_applies_a_ratio_scale_and_refuses_outside_paper_space,
    mvsetup_creates_a_scaled_grid_and_undo_restores_the_previous_viewports,
    psbscale_refusals_write_nothing, psbscale_scales_a_paper_block_by_the_viewport_factor,
    psbscale_with_a_one_to_one_viewport_is_a_named_no_op, pstscale_refusals_write_nothing,
    pstscale_scales_paper_text_heights_by_the_viewport_factor, view_state,
};
pub(crate) use layout_commands_vpmax_enters_a_real_maximized_state_and_vpmin_re::{
    vpmax_and_vpmin_refusals_leave_the_state_untouched,
    vpmax_enters_a_real_maximized_state_and_vpmin_restores_the_camera_exactly,
    vpmax_restores_the_space_a_paper_viewport_was_maximized_from,
    vpmax_while_another_layout_viewport_is_maximized_is_refused,
    vpmin_refuses_by_name_when_the_restore_snapshot_was_deleted,
};
