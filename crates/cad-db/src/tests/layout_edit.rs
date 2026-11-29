//! Contract tests for the cad-db layout/paper-viewport write core
//! (`drawing::layout_edit`).
//!
//! A layout row is [`Layout`] plus an optional [`PlotSettingsRecord`]; these
//! tests pin the monotonic id allocation, the one-revision-per-call rule, the
//! name grammar shared with the app, the plot-settings cascade, the in-use
//! delete refusal and the exact `LayoutRow` round-trip through
//! [`DrawingDatabase::apply_layout_changes`].

#![allow(unused_imports, unused_macros)]
use super::*;

mod apply_layout_changes_round_trips_the_plot_row_ex;
mod plot_record;
pub(crate) use apply_layout_changes_round_trips_the_plot_row_ex::{
    apply_layout_changes_may_update_but_never_creates_layout_zero,
    apply_layout_changes_round_trips_the_plot_row_exactly,
    layout_patch_round_trips_viewport_layer_overrides_exactly,
    paper_viewport_starts_with_no_layer_overrides,
    set_plot_settings_refuses_unknown_layout_bad_paper_and_bad_scale,
    set_plot_settings_upserts_one_revision_and_round_trips_through_layout_changes,
};
pub(crate) use plot_record::{
    apply_layout_changes_creates_and_deletes_in_one_batch,
    apply_layout_changes_refuses_deleting_a_referenced_layout,
    apply_layout_changes_refuses_duplicate_final_names,
    create_layout_appends_a_monotonic_id_and_bumps_once, create_layout_never_reuses_a_deleted_id,
    create_layout_refuses_bad_and_duplicate_names,
    delete_layout_cascades_plot_settings_and_bumps_once,
    delete_layout_refuses_in_use_and_the_reserved_model_row, finite_viewport, in_use_db, layout_db,
    plot_record, rename_layout_refuses_duplicates_and_unknown_ids,
    rename_layout_trims_updates_and_keeps_the_plot_row, row, row_of,
    set_layout_viewports_refuses_non_finite_geometry,
    set_layout_viewports_stores_them_and_bumps_once,
};
