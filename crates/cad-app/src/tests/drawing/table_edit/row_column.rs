//! `TABLEDIT INSERTROW ABOVE|BELOW`, `DELETEROW`, `INSERTCOL LEFT|RIGHT` and
//! `DELETECOL` contracts: the current `tableCell` anchors one pure grid
//! operator, the whole table definition is rewritten in one transaction / one
//! undo step, existing cell style/text and the table style snapshot survive,
//! merge spans follow the pure rule table, and every refusal writes nothing.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::app_drawing::table_payload::{
    TableCellAddress, TableCellBorderCommand, TableColorValue, TableLineweightValue,
    TableMarginValue, TablePayload, TableStyleCommand,
};
use crate::table_cell::TableCellSelection;
use crate::table_entity::TableGridOperation;
include!("insert_row.rs");
include!("row_column_refusals.rs");
