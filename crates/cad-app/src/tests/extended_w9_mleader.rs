//! 2026-11-12 contracts for the five former named refusals:
//! `MLEDIT`/`-MLEDIT`, `MLEADERALIGN`, `MLEADEREDIT`, `MLEADERCOLLECT` and
//! `TOLERANCE`.
//!
//! A real edit must create/rewrite exactly the declared entities and commit
//! exactly one transaction / one undo step. A refusal must write nothing, bump
//! no revision and record no history.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};

mod align_payload;
mod p3;
mod tolerance_creates_a_frame_with_dividers_and_cell;
pub(crate) use align_payload::{
    align_payload, edit_payload, mleaderalign_centers_and_spaces_the_texts_top_to_bottom,
    mleaderalign_left_aligns_the_texts_and_keeps_the_arrows,
    mleaderalign_refuses_a_single_leader_and_a_non_mleader_selection,
    mleadercollect_merges_two_leaders_into_one_annotation,
    mleadercollect_refuses_a_single_selection, mleaderedit_adds_a_leader_line_at_the_typed_arrow,
    mleaderedit_may_empty_a_root_but_never_the_leader,
    mleaderedit_removes_one_line_and_refuses_to_empty_a_root, tolerance_payload, two_root_leader,
};
pub(crate) use p3::{
    app_with, approx, execute, has_segment, leader, leader_of, line,
    mledit_break_refuses_non_parallel_lines_and_a_band_outside_them,
    mledit_break_removes_the_band_from_two_parallel_lines, mledit_cleanup_refuses_parallel_lines,
    mledit_close_is_a_named_no_op_when_the_lines_already_meet,
    mledit_close_trims_and_extends_two_lines_to_their_intersection,
    mledit_open_splits_both_lines_at_the_crossing, mledit_payload,
    mledit_refuses_a_selection_that_is_not_exactly_two_lines,
    mledit_refuses_a_stored_acdbmline_compound, model_entities, p3, revision, segment, select,
    undo_depth,
};
pub(crate) use tolerance_creates_a_frame_with_dividers_and_cell::{
    tolerance_creates_a_frame_with_dividers_and_cell_texts,
    tolerance_refuses_empty_or_invalid_frame_text,
};
