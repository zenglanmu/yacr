//! Contract tests for the `LAYOUTWIZARD` create path.
//!
//! Split out of `layout_commands` so that module stays inside the 1000-line
//! code gate. `LAYOUTWIZARD` is the one layout command that creates the layout
//! row, its authored page setup and its bounded viewport arrangement in a
//! **single** revision and undo step, so the tests here pin that atomicity and
//! the two declared boundaries: an arrangement outside the typed set is refused
//! by name, and the printer/plot-device/plot-style/title-block steps are
//! reported as unavailable instead of being applied or silently dropped.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DrawingDatabaseBuilder, Layer, Layout, PaperViewport};

mod doc;
mod layoutwizard_reports_the_plot_device_and_title_b;
pub(crate) use doc::{
    a4, codes, command, drawing, fixture, layout_payload,
    layoutwizard_arrangements_map_to_their_vports_grids,
    layoutwizard_creates_the_layout_and_applies_the_paper_setup,
    layoutwizard_creates_the_requested_arrangement_on_the_authored_sheet,
    layoutwizard_refuses_an_unknown_arrangement_by_name_and_writes_nothing,
    layoutwizard_undo_removes_the_layout_and_its_viewports_and_redo_restores_them, plot_settings,
    point, redo, refusal, revision, undo, undo_depth, viewport, wizard, DOC,
};
pub(crate) use layoutwizard_reports_the_plot_device_and_title_b::{
    layoutwizard_reports_the_plot_device_and_title_block_steps_as_unavailable,
    layoutwizard_reports_the_plot_style_step_as_unavailable,
};
