//! Table cell data format and cell locking command contracts:
//! `TABLEDIT FORMAT … DATATYPE/UNIT/FMT`, `TABLEDIT LOCK|UNLOCK`,
//! `MATCHCELL`'s format copy/lock rule and the row/column operators' preserved
//! format/state.

#![allow(unused_imports, unused_macros)]
use super::table_ops::{address, assert_no_write, create_table, stored_table_of, undo_depth};
use super::*;

use cad_domain::{
    TableCellAlignment, TableCellDataType, TableCellFormat, TableCellState, TableGeometry,
    TableUnitType,
};

use crate::app_drawing::table_payload::{
    TableCellAddress, TableCellLockScope, TableDataFormatCommand, TablePayload,
};
use crate::command_payload::TableEditCommand;
use crate::table_cell::TableCellSelection;
use crate::table_entity::TableGridOperation;
include!("tabledit_format.rs");
include!("tabledit_format_renders.rs");
