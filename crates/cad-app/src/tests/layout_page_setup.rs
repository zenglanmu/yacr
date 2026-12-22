//! Contract tests for the page-setup / `MVIEW` writes added on top of the
//! layout table: typed `PAGESETUP`, `PSETUPIN` and the `MVIEW` viewport append.
//!
//! Each write is exactly one revision, one `ChangeSet` and one undo step; undo
//! restores the previous plot row/viewport list exactly and redo re-applies it.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DrawingDatabaseBuilder, Layer, Layout, PlotRotation};

mod binding;
mod doc;
mod layvpi_targeted_form_freezes_only_the_named_view;
mod library;
mod mview_appends_a_four_corner_viewport_and_one_und;
mod viewport_state_and_object_clip;
mod vplayer_overrides;
pub(crate) use binding::{
    a_typed_pagesetup_clears_the_binding_and_save_does_not_propagate,
    named_library_save_apply_modify_preserve_plot_area_and_margins,
    pagesetup_apply_copies_the_library_row_and_binds_the_layout,
    pagesetup_apply_refuses_unknown_name_and_layout_without_writes,
    pagesetup_delete_refuses_a_bound_setup_and_deletes_an_unbound_one,
    pagesetup_modify_refuses_unknown_name_and_bad_numbers_without_writes,
    pagesetup_modify_updates_the_named_row_and_every_bound_layout_in_one_undo_step,
    pagesetup_rename_updates_bound_layouts_and_refuses_duplicates,
};
pub(crate) use doc::{
    codes, command, drawing, fixture, layout_payload,
    pagesetup_area_overrides_plot_type_and_preserves_margins_through_undo,
    pagesetup_dash_alias_writes_the_same_record_and_refuses_invalid_input,
    pagesetup_new_record_defaults_to_layout_then_keeps_the_written_area,
    pagesetup_payload_writes_one_revision_and_undo_restores_the_previous_row, plot_settings, point,
    psetupin_copies_a_stored_record_and_refuses_a_source_without_one, redo, refusal, revision,
    undo, DOC,
};
pub(crate) use layvpi_targeted_form_freezes_only_the_named_view::layvpi_targeted_form_freezes_only_the_named_viewport;
pub(crate) use library::{
    pagesetup_library_refuses_an_unknown_layout_and_a_bad_name,
    pagesetup_library_renames_in_place_and_removes_entries,
    pagesetup_library_save_captures_the_layout_record_without_touching_it,
    pagesetup_library_save_from_a_layout_without_a_record_captures_the_default_page,
    pagesetup_library_save_overwrites_by_name_and_moves_to_newest,
};
pub(crate) use mview_appends_a_four_corner_viewport_and_one_und::{
    mview, mview_appends_a_four_corner_viewport_and_one_undo_step,
    mview_appends_a_polygonal_viewport_in_one_undo_step, mview_refuses_degenerate_polygons_by_name,
    p3, switch_to_sheet, viewports, vpclip_polygon_refuses_bad_boundaries_by_name,
    vpclip_polygon_replaces_the_clip_after_a_mview_and_round_trips,
    vpclip_refuses_a_three_point_boundary_on_a_translation_free_viewport,
};
