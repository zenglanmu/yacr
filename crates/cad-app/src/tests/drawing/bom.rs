//! `DRAWBOM`: a derived bill-of-materials table on the active drawing sheet.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::BlockDefinition;

mod bomtemplate_presets_save_apply_and_delete_a_colu;
mod clear_renumber;
mod column;
mod insert_copy_move_sort;
mod line;
pub(crate) use bomtemplate_presets_save_apply_and_delete_a_colu::bomtemplate_presets_save_apply_and_delete_a_column_format;
pub(crate) use clear_renumber::{
    bomclear_and_bomrenumber_refuse_missing_sheet_and_rollup,
    bomclear_removes_the_paper_rows_and_the_session_table,
    bomrenumber_is_unchanged_on_an_already_sequential_table,
    bomrenumber_rewrites_non_sequential_items_and_rebuilds_the_table,
};
pub(crate) use column::{
    bomcolumn_adds_editable_description_and_material_columns,
    bomcolumn_refuses_reserved_duplicate_and_unknown_keys,
    bomderived_computes_qty_times_an_extra_column,
    bomrollup_refuses_sheets_without_sources_or_with_an_existing_table,
    bomrollup_sums_every_sheet_into_one_read_only_table,
    bomset_extra_column_values_trim_clear_and_refuse_invalid_text, column, derived, preset, rollup,
};
pub(crate) use insert_copy_move_sort::{
    bomcopy_duplicates_values_and_rejects_an_unknown_item,
    bominsert_appends_with_the_next_item_and_default_or_explicit_quantity,
    bommove_swaps_and_renumbers_and_the_edges_are_unchanged,
    bomsort_orders_by_part_case_insensitively_and_by_quantity_descending,
    the_five_new_row_commands_refuse_model_missing_and_rollup,
};
pub(crate) use line::{
    bom_app, bomset_edits_quantity_and_part_and_delete_renumbers_rows,
    bomtemplate_rejects_unknown_slots_and_out_of_range_values,
    bomtemplate_renames_headers_and_resizes_columns_in_one_revision,
    drawbom_counts_block_components_and_writes_the_table_in_one_undo_step,
    drawbom_refuses_a_model_without_components, edit, execute, insert, line, paper_texts,
    text_positions,
};
