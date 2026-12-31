#![allow(unused_imports, unused_macros)]
use super::*;

/// A table whose style snapshot is not `Standard`: named, tallered, margined,
/// with a doubled left border and a hidden bottom edge.
pub(crate) fn styled_table() -> TableGeometry {
    let mut parts_cell = cell("cell");
    parts_cell.borders.left = TableBorder {
        visible: true,
        double_spacing: 0.25,
        ..TableBorder::default()
    };
    parts_cell.borders.bottom = TableBorder::HIDDEN;
    parts_cell.borders.top = parts_cell.borders.left.clone();
    parts_cell.borders.right = parts_cell.borders.left.clone();
    parts_cell.text_height = 3.5;
    parts_cell.style_name = "Standard".into();
    let mut style = TableStyleValues::named("Report");
    style.description = "project report".into();
    style.horizontal_margin = 0.2;
    style.vertical_margin = 0.3;
    style.text_height = 3.5;
    style.borders.left = TableBorder {
        visible: true,
        double_spacing: 0.25,
        ..TableBorder::default()
    };
    style.borders.bottom = TableBorder::HIDDEN;
    style.title_suppressed = true;
    TableGeometry::from_import_with_style(
        TableParts {
            frame: TableFrame::default(),
            columns: vec![TableColumnGeometry {
                width: 5.0,
                name: "Only".into(),
            }],
            rows: vec![TableRowGeometry {
                height: 3.0,
                cells: vec![parts_cell],
            }],
            style_name: "Report".into(),
            name: String::new(),
            description: String::new(),
        },
        style,
    )
}
#[test]
pub(crate) fn the_table_style_object_round_trips_through_dxf() {
    let source = styled_table();
    let (bytes, report) = export_one(SemanticGeometry::Table(Box::new(source.clone())));

    // The written document carries a real TABLESTYLE object with our values.
    let document = DxfReader::from_reader(Cursor::new(bytes.clone()))
        .expect("reader")
        .read()
        .expect("written DXF parses");
    let written_style = document
        .objects
        .iter()
        .find_map(|(_, object)| match object {
            acadrust::objects::ObjectType::TableStyle(style) if style.name == "Report" => {
                Some(style)
            }
            _ => None,
        })
        .expect("TABLESTYLE object");
    // The description is a real DXF group (3) in this writer, so it is part of
    // the round trip; the report names the one field that is still lost (the
    // style's double-line border spacing).
    assert!((written_style.horizontal_margin - 0.2).abs() < 1e-9);
    assert!((written_style.vertical_margin - 0.3).abs() < 1e-9);
    assert!((written_style.data_row_style.text_height - 3.5).abs() < 1e-9);
    assert!(written_style.title_suppressed);
    // The style object's per-edge visibility IS written (groups 284..289 of the
    // row cell style), so the hidden bottom edge survives there.
    assert!(written_style.data_row_style.bottom_border.is_invisible);
    assert!(!written_style.data_row_style.left_border.is_invisible);

    // Re-import resolves the same snapshot onto the entity, so the style name and
    // its modelled values are a real round trip.
    let reimported = import_bytes(&bytes);
    let table = imported_table(&reimported);
    let style = table.style();
    assert_eq!(style.name, "Report");
    // The style description now has a DXF group and round-trips. The style's
    // double-line border spacing still has none, and the report names that
    // explicitly instead of implying a full round trip.
    assert_eq!(style.description, "project report");
    assert!(
        report.entries.iter().any(|entry| entry
            .message
            .contains("the table style's double-line border spacing is not written")),
        "{report:?}"
    );
    assert!((style.horizontal_margin - 0.2).abs() < 1e-9);
    assert!((style.vertical_margin - 0.3).abs() < 1e-9);
    assert!((style.text_height - 3.5).abs() < 1e-9);
    assert!(style.title_suppressed);
    assert_eq!(style.borders.bottom, TableBorder::HIDDEN);
    assert!(style.borders.left.visible);
    // The cell's own text height survives (it rides the cell CONTENT), and its
    // border set re-resolves from the style object: the writer emits no per-cell
    // `GRIDFORMAT`, so an explicit cell override does **not** round-trip and the
    // report names that instead of implying it does.
    let cell = table.cell(0, 0).expect("the cell");
    assert!((cell.text_height - 3.5).abs() < 1e-9);
    assert_eq!(cell.borders.bottom, TableBorder::HIDDEN);
    // The cell's own double-line spacing (its border **type**) rides the
    // companion `TABLECONTENT` object's `GRIDFORMAT` block, so that override now
    // round-trips instead of re-resolving to the style row's value.
    assert_eq!(cell.borders.left.double_spacing, 0.25);
    assert!(
        report.entries.iter().any(|entry| entry
            .message
            .contains("ride the TABLECONTENT object written beside the ACAD_TABLE entity")),
        "{report:?}"
    );
}
/// A one-row table from one already-built cell, so a formatting field can be
/// round-tripped in isolation.
pub(crate) fn single_cell_table(cell: TableCellGeometry) -> TableGeometry {
    TableGeometry::from_import(TableParts {
        frame: TableFrame::default(),
        columns: vec![TableColumnGeometry {
            width: 6.0,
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
}
#[test]
pub(crate) fn a_cell_alignment_survives_export_and_reimport() {
    for code in 1..=9 {
        let mut styled = cell("x");
        styled.alignment = cad_domain::TableCellAlignment::from_dxf_code(code);
        let table = single_cell_table(styled);
        let (bytes, _report) = export_one(SemanticGeometry::Table(Box::new(table)));
        let reimported = import_bytes(&bytes);
        let imported = imported_table(&reimported);
        let written = imported.cell(0, 0).expect("the cell");
        assert_eq!(
            written.alignment.dxf_code(),
            code,
            "alignment code {code} must round-trip"
        );
    }
}
#[test]
pub(crate) fn a_cell_text_rotation_survives_export_and_reimport() {
    let mut styled = cell("x");
    styled.rotation = -0.5;
    let table = single_cell_table(styled);
    let (bytes, _report) = export_one(SemanticGeometry::Table(Box::new(table)));
    let reimported = import_bytes(&bytes);
    let imported = imported_table(&reimported);
    let written = imported.cell(0, 0).expect("the cell");
    assert!(
        (written.rotation - -0.5).abs() < 1e-12,
        "the per-cell rotation (group 145) must round-trip: {written:?}"
    );
}
#[test]
pub(crate) fn the_title_and_header_row_value_sets_round_trip_through_the_style_object() {
    let mut style = TableStyleValues::named("Report");
    let mut title = style.data_row();
    title.text_height = 6.0;
    title.alignment = cad_domain::TableCellAlignment::from_dxf_code(2); // TC
    title.borders.top = TableBorder::HIDDEN;
    style.set_row_style(cad_domain::TableRowKind::Title, title.clone());
    let mut header = style.data_row();
    header.text_height = 4.0;
    header.alignment = cad_domain::TableCellAlignment::from_dxf_code(8); // BC
    style.set_row_style(cad_domain::TableRowKind::Header, header.clone());
    style.title_suppressed = true;
    let mut body = cell("body");
    body.text_height = style.text_height;
    let table = TableGeometry::from_import_with_style(
        TableParts {
            frame: TableFrame::default(),
            columns: vec![TableColumnGeometry {
                width: 6.0,
                name: "A".into(),
            }],
            rows: vec![TableRowGeometry {
                height: 3.0,
                cells: vec![body],
            }],
            style_name: "Report".into(),
            name: String::new(),
            description: String::new(),
        },
        style,
    );
    let (bytes, _report) = export_one(SemanticGeometry::Table(Box::new(table)));
    let reimported = import_bytes(&bytes);
    let imported = imported_table(&reimported);
    let stored = imported.style();
    assert_eq!(stored.name, "Report");
    assert_eq!(stored.title_row.as_ref(), Some(&title), "{stored:?}");
    assert_eq!(stored.header_row.as_ref(), Some(&header), "{stored:?}");
    assert!(stored.title_suppressed);
}
#[test]
pub(crate) fn a_cell_without_an_appearance_writes_the_neutral_values_and_names_the_gaps() {
    // A cell that never set a colour/fill/lineweight writes the neutral
    // `ByBlock`/no-fill/`ByLayer` values (so a re-import invents nothing), and
    // the conversion report names the gaps that remain: the sRGB -> nearest ACI
    // canonicalisation, the undrawn border width, and the border line-type name
    // being written as a handle without a drawn dash. Those are stated.
    let table = single_cell_table(cell("x"));
    let (bytes, report) = export_one(SemanticGeometry::Table(Box::new(table)));
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("nearest ACI index")),
        "the colour canonicalisation must be named: {report:?}"
    );
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("drawn stroke")),
        "the undrawn border lineweight must be named: {report:?}"
    );
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.message.contains("does not draw dashed borders")),
        "the undrawn border line type must be named: {report:?}"
    );
    let document = DxfReader::from_reader(Cursor::new(bytes))
        .expect("reader")
        .read()
        .expect("written DXF parses");
    let written = document
        .entities()
        .find_map(|entity| match entity {
            EntityType::Table(table) => Some(table.as_ref()),
            _ => None,
        })
        .expect("one TABLE entity");
    let style = written.rows[0].cells[0]
        .style
        .as_ref()
        .expect("the written cell style");
    assert!(!style.fill_enabled, "no fill was invented");
    assert_eq!(style.background_color, acadrust::types::Color::ByBlock);
    assert_eq!(style.content_color, acadrust::types::Color::ByBlock);
    assert_eq!(style.top_border.color, acadrust::types::Color::ByBlock);
    assert_eq!(style.top_border.line_weight, acadrust::LineWeight::ByLayer);
}

/// A DXF source table whose own flow direction (DXF group 70 / legacy style
/// override) and/or `TABLESTYLE` object direction is set. The caller controls
/// each independently to pin the resolution order.
fn dxf_table_with_flow(own: Option<i16>, style_up: bool) -> Vec<u8> {
    let mut doc = acadrust::CadDocument::new();
    let style_handle = if style_up {
        let handle = doc.allocate_handle();
        let mut style = acadrust::objects::TableStyle::new("Flow");
        style.handle = handle;
        style.flow_direction = acadrust::objects::TableFlowDirection::Up;
        doc.objects.insert(
            handle,
            acadrust::objects::ObjectType::TableStyle(Box::new(style)),
        );
        Some(handle)
    } else {
        None
    };
    let mut table =
        acadrust::entities::Table::new(acadrust::types::Vector3::new(0.0, 0.0, 0.0), 1, 1);
    table.set_cell_text(0, 0, "x");
    table.table_style_handle = style_handle;
    if let Some(own) = own {
        table.legacy_style_override = Some(acadrust::entities::LegacyTableStyleOverride {
            flags: 0x0004,
            flow_direction: Some(own),
            ..Default::default()
        });
    }
    doc.add_entity(acadrust::EntityType::Table(Box::new(table)))
        .expect("table entity");
    acadrust::DxfWriter::new(&doc)
        .write_to_vec()
        .expect("write DXF")
}

#[test]
pub(crate) fn the_tables_own_flow_direction_beats_the_table_style_and_defaults_down() {
    for (own, style_up, expected) in [
        (Some(1), false, cad_domain::TableDirection::Up),
        (Some(0), true, cad_domain::TableDirection::Down),
        (None, true, cad_domain::TableDirection::Up),
        (None, false, cad_domain::TableDirection::Down),
    ] {
        let bytes = dxf_table_with_flow(own, style_up);
        let imported = import_bytes(&bytes);
        let table = imported_table(&imported);
        assert_eq!(
            table.style().direction,
            expected,
            "own={own:?} style_up={style_up}"
        );
    }
}
