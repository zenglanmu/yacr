//! Minor-65 `cad:Table` cell `format` / `state` codec.
//!
//! Both keys are sparse: a default cell (`General` / `Unitless` / empty and
//! state 0) omits them so an ordinary table keeps its exact pre-65 payload. A
//! non-default triple or a non-zero state byte writes the key and round-trips;
//! the decoder is strict about present values and tolerates an absent (or null)
//! key as the default.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::{
    SemanticGeometry, StyleId, TableBorder, TableCellAlignment, TableCellBorders, TableCellFormat,
    TableCellGeometry, TableCellState, TableColumnGeometry, TableFrame, TableGeometry, TableParts,
    TableRowGeometry,
};

fn cell() -> TableCellGeometry {
    TableCellGeometry {
        text: "42".to_string(),
        text_height: 2.5,
        style_name: "Standard".to_string(),
        style: StyleId(0),
        font: None,
        alignment: TableCellAlignment::DEFAULT,
        rotation: 0.0,
        merge_width: 1,
        merge_height: 1,
        borders: TableCellBorders {
            top: TableBorder::VISIBLE,
            right: TableBorder::VISIBLE,
            bottom: TableBorder::VISIBLE,
            left: TableBorder::VISIBLE,
        },
        text_color: None,
        fill_color: None,
        format: TableCellFormat::default(),
        state: TableCellState::NONE,
    }
}

fn table_with(cell: TableCellGeometry) -> TableGeometry {
    TableGeometry::new(TableParts {
        frame: TableFrame::default(),
        columns: vec![TableColumnGeometry {
            width: 4.0,
            name: "A".to_string(),
        }],
        rows: vec![TableRowGeometry {
            height: 3.0,
            cells: vec![cell],
        }],
        style_name: "Standard".to_string(),
        name: String::new(),
        description: String::new(),
    })
    .expect("fixture table")
}

fn encoded(table: TableGeometry) -> Value {
    encode(&SemanticGeometry::Table(Box::new(table)))
}

fn decoded(value: &Value) -> Result<SemanticGeometry, super::super::PayloadError> {
    decode(value)
}

fn decoded_cell(value: &Value) -> TableCellGeometry {
    match decoded(value).expect("decodes") {
        SemanticGeometry::Table(table) => table.cell(0, 0).cloned().expect("cell"),
        _ => panic!("a table"),
    }
}

#[test]
fn a_default_cell_omits_format_and_state_so_the_payload_is_pre_65() {
    let value = encoded(table_with(cell()));
    let cell = &value["rows"][0]["cells"][0];
    assert!(
        cell.get("format").is_none(),
        "default format must not be written: {cell}"
    );
    assert!(
        cell.get("state").is_none(),
        "zero state must not be written: {cell}"
    );
    assert_keys_match("cad:Table", &value);
}

#[test]
fn a_non_default_cell_writes_and_round_trips_format_and_state() {
    let mut fixture = cell();
    fixture.format = TableCellFormat::new("Decimal Number", "Distance", "%lu2%pr2");
    fixture.state = TableCellState::CONTENT_LOCKED
        .union(TableCellState::FORMAT_LOCKED)
        .union(TableCellState::LINKED);
    let value = encoded(table_with(fixture.clone()));
    let cell_value = &value["rows"][0]["cells"][0];
    assert_eq!(
        cell_value["format"]["data_type"].as_str(),
        Some("Decimal Number")
    );
    assert_eq!(cell_value["format"]["unit_type"].as_str(), Some("Distance"));
    assert_eq!(
        cell_value["format"]["format_string"].as_str(),
        Some("%lu2%pr2")
    );
    assert_eq!(cell_value["state"].as_u64(), Some(0x15));
    let decoded_cell = decoded_cell(&value);
    assert_eq!(decoded_cell.format, fixture.format);
    assert_eq!(decoded_cell.state, fixture.state);
    assert_round_trips(&SemanticGeometry::Table(Box::new(table_with(fixture))));
}

#[test]
fn only_state_or_only_format_needs_only_its_own_key() {
    let mut state_only = cell();
    state_only.state = TableCellState::FORMAT_LOCKED;
    let value = encoded(table_with(state_only));
    let cell_value = &value["rows"][0]["cells"][0];
    assert!(cell_value.get("format").is_none());
    assert_eq!(cell_value["state"].as_u64(), Some(0x10));

    let mut format_only = cell();
    format_only.format = TableCellFormat::new("Text", "Unitless", "");
    let value = encoded(table_with(format_only));
    let cell_value = &value["rows"][0]["cells"][0];
    assert!(cell_value.get("state").is_none());
    assert_eq!(cell_value["format"]["data_type"].as_str(), Some("Text"));
}

#[test]
fn an_absent_or_null_cell_format_and_state_decode_to_the_defaults() {
    let value = encoded(table_with(cell()));
    let decoded = decoded_cell(&value);
    assert_eq!(decoded.format, TableCellFormat::general());
    assert_eq!(decoded.state, TableCellState::NONE);

    let mut with_null = value.clone();
    let cell_value = with_null["rows"][0]["cells"][0]
        .as_object_mut()
        .expect("cell object");
    cell_value.insert("format".into(), Value::Null);
    cell_value.insert("state".into(), Value::Null);
    let decoded = decoded_cell(&with_null);
    assert_eq!(decoded.format, TableCellFormat::general());
    assert_eq!(decoded.state, TableCellState::NONE);
}

#[test]
fn malformed_cell_format_or_state_is_refused() {
    let mut base = cell();
    base.format = TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr1");
    base.state = TableCellState::CONTENT_LOCKED;
    let value = encoded(table_with(base));
    type Mutation = (&'static str, Box<dyn Fn(&mut Value)>);
    let cases: Vec<Mutation> = vec![
        (
            "format missing format_string",
            Box::new(|value| {
                value["rows"][0]["cells"][0]["format"]
                    .as_object_mut()
                    .expect("format object")
                    .remove("format_string");
            }),
        ),
        (
            "format unknown key",
            Box::new(|value| {
                value["rows"][0]["cells"][0]["format"]
                    .as_object_mut()
                    .expect("format object")
                    .insert("extra".into(), Value::Bool(true));
            }),
        ),
        (
            "format data_type not a string",
            Box::new(|value| {
                value["rows"][0]["cells"][0]["format"]["data_type"] = Value::from(1);
            }),
        ),
        (
            "state above u8",
            Box::new(|value| {
                value["rows"][0]["cells"][0]["state"] = Value::from(256);
            }),
        ),
        (
            "state negative",
            Box::new(|value| {
                value["rows"][0]["cells"][0]["state"] = Value::from(-1);
            }),
        ),
        (
            "state not an integer",
            Box::new(|value| {
                value["rows"][0]["cells"][0]["state"] = Value::from(1.5);
            }),
        ),
        (
            "state string",
            Box::new(|value| {
                value["rows"][0]["cells"][0]["state"] = Value::String("17".into());
            }),
        ),
    ];
    for (label, mutate) in cases {
        let mut value = value.clone();
        mutate(&mut value);
        assert!(decoded(&value).is_err(), "{label} must be refused: {value}");
    }
}

// ---------------------------------------------------------------------------
// Minor 69: table style `direction` and row-level `format`.
// ---------------------------------------------------------------------------

fn table_with_style(style: crate::TableStyleValues) -> TableGeometry {
    let mut parts = TableParts {
        frame: TableFrame::default(),
        columns: vec![TableColumnGeometry {
            width: 4.0,
            name: "A".to_string(),
        }],
        rows: vec![TableRowGeometry {
            height: 3.0,
            cells: vec![cell()],
        }],
        style_name: "Standard".to_string(),
        name: String::new(),
        description: String::new(),
    };
    parts.rows[0].cells[0].format = TableCellFormat::general();
    // The importer resolves cell formats from the row style before it stores
    // the table; `from_import_with_style` keeps the cells verbatim, so apply
    // the snapshot through the same style-resolution path the command uses.
    let base = TableGeometry::new(parts).expect("fixture table");
    base.with_style_resolved(style, |_| (StyleId(0), None))
        .expect("valid style")
}

#[test]
fn a_default_table_style_omits_direction_and_row_format_so_it_stays_pre_69() {
    let value = encoded(table_with(cell()));
    let style = &value["style"];
    assert!(style.get("direction").is_none(), "{style}");
    assert!(style.get("data_row_format").is_none(), "{style}");
    assert!(style["title_row"].is_null());
    assert!(style["header_row"].is_null());
    assert_keys_match("cad:Table", &value);
}

#[test]
fn an_up_direction_and_row_formats_write_and_round_trip() {
    let mut style = crate::TableStyleValues::standard();
    style.direction = crate::TableDirection::Up;
    style.data_row_format = TableCellFormat::new("Decimal Number", "Distance", "%lu2%pr2");
    let mut title = style.data_row();
    title.format = TableCellFormat::new("Whole Number", "Unitless", "%lu2%th44");
    style.set_row_style(crate::TableRowKind::Title, title);
    let table = table_with_style(style.clone());
    let value = encoded(table);
    let style_value = &value["style"];
    assert_eq!(style_value["direction"].as_str(), Some("up"));
    assert_eq!(
        style_value["data_row_format"]["data_type"].as_str(),
        Some("Decimal Number")
    );
    assert_eq!(
        style_value["data_row_format"]["unit_type"].as_str(),
        Some("Distance")
    );
    assert_eq!(
        style_value["data_row_format"]["format_string"].as_str(),
        Some("%lu2%pr2")
    );
    assert_eq!(
        style_value["title_row"]["format"]["data_type"].as_str(),
        Some("Whole Number")
    );
    let decoded = decode(&value).expect("decodes");
    let SemanticGeometry::Table(table) = decoded else {
        panic!("a table");
    };
    assert_eq!(table.style().direction, crate::TableDirection::Up);
    assert_eq!(
        table.style().data_row_format,
        TableCellFormat::new("Decimal Number", "Distance", "%lu2%pr2")
    );
    assert_eq!(
        table.style().row_style(crate::TableRowKind::Title).format,
        TableCellFormat::new("Whole Number", "Unitless", "%lu2%th44")
    );
    // The single row is the title row (title/header shown), so its inheriting
    // cell was resolved to the title row's format, not the data row's.
    assert_eq!(
        table.cell(0, 0).expect("cell").format,
        TableCellFormat::new("Whole Number", "Unitless", "%lu2%th44")
    );
}

#[test]
fn an_unknown_direction_is_refused_and_absent_keys_default() {
    let value = encoded(table_with(cell()));
    let mut bad = value.clone();
    bad["style"]
        .as_object_mut()
        .expect("style object")
        .insert("direction".into(), Value::String("sideways".into()));
    assert!(
        decode(&bad).is_err(),
        "an unknown direction must be refused"
    );

    let mut with_nulls = value.clone();
    {
        let style = with_nulls["style"].as_object_mut().expect("style object");
        style.insert("direction".into(), Value::Null);
        style.insert("data_row_format".into(), Value::Null);
    }
    let SemanticGeometry::Table(table) = decode(&with_nulls).expect("defaults") else {
        panic!("a table");
    };
    assert_eq!(table.style().direction, crate::TableDirection::Down);
    assert_eq!(table.style().data_row_format, TableCellFormat::general());
}

#[test]
fn a_default_border_or_row_style_omits_the_minor_115_keys() {
    let value = encoded(table_with(cell()));
    let style = &value["style"];
    assert!(style.get("data_row_rotation").is_none(), "{style}");
    assert!(style["title_row"].is_null());
    assert!(style["header_row"].is_null());
    let border = &style["borders"]["top"];
    assert!(border.get("linetype").is_none(), "{border}");
    let cell_border = &value["rows"][0]["cells"][0]["borders"]["left"];
    assert!(cell_border.get("linetype").is_none(), "{cell_border}");
    assert_keys_match("cad:Table", &value);
}

#[test]
fn a_row_rotation_and_border_linetype_are_sparse_and_round_trip() {
    let mut style = crate::TableStyleValues::standard();
    style.borders.top.linetype = Some("DASHED".into());
    style.data_row_rotation = 0.25;
    let mut title = style.data_row();
    title.rotation = 0.5;
    title.borders.bottom.linetype = Some("CENTER".into());
    style.set_row_style(crate::TableRowKind::Title, title);
    let table = table_with_style(style.clone());
    let value = encoded(table);
    let style_value = &value["style"];
    assert_eq!(
        style_value["data_row_rotation"].as_f64(),
        Some(0.25),
        "{style_value}"
    );
    assert_eq!(
        style_value["title_row"]["rotation"].as_f64(),
        Some(0.5),
        "{style_value}"
    );
    assert_eq!(
        style_value["borders"]["top"]["linetype"].as_str(),
        Some("DASHED")
    );
    assert_eq!(
        style_value["title_row"]["borders"]["bottom"]["linetype"].as_str(),
        Some("CENTER")
    );
    assert_keys_match("cad:Table", &value);
    let SemanticGeometry::Table(table) = decode(&value).expect("decodes") else {
        panic!("a table");
    };
    let decoded_style = table.style();
    assert_eq!(decoded_style.data_row_rotation, 0.25);
    assert_eq!(
        decoded_style.borders.top.linetype.as_deref(),
        Some("DASHED")
    );
    assert_eq!(
        decoded_style.row_style(crate::TableRowKind::Title).rotation,
        0.5
    );
    assert_eq!(
        decoded_style
            .row_style(crate::TableRowKind::Title)
            .borders
            .bottom
            .linetype
            .as_deref(),
        Some("CENTER")
    );

    // A cell's own border line-type name is written and decoded too.
    let mut styled_cell = cell();
    styled_cell.borders.left.linetype = Some("HIDDEN".into());
    let value = encoded(table_with(styled_cell));
    assert_eq!(
        value["rows"][0]["cells"][0]["borders"]["left"]["linetype"].as_str(),
        Some("HIDDEN")
    );
    let SemanticGeometry::Table(table) = decode(&value).expect("decodes") else {
        panic!("a table");
    };
    assert_eq!(
        table
            .cell(0, 0)
            .expect("cell")
            .borders
            .left
            .linetype
            .as_deref(),
        Some("HIDDEN")
    );
    assert_keys_match("cad:Table", &value);
}
