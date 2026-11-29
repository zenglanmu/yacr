//! Contract tests for the page-setup / `MVIEW` writes added on top of the
//! layout table: typed `PAGESETUP`, `PSETUPIN` and the `MVIEW` viewport append.
//!
//! Each write is exactly one revision, one `ChangeSet` and one undo step; undo
//! restores the previous plot row/viewport list exactly and redo re-applies it.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DrawingDatabaseBuilder, Layer, Layout, PlotRotation};

mod doc;
mod layvpi_targeted_form_freezes_only_the_named_view;
mod mview_appends_a_four_corner_viewport_and_one_und;
pub(crate) use doc::{
    codes, command, drawing, fixture, layout_payload,
    pagesetup_dash_alias_writes_the_same_record_and_refuses_invalid_input,
    pagesetup_payload_writes_one_revision_and_undo_restores_the_previous_row, plot_settings, point,
    psetupin_copies_a_stored_record_and_refuses_a_source_without_one, redo, refusal, revision,
    undo, DOC,
};
pub(crate) use layvpi_targeted_form_freezes_only_the_named_view::layvpi_targeted_form_freezes_only_the_named_viewport;
pub(crate) use mview_appends_a_four_corner_viewport_and_one_und::{
    mview, mview_appends_a_four_corner_viewport_and_one_undo_step,
    mview_appends_a_polygonal_viewport_in_one_undo_step, mview_refuses_degenerate_polygons_by_name,
    p3, switch_to_sheet, viewports, vpclip_polygon_refuses_bad_boundaries_by_name,
    vpclip_polygon_replaces_the_clip_after_a_mview_and_round_trips,
    vpclip_refuses_a_three_point_boundary_on_a_translation_free_viewport,
};
