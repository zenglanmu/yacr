//! Cell format rendering in the derived display: the supported types render
//! formatted values; unsupported/invalid/non-numeric values keep the raw text
//! and report a refusal; the stored raw text and lock state never change.

#![allow(unused_imports, unused_macros)]
use super::*;

/// Every `Text` child the table's derived display emits, in display order.
fn rendered_texts(table: &TableGeometry) -> Vec<String> {
    table
        .display()
        .iter()
        .filter_map(|child| match child {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// A 1 x 1 table whose single cell carries `text` and `format`.
fn one_cell(text: &str, format: TableCellFormat) -> TableGeometry {
    let mut parts = grid(1, 1);
    parts.rows[0].cells[0].text = text.to_string();
    parts.rows[0].cells[0].format = format;
    TableGeometry::new(parts).expect("valid table")
}

#[test]
fn general_and_text_render_the_raw_string_unchanged() {
    for (data_type, unit) in [("General", "Unitless"), ("Text", "Unitless")] {
        for raw in ["0012.500", "42", "hello", "-0.0"] {
            let table = one_cell(raw, TableCellFormat::new(data_type, unit, ""));
            assert_eq!(rendered_texts(&table), vec![raw.to_string()], "{data_type}");
            assert_eq!(table.cell(0, 0).expect("cell").text, raw);
            assert!(table.cell_format_fallbacks().is_empty(), "{data_type}");
        }
    }
    // The canonical default triple is the pre-format fast path and keeps the
    // raw text exactly.
    let table = one_cell("0012.500", TableCellFormat::general());
    assert_eq!(rendered_texts(&table), vec!["0012.500".to_string()]);
    assert!(table.cell_format_fallbacks().is_empty());
}

#[test]
fn decimal_number_renders_the_formatted_value_and_keeps_the_raw_text() {
    let table = one_cell(
        "1234.5",
        TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr2"),
    );
    assert_eq!(rendered_texts(&table), vec!["1234.50".to_string()]);
    let cell = table.cell(0, 0).expect("cell");
    assert_eq!(cell.text, "1234.5", "the stored raw value is not rewritten");
    assert_eq!(table.texts(), vec!["1234.5".to_string()]);
    assert!(table.cell_format_fallbacks().is_empty());
    assert_eq!(
        render_cell_display_text("1234.5", &cell.format),
        TableCellDisplayText {
            text: "1234.50".to_string(),
            fallback: None,
        }
    );
    // Precision, separators, affixes and the conversion factor reach the
    // display through the same renderer the format engine defines.
    let rich = one_cell(
        "1234.5",
        TableCellFormat::new("Decimal Number", "Distance", "%lu2%pr1%th44%ps[,m]"),
    );
    assert_eq!(rendered_texts(&rich), vec!["1,234.5m".to_string()]);
    assert_eq!(rich.cell(0, 0).expect("cell").text, "1234.5");
}

#[test]
fn whole_number_renders_grouped_digits_and_keeps_the_raw_text() {
    let table = one_cell(
        "1234",
        TableCellFormat::new("Whole Number", "Unitless", "%lu2%th44"),
    );
    assert_eq!(rendered_texts(&table), vec!["1,234".to_string()]);
    let cell = table.cell(0, 0).expect("cell");
    assert_eq!(cell.text, "1234");
    assert_eq!(table.texts(), vec!["1234".to_string()]);
    assert!(table.cell_format_fallbacks().is_empty());
}

#[test]
fn unsupported_data_types_keep_the_raw_text_and_report_the_refusal() {
    let cases = [
        ("Percentage", "Percentage", "50"),
        ("Currency", "Currency", "12.5"),
        ("Date", "Unitless", "2026-01-02"),
        ("Angle", "Angle", "45"),
        ("Point", "Unitless", "1,2"),
    ];
    for (data_type, unit, raw) in cases {
        let format = TableCellFormat::new(data_type, unit, "");
        let table = one_cell(raw, format.clone());
        assert_eq!(rendered_texts(&table), vec![raw.to_string()], "{data_type}");
        assert_eq!(
            table.cell(0, 0).expect("cell").format,
            format,
            "{data_type}: the stored triple stays verbatim"
        );
        assert_eq!(table.cell(0, 0).expect("cell").text, raw, "{data_type}");
        let fallbacks = table.cell_format_fallbacks();
        assert_eq!(fallbacks.len(), 1, "{data_type}: {fallbacks:?}");
        assert_eq!(
            fallbacks[0].error.reason,
            TableFormatReason::UnsupportedDataType,
            "{data_type}"
        );
        assert_eq!(fallbacks[0].error.code(), FORMAT_CONFLICT_CODE);
        assert_eq!(fallbacks[0].format, format);
        assert_eq!(fallbacks[0].raw_text, raw);
    }
}

#[test]
fn invalid_formats_and_non_numeric_values_fall_back_to_the_raw_text() {
    let cases: Vec<(&str, TableCellFormat, &str, TableFormatReason)> = vec![
        (
            "non-numeric under Decimal Number",
            TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr2"),
            "n/a",
            TableFormatReason::ValueNotRenderableForDataType,
        ),
        (
            "whitespace under Decimal Number",
            TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr2"),
            "   ",
            TableFormatReason::ValueNotRenderableForDataType,
        ),
        (
            "fractional under Whole Number",
            TableCellFormat::new("Whole Number", "Unitless", "%lu2"),
            "1.5",
            TableFormatReason::ValueNotRenderableForDataType,
        ),
        (
            "non-finite number",
            TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr2"),
            "NaN",
            TableFormatReason::NonFiniteValue,
        ),
        (
            "malformed format string",
            TableCellFormat::new("Decimal Number", "Unitless", "%lu2"),
            "42",
            TableFormatReason::MissingPrecisionCode,
        ),
        (
            "unknown format code",
            TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr2%zz"),
            "42",
            TableFormatReason::UnknownFormatCode,
        ),
        (
            "General with a format string",
            TableCellFormat::new("General", "Unitless", "%lu2"),
            "42",
            TableFormatReason::FormatNotAllowed,
        ),
        (
            "unknown data type",
            TableCellFormat::new("Custom", "Unitless", ""),
            "42",
            TableFormatReason::UnknownDataType,
        ),
        (
            "unit mismatch",
            TableCellFormat::new("Decimal Number", "Currency", "%lu2%pr2"),
            "42",
            TableFormatReason::DataTypeUnitMismatch,
        ),
    ];
    for (label, format, raw, expected_reason) in cases {
        let table = one_cell(raw, format);
        assert_eq!(rendered_texts(&table), vec![raw.to_string()], "{label}");
        assert_eq!(
            table.cell(0, 0).expect("cell").text,
            raw,
            "{label}: raw kept"
        );
        let fallbacks = table.cell_format_fallbacks();
        assert_eq!(fallbacks.len(), 1, "{label}: {fallbacks:?}");
        assert_eq!(fallbacks[0].error.reason, expected_reason, "{label}");
        assert_eq!(fallbacks[0].error.code(), FORMAT_CONFLICT_CODE, "{label}");
    }
}

#[test]
fn an_empty_cell_renders_empty_without_a_fallback() {
    let table = one_cell(
        "",
        TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr2"),
    );
    assert!(rendered_texts(&table).is_empty());
    assert!(table.cell_format_fallbacks().is_empty());
    assert_eq!(table.texts(), Vec::<String>::new());

    let unsupported = one_cell("", TableCellFormat::new("Percentage", "Percentage", ""));
    assert!(rendered_texts(&unsupported).is_empty());
    assert!(unsupported.cell_format_fallbacks().is_empty());

    // An invalid format on an empty numeric cell still reports the refusal, but
    // the display stays empty and the raw text is untouched.
    let invalid = one_cell(
        "",
        TableCellFormat::new("Decimal Number", "Unitless", "%lu2"),
    );
    assert!(rendered_texts(&invalid).is_empty());
    let fallbacks = invalid.cell_format_fallbacks();
    assert_eq!(fallbacks.len(), 1);
    assert_eq!(
        fallbacks[0].error.reason,
        TableFormatReason::MissingPrecisionCode
    );
}

#[test]
fn changing_the_format_or_text_rebuilds_the_derived_display() {
    let mut parts = grid(1, 1);
    parts.rows[0].cells[0].text = "42".into();
    let table = TableGeometry::new(parts).expect("valid table");
    assert_eq!(rendered_texts(&table), vec!["42".to_string()]);

    // A format write invalidates the derived display cache.
    let decimal = TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr2");
    let formatted = table
        .with_cell_data_format(0, 0, decimal.clone())
        .expect("in grid");
    assert_eq!(rendered_texts(&formatted), vec!["42.00".to_string()]);
    assert_eq!(formatted.cell(0, 0).expect("cell").text, "42");

    // A raw text edit re-renders through the stored format.
    let edited = formatted.with_cell_text(0, 0, "7.5").expect("in grid");
    assert_eq!(rendered_texts(&edited), vec!["7.50".to_string()]);
    assert_eq!(edited.cell(0, 0).expect("cell").text, "7.5");

    // Returning to General drops the formatting but keeps the raw value.
    let general = edited
        .with_cell_data_format(0, 0, TableCellFormat::general())
        .expect("in grid");
    assert_eq!(rendered_texts(&general), vec!["7.5".to_string()]);
    assert_eq!(general.cell(0, 0).expect("cell").text, "7.5");
}

#[test]
fn cell_locks_do_not_change_the_formatted_display() {
    let table = one_cell(
        "42",
        TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr2"),
    );
    let before = table.display().to_vec();
    let state = TableCellState::CONTENT_LOCKED
        .union(TableCellState::CONTENT_READ_ONLY)
        .union(TableCellState::FORMAT_LOCKED)
        .union(TableCellState::FORMAT_READ_ONLY);
    let locked = table.with_cell_state(0, 0, state).expect("in grid");
    assert_eq!(locked.cell(0, 0).expect("cell").state, state);
    assert_eq!(rendered_texts(&locked), vec!["42.00".to_string()]);
    assert_eq!(
        locked.display(),
        before.as_slice(),
        "the lock state is edit policy and never enters the display"
    );
    // The lock still blocks the edits it guards.
    assert!(locked.with_cell_text(0, 0, "9").is_err());
    assert!(locked
        .with_cell_data_format(0, 0, TableCellFormat::general())
        .is_err());
}

#[test]
fn matchcell_copies_the_format_and_rebuilds_the_target_display() {
    let mut parts = grid(1, 2);
    parts.rows[0].cells[0].text = "1234.5".into();
    parts.rows[0].cells[0].format = TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr2");
    parts.rows[0].cells[1].text = "7".into();
    let table = TableGeometry::new(parts).expect("valid table");
    assert_eq!(
        rendered_texts(&table),
        vec!["1234.50".to_string(), "7".to_string()]
    );
    let copied = table.with_cell_styles((0, 0), &[(0, 1)]).expect("in grid");
    assert_eq!(
        rendered_texts(&copied),
        vec!["1234.50".to_string(), "7.00".to_string()]
    );
    assert_eq!(copied.cell(0, 1).expect("target").text, "7");
}

#[test]
fn a_merged_covered_cell_is_not_drawn_or_reported() {
    let mut parts = grid(1, 2);
    parts.rows[0].cells[0].text = "anchor".into();
    parts.rows[0].cells[1].text = "hidden".into();
    parts.rows[0].cells[1].format = TableCellFormat::new("Percentage", "Percentage", "");
    let table = TableGeometry::new(parts).expect("valid table");
    assert_eq!(
        table.cell_format_fallbacks().len(),
        1,
        "the covered cell is reported before the merge"
    );
    let merged = table.with_merge(0, 0, 1, 2).expect("in grid");
    assert_eq!(rendered_texts(&merged), vec!["anchor".to_string()]);
    assert!(
        merged.cell_format_fallbacks().is_empty(),
        "a covered cell contributes no display"
    );
}

#[test]
fn a_similarity_transform_keeps_the_formatted_display() {
    let table = one_cell(
        "42",
        TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr2"),
    );
    let moved = table
        .transformed(&Transform3::translation(Point3 {
            x: 1.0,
            y: 2.0,
            z: 0.0,
        }))
        .expect("similarity");
    assert_eq!(rendered_texts(&moved), vec!["42.00".to_string()]);
    assert_eq!(moved.cell(0, 0).expect("cell").text, "42");
}
