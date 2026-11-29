//! `CVPORT` and the three commands that target it (`LAYVPI`, `VPSCALE`,
//! `VPCLIP`).
//!
//! Split out of `layout_commands.rs` so that file stays inside the code-size
//! gate. The contract is in `crate::command_id::extras` (the marker) and
//! `crate::command_id::layout` (the three consumers):
//!
//! * the marker is **session state only** (no database write, revision,
//!   history entry or undo step), **per layout**, and **one-based** on the
//!   command line while the stored index is zero-based;
//! * a layout with no viewport has no current viewport (`cvport.no_viewports`);
//! * `LAYVPI` (no index) freezes everywhere **except** the current viewport;
//! * `VPSCALE` / `VPCLIP` (no index) target the current viewport;
//! * an explicit payload index always wins over the marker.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DrawingDatabaseBuilder, Layer, Layout, PaperViewport, Scale};

mod doc;
mod vpscale_targets_the_current_viewport_then_an_exp;
pub(crate) use doc::{
    a_stale_cvport_marker_refuses_instead_of_clamping, codes, command, create_viewports, cvport,
    cvport_defaults_to_one_reports_and_sets_a_position_without_writing,
    cvport_is_per_layout_and_survives_a_layout_switch,
    cvport_refuses_out_of_range_model_space_and_a_layout_without_viewports, cvport_report, drawing,
    fixture, layout_payload, layvpi_without_an_index_excludes_the_current_viewport, point, redo,
    refusal, revision, standard_fixture, switch_to, undo, undo_available, undo_depth, viewport,
    viewport_override, DOC,
};
pub(crate) use vpscale_targets_the_current_viewport_then_an_exp::{
    layvpi_command, layvpi_refusals_and_the_unchanged_case_write_nothing,
    layvpi_without_an_index_excludes_the_current_viewport_and_round_trips,
    vpclip_targets_the_current_viewport_and_an_explicit_index_wins,
    vpscale_targets_the_current_viewport_then_an_explicit_index,
};
