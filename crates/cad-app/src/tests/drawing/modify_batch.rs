//! Batch-edit contracts added by the R1-A audit: `MPEDIT` conversion and
//! batch options, the `MOCORO` chain, and `CHAMFER`'s angle method / No-Trim.
//!
//! They live in their own module so no test file exceeds the 1000-line ceiling;
//! the shared fixtures (`p3`, `point`, `ref_of`, `execute`, `revision`) come from
//! the parent drawing test module.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};

mod ent;
mod mpedit_ltype_gen_and_heterogeneous_width_keep_th;
pub(crate) use ent::{
    build, closed_square, ent, geometry, line,
    mpedit_applies_close_open_reverse_to_every_selection_in_one_undo_step,
    mpedit_convert_turns_lines_and_arcs_into_polylines_in_one_transaction,
    mpedit_delegates_pedit_planners_and_keeps_their_selection_rules, mpedit_payload,
    mpedit_width_writes_the_uniform_width_to_every_selection_in_one_undo_step,
    mpedit_without_convert_skips_non_polylines_and_writes_nothing, open_polyline, pedit_edit,
    select, set_number, undo_depth,
};
pub(crate) use mpedit_ltype_gen_and_heterogeneous_width_keep_th::{
    chamfer_angle_zero_is_a_named_refusal_and_trim_off_creates_only_the_join,
    mocoro_chain_writes_one_undo_step_per_operation_and_undo_restores_it,
    mocoro_refuses_bad_numbers_and_an_empty_selection_before_writing,
    mpedit_ltype_gen_and_heterogeneous_width_keep_the_shared_pedit_refusals,
};
