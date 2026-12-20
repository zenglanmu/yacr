//! `PAINT` / `MATERIALS` command contracts.
//!
//! The paint is a document-table write: one revision, one undo step, the entity
//! rows untouched. These tests pin the built-in/din-document resolution, the
//! named refusals, the report's read-only nature and the undo/redo round trip.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer};

mod app_with;
mod new_and_copy_commands;
mod renaming_a_material_keeps_its_assignments_and_is;
mod texture_key_edits_land_on_the_row;
pub(crate) use app_with::{
    a_block_reference_is_refused_instead_of_painting_nothing,
    a_document_material_wins_over_a_builtin_of_the_same_name,
    a_whole_mesh_and_a_face_of_the_same_mesh_is_refused_as_ambiguous,
    an_empty_selection_is_refused_and_a_face_on_a_line_is_not_paintable,
    an_unknown_material_name_is_refused_by_name, app_with, app_with_textures, edit_material, ent,
    face, line, list, materials, materials_reports_the_document_and_the_palette_without_writing,
    paint, painting_a_builtin_creates_the_row_and_assigns_the_selection,
    painting_a_face_on_a_line_is_refused_by_name,
    painting_a_face_the_mesh_does_not_have_is_named_and_writes_nothing,
    painting_a_mesh_face_assigns_only_that_face,
    painting_the_same_material_twice_is_refused_as_no_change, ref_of, refusal_text, revision,
    select, select_face, the_materials_report_counts_entity_and_face_paints, two_face_mesh,
    undo_and_redo_round_trip_the_material_document,
};
pub(crate) use new_and_copy_commands::{
    copy_material_accepts_a_builtin_palette_source,
    copy_material_copies_values_and_texture_without_assignments,
    matbrowseropen_and_mateditoropen_report_materials_without_writing,
    new_and_copy_refusals_are_named_and_write_nothing,
    new_material_at_the_table_cap_is_refused_by_name,
    new_material_creates_a_fresh_row_in_one_undo_step,
};
pub(crate) use renaming_a_material_keeps_its_assignments_and_is::{
    color_and_transparency_edits_change_the_row_and_share_assignments,
    deleting_a_material_drops_assignment_and_face_assignments,
    material_edit_refusals_are_named_and_write_nothing,
    renaming_a_material_keeps_its_assignments_and_is_one_undo_step,
};
pub(crate) use texture_key_edits_land_on_the_row::{
    a_document_texture_sets_the_row_texture_in_one_revision,
    an_unknown_texture_key_is_refused_without_writing,
    setting_the_same_texture_twice_is_refused_as_no_change,
};
