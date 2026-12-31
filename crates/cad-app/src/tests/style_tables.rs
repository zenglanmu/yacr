//! Contract tests for the post-import style-table commands (`STYLE`, `-STYLE`,
//! `DIMSTYLE`, `MLEADERSTYLE`) and `RENAME` over the writable tables.
//!
//! Every write is one revision and **one** undo step that restores the exact
//! before row; every refusal is a stable named reason that leaves the revision,
//! the tables and the history untouched.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DimStyle, DrawingDatabaseBuilder, EntityLineType,
    EntityRenderAttributes, Layer, LayerAttributes, LineType, LinetypePattern, MLeaderStyle, Style,
};
mod dimstyle;
mod dimstyle_a2;
mod dimstyle_a3;
mod dimstyle_text_format;

mod mleaderstyle_set_new_modify_delete_write_one_und;
mod rename_linetype_refusals_are_named_and_write_not;
mod text_attributes;
mod text_entity;
pub(crate) use mleaderstyle_set_new_modify_delete_write_one_und::{
    a_written_table_command_is_refused_in_viewer_mode, line_entity, linetype_app,
    linetype_references_resolve, mleaderstyle_set_new_modify_delete_write_one_undo_each, rename,
    rename_block_is_one_undo_step_and_undo_restores_the_name,
    rename_covers_every_writable_kind_and_refuses_unknown_names,
    rename_linetype_moves_the_row_cascades_and_is_one_undo_step,
};
pub(crate) use rename_linetype_refusals_are_named_and_write_not::rename_linetype_refusals_are_named_and_write_nothing;
pub(crate) use text_attributes::{
    a_refused_value_names_the_reason_and_writes_nothing,
    deleting_a_style_drops_its_extra_fields_and_undo_restores_them,
    restating_the_stored_value_is_a_no_op, style_new_from_a_base_copies_the_extra_fields,
    style_set_writes_every_extra_field_in_one_revision_and_undo_step,
    the_resource_key_fields_keep_their_meaning_beside_the_new_ones,
    use_big_font_toggles_the_stored_big_font_and_needs_one_to_turn_on,
};
pub(crate) use text_entity::{
    dimstyle_command, drawing, execute, mleader_command, revision, style_app, style_command,
    style_new_rename_delete_are_one_revision_and_one_undo_each,
    style_refusals_name_the_reason_and_change_nothing,
    style_rename_cascades_into_dim_and_leader_text_style_names,
    style_set_font_and_keys_write_one_row_at_a_time, style_table, text_entity, undo_depth,
};
