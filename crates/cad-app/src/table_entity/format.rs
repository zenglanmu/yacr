//! Re-export of the table cell format engine.
//!
//! The verbatim `data_type` / `unit_type` / `format_string` triple and its
//! conservative render subset now live in `cad-domain`
//! (`cad_domain::table_entity::cell_format`) so `TableCellGeometry` can carry a
//! cell's format as stored document data. This module keeps the historical
//! `crate::table_entity::format::*` paths working unchanged; every item is the
//! domain definition, never a second copy.

pub use cad_domain::{
    TableCellDataType, TableCellFormat, TableCellValue, TableFormatError, TableFormatReason,
    TableUnitType, FORMAT_CONFLICT_CODE,
};
