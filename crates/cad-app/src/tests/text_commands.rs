//! The three selection-based text commands (2026-11-07):
//! `TORIENT` (Most Readable / absolute), `TCASE` (five modes with MTEXT escape
//! preservation) and `TXT2MTXT` (top-down/left-right join into one `AcDbMText`).
//!
//! The common contract is pinned here: only the documented field changes, every
//! refusal writes nothing (no revision bump, no undo entry), a no-change outcome
//! reports `*.unchanged` and opens no transaction, and a real change is exactly
//! one transaction / one undo step.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::TextCaseMode;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};

// `TEXTFIT` (annotation batch) verification, split out so this file stays inside
// the code-size limit.
mod p3;
mod textfit;
mod torient_reports_non_text_targets_but_still_rewri;
mod txt2mtxt_keeps_a_first_source_wrap_width;
pub(crate) use p3::{
    app_with, assert_invalid, assert_unsupported, build, entity, execute, line_entity,
    most_readable_folds_every_quadrant_into_the_upright_half_open_range, near, p3, ref_of,
    revision, rotation_of, select, text_entity, text_of,
    torient_absolute_angle_sets_that_rotation_without_moving_the_text,
    torient_most_readable_changes_only_rotation_and_is_one_undo_step,
    torient_reverse_adds_180_degrees_and_undo_restores_the_original,
    torient_skip_report_names_the_entity_kind_and_is_stable, undo_depth,
};
pub(crate) use torient_reports_non_text_targets_but_still_rewri::{
    tcase_applies_all_five_modes_and_undo_restores_the_string, tcase_bare_defaults_to_title,
    tcase_preserves_every_mtext_escape_sequence_verbatim, tcase_refuses_an_empty_selection,
    tcase_reports_non_text_targets_and_never_partially_claims_them,
    tcase_without_a_change_is_unchanged_and_opens_no_transaction,
    the_pure_case_transformer_handles_grouping_toggles_and_punctuation,
    torient_refuses_an_empty_selection_and_viewer_mode,
    torient_reports_non_text_targets_but_still_rewrites_the_text,
    torient_with_only_non_text_or_upright_text_is_unchanged_and_writes_nothing,
    txt2mtxt_sorts_top_down_then_left_right_and_joins_raw_strings,
};
pub(crate) use txt2mtxt_keeps_a_first_source_wrap_width::{
    txt2mtxt_keeps_a_first_source_wrap_width, txt2mtxt_refuses_a_viewer_session,
    txt2mtxt_refuses_the_whole_selection_for_every_unsupported_target,
};
