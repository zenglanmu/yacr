//! Extended batch read-only report contracts: `BCOUNT`, `COUNT`, `EDITTIME`,
//! `JULIAN`, `XLIST`.
//!
//! Every handler is a pure read: no transaction, no revision bump, no undo step
//! and no `ChangeSet`. `COUNT` may read the selection but never mutates it.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::selection::model_ref;
use std::sync::Arc;

use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Layout};

mod julian_reports_a_day_number_for_the_current_inst;
mod line;
pub(crate) use julian_reports_a_day_number_for_the_current_inst::{
    julian_reports_a_day_number_for_the_current_instant,
    time_names_every_untracked_field_and_reports_only_real_values,
    time_reports_the_stored_creation_and_update_instants,
    xlist_lists_block_definitions_and_declares_xdata_loss,
};
pub(crate) use line::{
    app_with_blocks, app_with_paper_and_nested, bcount_counts_only_selected_block_references,
    bcount_counts_paper_space_and_names_nested_references,
    bcount_groups_model_space_inserts_by_block_name, count_reads_the_selection_without_mutating_it,
    count_reports_model_space_when_the_selection_is_empty,
    edittime_reports_clock_and_names_the_untracked_sources,
    edittime_reports_the_stored_creation_and_update_instants, execute, insert, line, report,
    revision,
};
