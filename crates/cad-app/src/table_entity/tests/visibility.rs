use crate::table_entity::format::TableCellDataType;
use crate::table_entity::visibility::{
    is_visible, visibility, visibility_row, CellFormatField, VISIBILITY_COLUMNS, VISIBILITY_MATRIX,
    VISIBILITY_ROWS,
};

fn rows_with(field: CellFormatField) -> Vec<TableCellDataType> {
    VISIBILITY_ROWS
        .iter()
        .copied()
        .filter(|data_type| is_visible(*data_type, field))
        .collect()
}

#[test]
fn matrix_axes_match_the_declared_order() {
    assert_eq!(VISIBILITY_ROWS, TableCellDataType::ALL);
    assert_eq!(VISIBILITY_COLUMNS, CellFormatField::ALL);
    assert_eq!(VISIBILITY_MATRIX.len(), TableCellDataType::ALL.len());
    assert_eq!(VISIBILITY_COLUMNS.len(), CellFormatField::ALL.len());
    assert_eq!(VISIBILITY_MATRIX.len(), 9);
    assert_eq!(VISIBILITY_COLUMNS.len(), 15);
    for (column, field) in VISIBILITY_COLUMNS.iter().enumerate() {
        assert_eq!(field.column(), column, "{}", field.label());
    }
}

#[test]
fn data_type_preview_and_format_are_present_for_every_data_type() {
    for field in [
        CellFormatField::DataType,
        CellFormatField::Preview,
        CellFormatField::Format,
    ] {
        assert_eq!(
            rows_with(field),
            TableCellDataType::ALL,
            "{}",
            field.label()
        );
    }
}

#[test]
fn precision_is_visible_only_for_angle_decimal_and_point() {
    assert_eq!(
        rows_with(CellFormatField::Precision),
        vec![
            TableCellDataType::Angle,
            TableCellDataType::DecimalNumber,
            TableCellDataType::Point
        ]
    );
}

#[test]
fn additional_format_fields_are_visible_for_the_four_documented_types() {
    let expected = vec![
        TableCellDataType::Angle,
        TableCellDataType::DecimalNumber,
        TableCellDataType::Point,
        TableCellDataType::WholeNumber,
    ];
    for field in [
        CellFormatField::ZeroSuppression,
        CellFormatField::DecimalSeparator,
        CellFormatField::ThousandsSeparator,
        CellFormatField::PrefixSuffix,
        CellFormatField::ConversionFactor,
        CellFormatField::AdditionalFormat,
    ] {
        assert_eq!(rows_with(field), expected, "{}", field.label());
    }
}

#[test]
fn point_only_options_are_visible() {
    assert_eq!(
        rows_with(CellFormatField::ListSeparator),
        vec![TableCellDataType::Point]
    );
}

#[test]
fn currency_only_options_are_visible() {
    assert_eq!(
        rows_with(CellFormatField::CurrencySymbol),
        vec![TableCellDataType::Currency]
    );
    assert_eq!(
        rows_with(CellFormatField::Negative),
        vec![TableCellDataType::Currency]
    );
}

#[test]
fn symbol_after_is_visible_for_currency_and_percentage() {
    assert_eq!(
        rows_with(CellFormatField::SymbolAfter),
        vec![TableCellDataType::Percentage, TableCellDataType::Currency]
    );
}

#[test]
fn date_sample_is_visible_only_for_date() {
    assert_eq!(
        rows_with(CellFormatField::DateSample),
        vec![TableCellDataType::Date]
    );
}

#[test]
fn named_visibility_agrees_with_the_matrix() {
    for data_type in TableCellDataType::ALL {
        let row = visibility_row(data_type);
        let named = visibility(data_type);
        assert_eq!(named.data_type, data_type);
        assert_eq!(named.row, row);
        for field in CellFormatField::ALL {
            let matrix = row[field.column()];
            assert_eq!(named.shows(field), matrix);
            assert_eq!(is_visible(data_type, field), matrix);
        }
        let visible = named.visible_fields();
        let expected: Vec<CellFormatField> = CellFormatField::ALL
            .iter()
            .copied()
            .filter(|field| row[field.column()])
            .collect();
        assert_eq!(visible, expected, "{data_type:?}");
    }
}

#[test]
fn whole_number_has_additional_format_but_no_precision() {
    let whole = visibility(TableCellDataType::WholeNumber);
    assert!(whole.shows(CellFormatField::AdditionalFormat));
    assert!(whole.shows(CellFormatField::ZeroSuppression));
    assert!(whole.shows(CellFormatField::PrefixSuffix));
    assert!(whole.shows(CellFormatField::ConversionFactor));
    assert!(!whole.shows(CellFormatField::Precision));
    assert!(!whole.shows(CellFormatField::ListSeparator));
    assert!(!whole.shows(CellFormatField::CurrencySymbol));
    assert!(!whole.shows(CellFormatField::DateSample));
}

#[test]
fn date_has_no_numeric_options() {
    let date = visibility(TableCellDataType::Date);
    assert!(date.shows(CellFormatField::DateSample));
    for field in [
        CellFormatField::Precision,
        CellFormatField::ZeroSuppression,
        CellFormatField::DecimalSeparator,
        CellFormatField::ThousandsSeparator,
        CellFormatField::PrefixSuffix,
        CellFormatField::ConversionFactor,
        CellFormatField::ListSeparator,
        CellFormatField::CurrencySymbol,
        CellFormatField::SymbolAfter,
        CellFormatField::Negative,
        CellFormatField::AdditionalFormat,
    ] {
        assert!(!date.shows(field), "{}", field.label());
    }
}
