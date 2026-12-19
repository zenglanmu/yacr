//! Contract tests for the post-import style-table writes (`drawing::style_edit`).
//!
//! The three tables share one batch: a name is trimmed and validated, names are
//! unique case-insensitively **inside** a table, a delete is refused while a row
//! (entity or another style) references it, and the whole batch is one revision.
//! The cascade case — renaming a text style and retargeting `DIMTXSTY` in the
//! same call — is the reason the batch exists.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::dim_style::DimStyle;
use crate::mleader_style::MLeaderStyle;
use crate::Style;

mod attributes;
mod empty_and_illegal_names_are_refused_before_any_m;
mod style;
pub(crate) use empty_and_illegal_names_are_refused_before_any_m::{
    a_referenced_text_style_cannot_be_deleted,
    both_standard_rows_are_undeletable_and_names_resolve_by_index,
    duplicate_keys_and_delete_of_a_missing_row_are_refused,
    empty_and_illegal_names_are_refused_before_any_mutation,
    renaming_a_text_style_retargets_dim_and_leader_names_in_one_revision,
};
pub(crate) use style::{
    an_empty_batch_leaves_the_revision_alone, create_rename_and_delete_commit_one_revision_each,
    dim_style_create_modify_and_re_spelling_commit_one_revision_each, dim_style_in_use_db,
    dim_style_rename_and_delete_refuse_while_a_dimension_names_the_row, dimension_entity,
    dimension_snapshot, names_are_unique_per_table_but_may_repeat_across_tables, style, table_db,
    text_entity, the_single_dim_style_api_delegates_to_the_batch,
};
