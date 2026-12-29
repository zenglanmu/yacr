use crate::table_entity::format::TableCellFormat;
use crate::table_entity::grid::{
    TableCell, TableCellMargins, TableColumn, TableDirection, TableGrid, TableGridError, TableRow,
};
use crate::table_entity::ops::{MergeRemapKind, TableGridOperation};
use cad_domain::TableCellState;
include!("ops_chunks/six_operations.rs");
include!("ops_chunks/inserting_inside.rs");
