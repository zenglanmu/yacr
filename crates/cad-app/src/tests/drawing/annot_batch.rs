//! Contract tests for the 2026-11-07 annotation/group batch:
//! `GROUP`/`-GROUP`, `UNGROUP`, `GROUPEDIT`, `QLEADER`, `LEADER`, `TEXTFIT`,
//! `HATCHSETBOUNDARY`, `HATCHSETORIGIN` and `XDLIST`.
//!
//! Pinned here:
//!
//! * the group table is document data: one revision, one undo step and no entity
//!   row changes per create/delete/rename/member edit;
//! * create/list/delete/duplicate/unknown, UNGROUP, every GROUPEDIT arm and the
//!   undo/redo round trip;
//! * QLEADER/LEADER create exactly one MULTILEADER in one undo step;
//! * TEXTFIT changes only the horizontal width factor under the declared estimate and
//!   refuses an empty selection, a non-text and a bad width;
//! * HATCHSETBOUNDARY rebuilds the loops in one transaction or refuses by name;
//! * HATCHSETORIGIN names the missing origin field and writes nothing;
//! * XDLIST reports `xdlist.not_retained` and never invents a record.

#![allow(unused_imports, unused_macros)]
use super::*;

mod group_line_a;
mod hatch_set_boundary_refuses_open_missing_and_non;
pub(crate) use group_line_a::{
    annot_app, annotation, ent, hatch, hatch_loops,
    hatch_set_boundary_rebuilds_loops_in_one_transaction, leader_count, leader_payload, p3,
    qleader_and_leader_create_one_multileader_in_one_undo_step, select, square_ring, text,
    textfit_changes_only_the_width_factor_under_the_estimate,
    textfit_refuses_bad_width_empty_selection_and_non_text, undo_depth, GROUP_CIRCLE, GROUP_HATCH,
    GROUP_LINE_A, GROUP_LINE_B, GROUP_OPEN, GROUP_RING, GROUP_TEXT,
};
pub(crate) use hatch_set_boundary_refuses_open_missing_and_non::{
    hatch_set_boundary_accepts_a_full_ellipse_as_the_one_loop,
    hatch_set_boundary_refuses_open_missing_and_non_planar_inputs,
    hatch_set_origin_needs_a_pattern_fill_and_writes_nothing,
    xdlist_reports_not_retained_and_never_invents_data,
};
