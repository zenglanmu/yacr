#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn csv_writes_one_record_per_row_and_one_field_per_column() {
    let mut parts = grid(2, 2);
    parts.rows[0].cells[0].text = "id".into();
    parts.rows[0].cells[1].text = "name".into();
    parts.rows[1].cells[0].text = "1".into();
    parts.rows[1].cells[1].text = "bolt".into();
    let table = TableGeometry::new(parts).expect("valid table");
    assert_eq!(table.to_csv(), "id,name\r\n1,bolt\r\n");
}
#[test]
pub(crate) fn csv_quotes_only_the_fields_that_need_it() {
    let mut parts = grid(1, 3);
    parts.rows[0].cells[0].text = "a,b".into();
    parts.rows[0].cells[1].text = "say \"hi\"".into();
    parts.rows[0].cells[2].text = "plain".into();
    let table = TableGeometry::new(parts).expect("valid table");
    assert_eq!(table.to_csv(), "\"a,b\",\"say \"\"hi\"\"\",plain\r\n");
}
#[test]
pub(crate) fn csv_puts_a_merged_anchors_text_in_its_first_field_and_empties_the_rest() {
    let mut parts = grid(2, 2);
    parts.rows[0].cells[0].text = "merged".into();
    parts.rows[0].cells[1].text = "covered".into();
    let table = TableGeometry::new(parts).expect("valid table");
    let merged = table.with_merge(0, 0, 1, 2).expect("in grid");
    assert_eq!(merged.to_csv(), "merged,\r\n,\r\n");
}
#[test]
pub(crate) fn csv_of_an_empty_grid_is_empty() {
    let mut parts = grid(1, 1);
    parts.rows[0].cells[0].text = String::new();
    let table = TableGeometry::new(parts).expect("valid table");
    assert_eq!(table.to_csv(), "\r\n");
}
#[test]
pub(crate) fn a_style_name_only_write_keeps_the_cells() {
    let table = TableGeometry::new(grid(1, 1)).expect("valid table");
    let renamed = table.with_style_name("Header").expect("valid name");
    assert_eq!(renamed.style_name(), "Header");
    assert_eq!(renamed.cell(0, 0).unwrap(), table.cell(0, 0).unwrap());
}

// ---------------------------------------------------------------------------
// Per-cell formatting (alignment + rotation).
// ---------------------------------------------------------------------------
/// The one `Text` child a single-cell table draws, with its anchor.
pub(crate) fn drawn_text(table: &TableGeometry) -> (Point3, f64, TextAlignH, TextAlignV) {
    table
        .display()
        .iter()
        .find_map(|child| match child {
            SemanticGeometry::Text {
                position,
                rotation,
                h_align,
                v_align,
                ..
            } => Some((*position, *rotation, *h_align, *v_align)),
            _ => None,
        })
        .expect("a cell text")
}
#[test]
pub(crate) fn the_default_cell_format_is_the_pre_formatting_display() {
    let mut parts = grid(1, 1);
    parts.rows[0].cells[0].text = "x".into();
    let table = TableGeometry::new(parts).expect("valid table");
    let cell = table.cell(0, 0).unwrap();
    assert_eq!(cell.alignment, TableCellAlignment::DEFAULT);
    assert_eq!(cell.alignment.dxf_code(), 5);
    assert_eq!(cell.rotation, 0.0);
    // Centre/middle of the 4 x 3 cell, rotation 0, centred justification: the
    // pre-formatting output.
    let (position, rotation, h_align, v_align) = drawn_text(&table);
    assert!((position.x - 2.0).abs() < 1e-12, "{position:?}");
    assert!((position.y - 1.5).abs() < 1e-12, "{position:?}");
    assert_eq!(rotation, 0.0);
    assert_eq!(h_align, TextAlignH::Center);
    assert_eq!(v_align, TextAlignV::Middle);
}
#[test]
pub(crate) fn a_cell_alignment_moves_the_anchor_and_the_justification() {
    let mut parts = grid(1, 1);
    parts.rows[0].cells[0].text = "x".into();
    let table = TableGeometry::new(parts).expect("valid table");

    let left_top = TableCellAlignment {
        horizontal: TableCellAlignH::Left,
        vertical: TableCellAlignV::Top,
    };
    let top_left = table
        .with_cell_format(0, 0, Some(left_top), None)
        .expect("in range");
    let (position, _, h_align, v_align) = drawn_text(&top_left);
    assert_eq!(h_align, TextAlignH::Left);
    assert_eq!(v_align, TextAlignV::Top);
    assert!(position.x.abs() < 1e-12, "{position:?}");
    assert!((position.y - 3.0).abs() < 1e-12, "{position:?}");

    let bottom_right = TableCellAlignment {
        horizontal: TableCellAlignH::Right,
        vertical: TableCellAlignV::Bottom,
    };
    let right_bottom = table
        .with_cell_format(0, 0, Some(bottom_right), None)
        .expect("in range");
    let (position, _, h_align, v_align) = drawn_text(&right_bottom);
    assert_eq!(h_align, TextAlignH::Right);
    assert_eq!(v_align, TextAlignV::Bottom);
    assert!((position.x - 4.0).abs() < 1e-12, "{position:?}");
    assert!(position.y.abs() < 1e-12, "{position:?}");
}
#[test]
pub(crate) fn a_cell_rotation_is_added_to_the_frame_rotation() {
    let mut parts = grid(1, 1);
    parts.rows[0].cells[0].text = "x".into();
    let table = TableGeometry::new(parts).expect("valid table");
    let rotated = table
        .with_cell_format(0, 0, None, Some(std::f64::consts::FRAC_PI_6))
        .expect("in range");
    let (_, rotation, _, _) = drawn_text(&rotated);
    assert!((rotation - std::f64::consts::FRAC_PI_6).abs() < 1e-12);

    // The frame's own rotation still adds on top of the cell's.
    let turn = Transform3::from_basis(
        Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        Point3 {
            x: -1.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    );
    let moved = rotated.transformed(&turn).expect("a rotation");
    let (_, rotation, _, _) = drawn_text(&moved);
    let expected = std::f64::consts::FRAC_PI_2 + std::f64::consts::FRAC_PI_6;
    assert!((rotation - expected).abs() < 1e-12, "{rotation}");
    assert_eq!(
        moved.cell(0, 0).unwrap().rotation,
        rotated.cell(0, 0).unwrap().rotation
    );
}
#[test]
pub(crate) fn a_cell_format_write_refuses_out_of_range_and_non_finite() {
    let table = TableGeometry::new(grid(2, 2)).expect("valid table");
    let error = table
        .with_cell_format(9, 0, Some(TableCellAlignment::DEFAULT), None)
        .expect_err("out of range");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.starts_with("table.cell_out_of_range")),
        "{error:?}"
    );
    let error = table
        .with_cell_format(0, 0, None, Some(f64::NAN))
        .expect_err("non-finite rotation");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.starts_with("table.cell_rotation")),
        "{error:?}"
    );
    // A refused write leaves the receiver untouched.
    assert_eq!(table, TableGeometry::new(grid(2, 2)).unwrap());
    // A structural cell rotation must also be refused by the creation path.
    let mut parts = grid(1, 1);
    parts.rows[0].cells[0].rotation = f64::INFINITY;
    assert!(TableGeometry::new(parts).is_err());
}
#[test]
pub(crate) fn an_alignment_code_round_trips_through_its_label() {
    for code in 1..=9 {
        let alignment = TableCellAlignment::from_dxf_code(code);
        assert_eq!(alignment.dxf_code(), code);
        assert_eq!(
            TableCellAlignment::from_label(alignment.label()),
            Some(alignment)
        );
    }
    // 0 is the value a style with no group 170 carries, and 10 is out of range:
    // both are the DXF default, never an invented corner.
    assert_eq!(
        TableCellAlignment::from_dxf_code(0),
        TableCellAlignment::DEFAULT
    );
    assert_eq!(
        TableCellAlignment::from_dxf_code(10),
        TableCellAlignment::DEFAULT
    );
    assert_eq!(TableCellAlignment::from_label("middle centre"), None);
}
#[test]
pub(crate) fn a_cell_style_copy_moves_alignment_and_rotation_too() {
    let mut parts = grid(2, 2);
    parts.rows[0].cells[0].alignment = TableCellAlignment {
        horizontal: TableCellAlignH::Right,
        vertical: TableCellAlignV::Top,
    };
    parts.rows[0].cells[0].rotation = 0.25;
    parts.rows[1].cells[1].text = "target".into();
    let table = TableGeometry::new(parts).expect("valid table");
    let copied = table.with_cell_styles((0, 0), &[(1, 1)]).expect("in grid");
    let target = copied.cell(1, 1).expect("target");
    assert_eq!(target.alignment, table.cell(0, 0).unwrap().alignment);
    assert_eq!(target.rotation, 0.25);
    assert_eq!(target.text, "target", "a format copy keeps the text");
}

// ---------------------------------------------------------------------------
// Row value sets (data / title / header) and their inheritance.
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn the_three_row_value_sets_default_to_the_data_row() {
    let style = TableStyleValues::standard();
    assert_eq!(style.title_row, None);
    assert_eq!(style.header_row, None);
    for row in 0..3 {
        assert_eq!(style.row_style(style.row_kind(row, 3)), style.data_row());
    }
    // With both row types shown, row 0 is the title and row 1 the header.
    assert_eq!(style.row_kind(0, 3), TableRowKind::Title);
    assert_eq!(style.row_kind(1, 3), TableRowKind::Header);
    assert_eq!(style.row_kind(2, 3), TableRowKind::Data);
    // Suppressing the title moves the header up and leaves one data row.
    let mut suppressed = style.clone();
    suppressed.title_suppressed = true;
    assert_eq!(suppressed.row_kind(0, 3), TableRowKind::Header);
    assert_eq!(suppressed.row_kind(1, 3), TableRowKind::Data);
    // A one-row table has no header row to classify.
    assert_eq!(suppressed.row_kind(0, 1), TableRowKind::Header);
    let mut no_rows = style.clone();
    no_rows.header_suppressed = true;
    assert_eq!(no_rows.row_kind(1, 3), TableRowKind::Data);
}
#[test]
pub(crate) fn a_row_value_set_equal_to_the_data_row_stays_linked() {
    let mut style = TableStyleValues::standard();
    let mut title = style.data_row();
    title.text_height = 6.0;
    style.set_row_style(TableRowKind::Title, title.clone());
    assert_eq!(style.title_row.as_ref(), Some(&title));
    // Writing the same values back as the data row re-links the title row.
    style.set_row_style(TableRowKind::Data, title);
    assert_eq!(style.title_row, None);
    assert_eq!(style.text_height, 6.0);
    // A data-row write also reloads the data-row alignment.
    let mut row = style.data_row();
    row.alignment = TableCellAlignment {
        horizontal: TableCellAlignH::Left,
        vertical: TableCellAlignV::Bottom,
    };
    style.set_row_style(TableRowKind::Data, row);
    assert_eq!(
        style.data_row_alignment,
        TableCellAlignment {
            horizontal: TableCellAlignH::Left,
            vertical: TableCellAlignV::Bottom,
        }
    );
}
#[test]
pub(crate) fn a_title_row_style_edit_re_resolves_only_its_own_rows() {
    let mut parts = grid(3, 1);
    parts.rows[0].cells[0].text = "title".into();
    parts.rows[1].cells[0].text = "header".into();
    parts.rows[2].cells[0].text = "body".into();
    let table = TableGeometry::new(parts).expect("valid table");

    let mut style = table.style().clone();
    let mut title = style.row_style(TableRowKind::Title);
    title.text_height = 6.0;
    title.alignment = TableCellAlignment {
        horizontal: TableCellAlignH::Center,
        vertical: TableCellAlignV::Top,
    };
    style.set_row_style(TableRowKind::Title, title);
    let styled = table
        .with_style_resolved(style, resolve_none)
        .expect("valid");

    assert_eq!(styled.cell(0, 0).unwrap().text_height, 6.0);
    assert_eq!(
        styled.cell(0, 0).unwrap().alignment.vertical,
        TableCellAlignV::Top
    );
    // The header and data rows still inherit the data row.
    assert_eq!(
        styled.cell(1, 0).unwrap().text_height,
        DEFAULT_CELL_TEXT_HEIGHT
    );
    assert_eq!(
        styled.cell(1, 0).unwrap().alignment,
        TableCellAlignment::DEFAULT
    );
    assert_eq!(
        styled.cell(2, 0).unwrap().text_height,
        DEFAULT_CELL_TEXT_HEIGHT
    );
    // ...and the drawn title text really moved to the top of its cell. The
    // default `Down` direction draws row 0 (the title row) at the table top, so
    // the 3 x 3-unit grid's title cell is the band y = 6..9 and its top anchor
    // is y = 9.
    let (position, _, _, v_align) = drawn_text(&styled);
    assert_eq!(v_align, TextAlignV::Top);
    assert!((position.y - 9.0).abs() < 1e-12, "{position:?}");
}
#[test]
pub(crate) fn a_data_row_value_set_still_reaches_the_title_and_header_rows() {
    // The pre-row-style behaviour: with no distinguished row sets, every row
    // inherits the data row, so one `TABLESTYLE HEIGHT` write reaches all rows.
    let table = TableGeometry::new(grid(3, 2)).expect("valid table");
    let mut style = table.style().clone();
    style.text_height = 4.5;
    let styled = table
        .with_style_resolved(style, resolve_none)
        .expect("valid");
    for row in 0..3 {
        for column in 0..2 {
            assert_eq!(
                styled.cell(row, column).unwrap().text_height,
                4.5,
                "({row}, {column})"
            );
        }
    }
}
#[test]
pub(crate) fn an_explicit_alignment_override_survives_a_style_edit() {
    let mut parts = grid(2, 1);
    let own = TableCellAlignment {
        horizontal: TableCellAlignH::Right,
        vertical: TableCellAlignV::Bottom,
    };
    parts.rows[1].cells[0].alignment = own;
    let table = TableGeometry::new(parts).expect("valid table");
    let mut style = table.style().clone();
    let mut data = style.data_row();
    data.alignment = TableCellAlignment {
        horizontal: TableCellAlignH::Left,
        vertical: TableCellAlignV::Top,
    };
    style.set_row_style(TableRowKind::Data, data);
    let styled = table
        .with_style_resolved(style, resolve_none)
        .expect("valid");
    assert_eq!(
        styled.cell(0, 0).unwrap().alignment,
        TableCellAlignment {
            horizontal: TableCellAlignH::Left,
            vertical: TableCellAlignV::Top,
        },
        "the inheriting cell follows the style"
    );
    assert_eq!(
        styled.cell(1, 0).unwrap().alignment,
        own,
        "the explicitly formatted cell keeps its own alignment"
    );
}
#[test]
pub(crate) fn a_transform_scales_every_row_value_set() {
    let mut style = TableStyleValues::standard();
    let mut title = style.data_row();
    title.text_height = 6.0;
    style.set_row_style(TableRowKind::Title, title);
    let table = TableGeometry::from_import_with_style(grid(2, 1), style);
    let scaled = table.transformed(&Transform3::scale(2.0)).expect("uniform");
    assert!((scaled.style().text_height - DEFAULT_CELL_TEXT_HEIGHT * 2.0).abs() < 1e-12);
    assert!((scaled.style().title_row.as_ref().unwrap().text_height - 12.0).abs() < 1e-12);
}

// ---------------------------------------------------------------------------
// Minor 69: table direction and row-level data format.
// ---------------------------------------------------------------------------

fn text_at(table: &TableGeometry, needle: &str) -> crate::Point3 {
    table
        .display()
        .iter()
        .find_map(|child| match child {
            SemanticGeometry::Text { text, position, .. } if text == needle => Some(*position),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no text {needle} in {:?}", table.display()))
}

#[test]
pub(crate) fn the_default_style_is_down_with_general_row_formats() {
    let style = TableStyleValues::standard();
    assert_eq!(style.direction, TableDirection::Down);
    assert_eq!(style.data_row_format, TableCellFormat::general());
    assert_eq!(style.data_row().format, TableCellFormat::general());
    assert_eq!(
        style.row_style(TableRowKind::Title).format,
        TableCellFormat::general()
    );
    assert_eq!(
        style.row_style(TableRowKind::Header).format,
        TableCellFormat::general()
    );
    assert_eq!(TableDirection::from_label("UP"), Some(TableDirection::Up));
    assert_eq!(
        TableDirection::from_label("down"),
        Some(TableDirection::Down)
    );
    assert_eq!(TableDirection::from_label("sideways"), None);
}

#[test]
pub(crate) fn direction_draws_the_title_row_top_for_down_and_bottom_for_up() {
    let mut parts = grid(2, 1);
    parts.rows[0].cells[0].text = "title".into();
    parts.rows[1].cells[0].text = "body".into();
    let down = TableGeometry::new(parts.clone()).expect("valid table");
    assert_eq!(down.style().direction, TableDirection::Down);
    // Down: row 0 is the top band (3..6) and row 1 the bottom band (0..3).
    assert!(text_at(&down, "title").y > text_at(&down, "body").y);

    let mut style = TableStyleValues::standard();
    style.direction = TableDirection::Up;
    let up = TableGeometry::from_import_with_style(parts, style);
    assert_eq!(up.style().direction, TableDirection::Up);
    // Up: reading order runs bottom to top, so the title is at the bottom.
    assert!(text_at(&up, "title").y < text_at(&up, "body").y);
    // The extent is the same either way.
    assert!((text_at(&down, "title").y - text_at(&up, "title").y).abs() > 1e-9);
}

#[test]
pub(crate) fn an_inheriting_cell_follows_the_row_format_and_an_explicit_format_survives() {
    let mut parts = grid(2, 1);
    parts.rows[0].cells[0].text = "42".into();
    parts.rows[1].cells[0].text = "43".into();
    let table = TableGeometry::new(parts).expect("valid table");
    let mut style = table.style().clone();
    let mut data = style.data_row();
    data.format = TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr2");
    style.set_row_style(TableRowKind::Data, data);
    let styled = table
        .with_style_resolved(style.clone(), resolve_none)
        .expect("valid");
    // Both cells inherited the default format, so both follow the row format.
    assert_eq!(
        styled.cell(0, 0).unwrap().format,
        TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr2")
    );
    assert_eq!(
        styled.cell(1, 0).unwrap().format,
        TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr2")
    );
    // An explicit cell format that differs from the row's old value survives.
    let explicit = styled
        .with_cell_data_format(1, 0, TableCellFormat::new("Text", "Unitless", ""))
        .expect("format write");
    let mut next = style.clone();
    let mut data = next.data_row();
    data.format = TableCellFormat::new("Whole Number", "Unitless", "%lu2");
    next.set_row_style(TableRowKind::Data, data);
    let re_resolved = explicit
        .with_style_resolved(next, resolve_none)
        .expect("valid");
    assert_eq!(
        re_resolved.cell(0, 0).unwrap().format,
        TableCellFormat::new("Whole Number", "Unitless", "%lu2"),
        "the inheriting cell follows the new row format"
    );
    assert_eq!(
        re_resolved.cell(1, 0).unwrap().format,
        TableCellFormat::new("Text", "Unitless", ""),
        "the explicit cell format is kept"
    );
    // A distinct title/header row set carries its own format.
    let mut distinct = style;
    let mut title = distinct.row_style(TableRowKind::Title);
    title.format = TableCellFormat::new("Text", "Unitless", "");
    distinct.set_row_style(TableRowKind::Title, title);
    assert!(distinct.title_row.is_some());
    assert_eq!(
        distinct.row_style(TableRowKind::Title).format,
        TableCellFormat::new("Text", "Unitless", "")
    );
    assert_eq!(
        distinct.row_style(TableRowKind::Header).format,
        distinct.data_row().format
    );
}

#[test]
pub(crate) fn a_row_text_angle_is_the_cell_default_and_a_cell_rotation_wins() {
    let mut parts = grid(3, 1);
    parts.rows[0].cells[0].text = "title".into();
    parts.rows[1].cells[0].text = "header".into();
    parts.rows[2].cells[0].text = "data".into();
    parts.rows[2].cells[0].rotation = 0.75;
    let table = TableGeometry::new(parts).expect("valid table");
    let mut style = table.style().clone();
    style.data_row_rotation = 0.25;
    let mut title = style.data_row();
    title.rotation = 0.5;
    style.set_row_style(TableRowKind::Title, title);
    let styled = table
        .with_style_resolved(style, resolve_none)
        .expect("valid style");
    let rotations: Vec<(String, f64)> = styled
        .display()
        .iter()
        .filter_map(|child| match child {
            SemanticGeometry::Text { text, rotation, .. } => Some((text.clone(), *rotation)),
            _ => None,
        })
        .collect();
    assert_eq!(rotations.len(), 3, "{rotations:?}");
    assert_eq!(rotations[0].0, "title");
    assert!((rotations[0].1 - 0.5).abs() < 1e-12, "{rotations:?}");
    assert_eq!(rotations[1].0, "header");
    assert!((rotations[1].1 - 0.25).abs() < 1e-12, "{rotations:?}");
    assert_eq!(rotations[2].0, "data");
    assert!(
        (rotations[2].1 - 0.75).abs() < 1e-12,
        "the cell's own rotation wins: {rotations:?}"
    );
}
