//! `DRAWBOM`: a derived bill-of-materials table on the active drawing sheet.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::BlockDefinition;

mod bomtemplate_presets_save_apply_and_delete_a_colu;
mod column;
mod line;
pub(crate) use bomtemplate_presets_save_apply_and_delete_a_colu::bomtemplate_presets_save_apply_and_delete_a_column_format;
pub(crate) use column::{
    bomcolumn_adds_editable_description_and_material_columns,
    bomcolumn_refuses_reserved_duplicate_and_unknown_keys,
    bomderived_computes_qty_times_an_extra_column,
    bomrollup_refuses_sheets_without_sources_or_with_an_existing_table,
    bomrollup_sums_every_sheet_into_one_read_only_table, column, derived, preset, rollup,
};
pub(crate) use line::{
    bom_app, bomset_edits_quantity_and_part_and_delete_renumbers_rows,
    bomtemplate_rejects_unknown_slots_and_out_of_range_values,
    bomtemplate_renames_headers_and_resizes_columns_in_one_revision,
    drawbom_counts_block_components_and_writes_the_table_in_one_undo_step,
    drawbom_refuses_a_model_without_components, edit, execute, insert, line, paper_texts,
    text_positions,
};
