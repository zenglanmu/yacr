//! TABLE export contract tests.
//!
//! A first-class `SemanticGeometry::Table` is written as a real `ACAD_TABLE`
//! entity from the domain grid (never from its derived display), and re-import
//! preserves the rows/columns, cell text and merge spans. The report names the
//! aspects that are deliberately not representable.

#![allow(unused_imports, unused_macros)]
use std::io::Cursor;

use acadrust::{DxfReader, EntityType};

use super::*;
use crate::tests_multileader_fixtures::{db_with_block, export_db, export_one, import_bytes};

mod cell;
mod format_state;
mod styled_table;
pub(crate) use cell::{
    a_block_embedded_table_is_exported_at_its_placed_frame,
    a_non_standard_table_style_name_round_trips_through_the_style_object,
    a_tilted_block_placement_drops_the_table_without_writing_it, cell,
    cell_text_height_and_style_survive_export_and_reimport,
    every_distinct_cell_style_in_one_row_is_registered,
    exported_merged_table_passes_write_validation_after_reimport, imported_table,
    rotate_and_translate, source_table, table_exports_as_an_acadtable_entity_with_cells_and_merges,
};
pub(crate) use styled_table::{
    a_cell_alignment_survives_export_and_reimport,
    a_cell_text_rotation_survives_export_and_reimport,
    a_cell_without_an_appearance_writes_the_neutral_values_and_names_the_gaps, single_cell_table,
    styled_table, the_table_style_object_round_trips_through_dxf,
    the_title_and_header_row_value_sets_round_trip_through_the_style_object,
};
