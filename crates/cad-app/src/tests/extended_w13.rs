//! Wave 13 contracts: page-setup/conversion reports and named refusals.
//!
//! Bare `PAGESETUP`/`-PAGESETUP` report stored `PLOTSETTINGS` records and
//! `CONVERTPOLY` reports the single polyline representation; both write nothing.
//! `PSETUPIN`/`-PSETUPIN` and the typed `PAGESETUP` form are writes covered by
//! `layout_page_setup`. The rest are stable named refusals.

#![allow(unused_imports, unused_macros)]
use super::*;

mod alignspace_and_vpsync_refuse_a_viewer_session;
mod revision;
pub(crate) use alignspace_and_vpsync_refuse_a_viewer_session::{
    alignspace_and_vpsync_refuse_a_viewer_session,
    vpsync_copies_an_explicit_master_and_refuses_a_bad_index_without_writing,
    vpsync_copies_the_master_alignment_in_one_undo_step,
    vpsync_refuses_a_single_viewport_and_a_non_uniform_master,
};
pub(crate) use revision::{
    alignspace_pans_and_zooms_the_first_viewport_in_one_undo_step,
    alignspace_refuses_bad_input_before_it_writes, alignspace_reports_a_rotation_it_cannot_apply,
    convertpoly_reports_the_single_representation,
    every_wave13_refusal_answers_with_its_exact_stable_reason, execute, extended, layout_fixture,
    pagesetup_reports_stored_records_without_writing, paper_rect, refusal_text, revision,
    stored_viewports, switch_to_sheet, viewport, wave13_conversion_report_is_viewer_legal,
    REFUSALS,
};
