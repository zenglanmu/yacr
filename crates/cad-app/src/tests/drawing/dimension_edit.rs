//! Contract tests for the 2026-11-07 dimension-editing batch:
//! `DIMSTYLE`/`-DIMSTYLE`, `DIMTEDIT`, `DIMEDIT`, `DIMOVERRIDE`, `DIMREGEN`,
//! `DIMDISASSOCIATE`, `QDIM`, `DIMJOGLINE` and `DIMBREAK`.
//!
//! Pinned here:
//!
//! * the read-only reports and no-op diagnostics write nothing;
//! * `DIMTEDIT`/`DIMEDIT`/`DIMOVERRIDE` change the entity, not the DIMSTYLE
//!   table, and record exactly one transaction / one undo step per run;
//! * every refusal is named, changes nothing and records no history;
//! * `QDIM` creates aligned dimensions from LINEs in one transaction and refuses
//!   arcs/circles/points by name;
//! * `DIMJOGLINE`/`DIMBREAK` are capability refusals that never touch the
//!   dimension;
//! * Viewer mode refuses the four work-only edits.

#![allow(unused_imports, unused_macros)]
use super::*;

mod dim_a;
mod dimedit_sets_and_drops_the_text_override_in_one;
mod dimtedit_moves_justifies_homes_and_angles_text_i;
pub(crate) use dim_a::{
    approx, dimension_edit_app, dimstyle_reports_are_read_only_and_set_is_a_session_write,
    edit_payload, ent, p3, picture_angular, select, standard_style, stored, style_payload,
    synthesized, text_edit_payload, undo_depth, ARC, CIRCLE, DIMROTATED_ID, DIM_A, DIM_ANGULAR,
    DIM_ANGULAR_PICTURE, DIM_B, DIM_ORDINATE, DIM_RADIAL, LINE_A, LINE_B, POINT,
};
pub(crate) use dimedit_sets_and_drops_the_text_override_in_one::{
    dimedit_homes_rotates_and_refuses_oblique_by_name,
    dimedit_sets_and_drops_the_text_override_in_one_undo_each,
};
pub(crate) use dimtedit_moves_justifies_homes_and_angles_text_i::{
    dimtedit_justifies_glyph_alignment_and_undo_redo_restore_it,
    dimtedit_justifies_radius_aligned_angular_and_ordinate_along_their_dimension_lines,
    dimtedit_moves_justifies_homes_and_angles_text_in_one_undo_each,
    dimtedit_refuses_oblique_and_a_picture_arc_by_name,
    dimtedit_refuses_the_wrong_selection_count_and_non_dimensions,
};
