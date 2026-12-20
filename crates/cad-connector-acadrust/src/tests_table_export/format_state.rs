//! Cell data format and state through DXF: the format triple writes the
//! content-format codes (92/93/300) and the state byte writes the cell state
//! flags (90), and both read back on re-import.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::tests_multileader_fixtures::{export_one, import_bytes};

fn format_state_table() -> TableGeometry {
    let mut cell = cell("42");
    cell.format = TableCellFormat::new("Decimal Number", "Distance", "%lu2%pr2");
    cell.state = TableCellState::CONTENT_LOCKED
        .union(TableCellState::FORMAT_LOCKED)
        .union(TableCellState::LINKED);
    TableGeometry::new(TableParts {
        frame: TableFrame::default(),
        columns: vec![TableColumnGeometry {
            width: 4.0,
            name: "A".into(),
        }],
        rows: vec![TableRowGeometry {
            height: 3.0,
            cells: vec![cell],
        }],
        style_name: "Standard".into(),
        name: String::new(),
        description: String::new(),
    })
    .expect("fixture table")
}

#[test]
fn cell_format_and_state_round_trip_through_dxf() {
    let table = format_state_table();
    let (bytes, _report) = export_one(SemanticGeometry::Table(Box::new(table)));
    let document = acadrust::DxfReader::from_reader(Cursor::new(bytes.clone()))
        .expect("reader")
        .read()
        .expect("written DXF parses");
    let written = document
        .entities()
        .find_map(|entity| match entity {
            EntityType::Table(table) => Some(table.as_ref().clone()),
            _ => None,
        })
        .expect("one TABLE entity");
    let dxf_cell = written.rows[0].cells[0].clone();
    assert_eq!(dxf_cell.state.bits(), 0x15, "state flags are written");
    let content = dxf_cell.contents.first().expect("cell content");
    assert_eq!(content.format_value_data_type, 2, "Double");
    assert_eq!(content.format_value_unit_type, 1, "Distance");
    assert_eq!(content.value_format, "%lu2%pr2");

    let database = import_bytes(&bytes);
    let imported = imported_table(&database);
    let cell = imported.cell(0, 0).expect("re-imported cell");
    assert_eq!(
        cell.format,
        TableCellFormat::new("Decimal Number", "Distance", "%lu2%pr2")
    );
    assert_eq!(
        cell.state,
        TableCellState::CONTENT_LOCKED
            .union(TableCellState::FORMAT_LOCKED)
            .union(TableCellState::LINKED)
    );
}

#[test]
fn an_unformatted_unlocked_cell_writes_the_neutral_format_codes() {
    let cell = cell("plain");
    let table = TableGeometry::new(TableParts {
        frame: TableFrame::default(),
        columns: vec![TableColumnGeometry {
            width: 4.0,
            name: "A".into(),
        }],
        rows: vec![TableRowGeometry {
            height: 3.0,
            cells: vec![cell],
        }],
        style_name: "Standard".into(),
        name: String::new(),
        description: String::new(),
    })
    .expect("fixture table");
    let (bytes, _report) = export_one(SemanticGeometry::Table(Box::new(table)));
    let database = import_bytes(&bytes);
    let imported = imported_table(&database);
    let cell = imported.cell(0, 0).expect("re-imported cell");
    assert_eq!(cell.format, TableCellFormat::general());
    assert_eq!(cell.state, TableCellState::NONE);
}
