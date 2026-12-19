use crate::table_entity::format::{
    TableCellDataType, TableCellFormat, TableCellValue, TableFormatReason, TableUnitType,
    FORMAT_CONFLICT_CODE,
};

fn decimal(format_string: &str) -> TableCellFormat {
    TableCellFormat::new("Decimal Number", "Unitless", format_string)
}

fn whole(format_string: &str) -> TableCellFormat {
    TableCellFormat::new("Whole Number", "Unitless", format_string)
}

fn reason(format: &TableCellFormat, value: TableCellValue<'_>) -> TableFormatReason {
    let error = format.render(value).expect_err("expected a format refusal");
    assert_eq!(error.code(), FORMAT_CONFLICT_CODE);
    assert!(
        error.to_string().starts_with(FORMAT_CONFLICT_CODE),
        "display text must start with the stable code: {error}"
    );
    error.reason
}

#[test]
fn triple_is_stored_verbatim_and_never_normalised() {
    let format = TableCellFormat::new("  Decimal   Number ", "  distance", " %lu2%pr2%ps[,] ");
    assert_eq!(
        format.triple(),
        ("  Decimal   Number ", "  distance", " %lu2%pr2%ps[,] ")
    );
    assert_eq!(format.data_type, "  Decimal   Number ");
    assert_eq!(format.unit_type, "  distance");
    assert_eq!(format.format_string, " %lu2%pr2%ps[,] ");
    // Parsing tolerates the stored spacing without rewriting the strings.
    assert_eq!(
        format.data_type_kind().unwrap(),
        TableCellDataType::DecimalNumber
    );
    assert_eq!(format.unit_type_kind().unwrap(), TableUnitType::Distance);
    assert_eq!(
        format.triple(),
        ("  Decimal   Number ", "  distance", " %lu2%pr2%ps[,] ")
    );
}

#[test]
fn triple_with_unknown_tokens_is_preserved_and_refused_on_render() {
    let format = TableCellFormat::new("Custom Type", "Furlong", "%weird%");
    assert_eq!(format.triple(), ("Custom Type", "Furlong", "%weird%"));
    assert_eq!(
        reason(&format, TableCellValue::Empty),
        TableFormatReason::UnknownDataType
    );
    let unit_unknown = TableCellFormat::new("General", "Furlong", "");
    assert_eq!(
        reason(&unit_unknown, TableCellValue::Empty),
        TableFormatReason::UnknownUnitType
    );
    // The refused render did not alter the stored triple.
    assert_eq!(format.triple(), ("Custom Type", "Furlong", "%weird%"));
    assert_eq!(unit_unknown.triple(), ("General", "Furlong", ""));
}

#[test]
fn default_format_is_general_unitless_empty_format() {
    let format = TableCellFormat::default();
    assert_eq!(format.data_type, "General");
    assert_eq!(format.unit_type, "Unitless");
    assert_eq!(format.format_string, "");
    assert_eq!(
        format.render(TableCellValue::Text("hello")).unwrap(),
        "hello"
    );
    assert_eq!(format.render(TableCellValue::Integer(7)).unwrap(), "7");
    assert_eq!(format.render(TableCellValue::Number(2.5)).unwrap(), "2.5");
    assert_eq!(format.render(TableCellValue::Empty).unwrap(), "");
}

#[test]
fn decimal_precision_and_fixed_point_formatting() {
    assert_eq!(
        decimal("%lu2%pr2")
            .render(TableCellValue::Number(1234.5))
            .unwrap(),
        "1234.50"
    );
    assert_eq!(
        decimal("%lu2%pr0")
            .render(TableCellValue::Number(1234.6))
            .unwrap(),
        "1235"
    );
    assert_eq!(
        decimal("%lu2%pr0")
            .render(TableCellValue::Number(1234.4))
            .unwrap(),
        "1234"
    );
    assert_eq!(
        decimal("%lu2%pr2")
            .render(TableCellValue::Integer(42))
            .unwrap(),
        "42.00"
    );
    assert_eq!(
        decimal("%lu2%pr2")
            .render(TableCellValue::Number(-12.5))
            .unwrap(),
        "-12.50"
    );
}

#[test]
fn decimal_zero_suppression_rules() {
    assert_eq!(
        decimal("%lu2%pr4%zs4")
            .render(TableCellValue::Number(0.5))
            .unwrap(),
        ".5000"
    );
    assert_eq!(
        decimal("%lu2%pr4%zs4")
            .render(TableCellValue::Number(-0.5))
            .unwrap(),
        "-.5000"
    );
    assert_eq!(
        decimal("%lu2%pr4%zs8")
            .render(TableCellValue::Number(12.5))
            .unwrap(),
        "12.5"
    );
    assert_eq!(
        decimal("%lu2%pr4%zs8")
            .render(TableCellValue::Number(30.0))
            .unwrap(),
        "30"
    );
    assert_eq!(
        decimal("%lu2%pr4%zs12")
            .render(TableCellValue::Number(0.5))
            .unwrap(),
        ".5"
    );
    assert_eq!(
        decimal("%lu2%pr4%zs12")
            .render(TableCellValue::Number(0.0))
            .unwrap(),
        "0"
    );
    assert_eq!(
        decimal("%lu2%pr4%zs12")
            .render(TableCellValue::Number(-0.5))
            .unwrap(),
        "-.5"
    );
}

#[test]
fn decimal_separators_suffix_prefix_and_conversion_factor() {
    assert_eq!(
        decimal("%lu2%pr2%th32")
            .render(TableCellValue::Number(1234567.89))
            .unwrap(),
        "1 234 567.89"
    );
    assert_eq!(
        decimal("%lu2%pr2%ds44%th46")
            .render(TableCellValue::Number(1234567.89))
            .unwrap(),
        "1.234.567,89"
    );
    assert_eq!(
        decimal("%lu2%pr2%ps[Total: , units]")
            .render(TableCellValue::Number(1234.5))
            .unwrap(),
        "Total: 1234.50 units"
    );
    assert_eq!(
        decimal("%lu2%pr2%ps[, kg]")
            .render(TableCellValue::Number(12.5))
            .unwrap(),
        "12.50 kg"
    );
    assert_eq!(
        decimal("%lu2%pr2%ps[USD ]")
            .render(TableCellValue::Number(12.5))
            .unwrap(),
        "USD 12.50"
    );
    assert_eq!(
        decimal("%lu2%pr2%ct8[0.001]")
            .render(TableCellValue::Number(2500.0))
            .unwrap(),
        "2.50"
    );
    assert_eq!(
        decimal("%lu2%pr2%th32")
            .render(TableCellValue::Number(-1234567.0))
            .unwrap(),
        "-1 234 567.00"
    );
    // Order of the codes does not change the result; only the documented
    // subset is accepted.
    assert_eq!(
        decimal("%ps[Total: , units]%th32%pr2%lu2")
            .render(TableCellValue::Number(1234.5))
            .unwrap(),
        "Total: 1 234.50 units"
    );
}

#[test]
fn whole_number_subset() {
    assert_eq!(
        whole("%lu2").render(TableCellValue::Integer(42)).unwrap(),
        "42"
    );
    assert_eq!(
        whole("%lu2").render(TableCellValue::Integer(-42)).unwrap(),
        "-42"
    );
    assert_eq!(
        whole("%lu2%th32")
            .render(TableCellValue::Integer(1234567))
            .unwrap(),
        "1 234 567"
    );
    assert_eq!(
        whole("%lu2%ps[#,-]")
            .render(TableCellValue::Integer(42))
            .unwrap(),
        "#42-"
    );
    assert_eq!(
        whole("%lu2").render(TableCellValue::Number(42.0)).unwrap(),
        "42"
    );
    assert_eq!(
        reason(&whole("%lu2"), TableCellValue::Number(42.5)),
        TableFormatReason::ValueNotRenderableForDataType
    );
    assert_eq!(
        reason(&whole("%lu2%pr0"), TableCellValue::Integer(1)),
        TableFormatReason::FormatCodeNotAllowedForDataType
    );
    assert_eq!(
        reason(&whole("%lu2%ct8[2]"), TableCellValue::Integer(1)),
        TableFormatReason::FormatCodeNotAllowedForDataType
    );
    assert_eq!(
        reason(&whole("%lu2%zs8"), TableCellValue::Integer(1)),
        TableFormatReason::FormatCodeNotAllowedForDataType
    );
    assert_eq!(
        reason(&whole("%lu2%ds44"), TableCellValue::Integer(1)),
        TableFormatReason::FormatCodeNotAllowedForDataType
    );
}

#[test]
fn text_and_general_types_accept_only_their_own_values() {
    let text = TableCellFormat::new("Text", "Unitless", "");
    assert_eq!(text.render(TableCellValue::Text("label")).unwrap(), "label");
    assert_eq!(text.render(TableCellValue::Empty).unwrap(), "");
    assert_eq!(
        reason(&text, TableCellValue::Number(1.0)),
        TableFormatReason::ValueNotRenderableForDataType
    );
    assert_eq!(
        reason(&text, TableCellValue::Integer(1)),
        TableFormatReason::ValueNotRenderableForDataType
    );
    assert_eq!(
        reason(
            &TableCellFormat::new("Text", "Unitless", "%lu2"),
            TableCellValue::Text("x")
        ),
        TableFormatReason::FormatNotAllowed
    );
    assert_eq!(
        reason(
            &TableCellFormat::new("General", "Unitless", "%lu2"),
            TableCellValue::Text("x")
        ),
        TableFormatReason::FormatNotAllowed
    );
}

#[test]
fn unit_type_must_match_the_data_type() {
    assert_eq!(
        reason(
            &TableCellFormat::new("Text", "Distance", ""),
            TableCellValue::Text("x")
        ),
        TableFormatReason::DataTypeUnitMismatch
    );
    assert_eq!(
        reason(
            &TableCellFormat::new("Decimal Number", "Currency", "%lu2%pr2"),
            TableCellValue::Number(1.0)
        ),
        TableFormatReason::DataTypeUnitMismatch
    );
    assert_eq!(
        reason(
            &TableCellFormat::new("General", "Distance", ""),
            TableCellValue::Text("x")
        ),
        TableFormatReason::DataTypeUnitMismatch
    );
    // Distance/Area/Volume are accepted for Decimal Number; an empty unit
    // token means Unitless.
    for unit in ["Distance", "Area", "Volume", ""] {
        let format = TableCellFormat::new("Decimal Number", unit, "%lu2%pr2");
        assert_eq!(format.render(TableCellValue::Number(1.5)).unwrap(), "1.50");
    }
    let percentage = TableCellFormat::new("Percentage", "Percentage", "");
    assert_eq!(
        reason(&percentage, TableCellValue::Number(0.5)),
        TableFormatReason::UnsupportedDataType
    );
}

#[test]
fn unknown_and_conflicting_format_codes_are_refused_with_the_stable_code() {
    let cases: &[(&str, TableFormatReason)] = &[
        ("%lu2%pr2%xx", TableFormatReason::UnknownFormatCode),
        ("%lu3%pr2", TableFormatReason::UnsupportedFormatCode),
        ("%lu1%pr2", TableFormatReason::UnsupportedFormatCode),
        ("%lu2%pr9", TableFormatReason::InvalidPrecision),
        ("%lu2%pr2%dl", TableFormatReason::UnknownFormatCode),
        ("%lu2", TableFormatReason::MissingPrecisionCode),
        ("%pr2", TableFormatReason::MissingLinearCode),
        ("%lu2%pr2%pr3", TableFormatReason::DuplicateFormatCode),
        ("%lu2%lu2%pr2", TableFormatReason::DuplicateFormatCode),
        ("literal%lu2%pr2", TableFormatReason::UnexpectedLiteral),
        (
            "%lu2%pr2%ps[unterminated",
            TableFormatReason::MalformedFormatCode,
        ),
        ("%lu2%pr2%ps", TableFormatReason::MalformedFormatCode),
        ("%lu2%pr2%ct8", TableFormatReason::MalformedFormatCode),
        (
            "%lu2%pr2%ct8[abc]",
            TableFormatReason::InvalidConversionFactor,
        ),
        (
            "%lu2%pr2%ct8[0]",
            TableFormatReason::InvalidConversionFactor,
        ),
        ("%lu2%pr2%ct1", TableFormatReason::UnsupportedFormatCode),
        ("%lu2%pr2%zs1", TableFormatReason::UnsupportedFormatCode),
        ("%lu2%pr2%zs5", TableFormatReason::InvalidZeroSuppression),
        ("%lu2%pr2%zs4%zs8", TableFormatReason::DuplicateFormatCode),
        ("%lu2%pr2%ds200", TableFormatReason::InvalidSeparator),
        ("%lu2%pr2%th31", TableFormatReason::InvalidSeparator),
        ("%lu2%pr2%th32%th46", TableFormatReason::DuplicateFormatCode),
        (
            "%lu2%pr2%ps[a,b]%ps[c,d]",
            TableFormatReason::DuplicateFormatCode,
        ),
    ];
    for (format_string, expected) in cases {
        let format = decimal(format_string);
        assert_eq!(
            reason(&format, TableCellValue::Number(1.0)),
            *expected,
            "format `{format_string}`"
        );
    }
}

#[test]
fn empty_value_still_validates_the_triple_but_renders_empty() {
    let valid = decimal("%lu2%pr2");
    assert_eq!(valid.render(TableCellValue::Empty).unwrap(), "");
    let invalid = decimal("%lu2%pr2%xx");
    assert_eq!(
        reason(&invalid, TableCellValue::Empty),
        TableFormatReason::UnknownFormatCode
    );
    let unsupported = TableCellFormat::new("Percentage", "Percentage", "");
    assert_eq!(unsupported.render(TableCellValue::Empty).unwrap(), "");
}

#[test]
fn non_finite_numbers_are_refused() {
    assert_eq!(
        reason(&decimal("%lu2%pr2"), TableCellValue::Number(f64::NAN)),
        TableFormatReason::NonFiniteValue
    );
    assert_eq!(
        reason(&decimal("%lu2%pr2"), TableCellValue::Number(f64::INFINITY)),
        TableFormatReason::NonFiniteValue
    );
    assert_eq!(
        reason(&whole("%lu2"), TableCellValue::Number(f64::NAN)),
        TableFormatReason::NonFiniteValue
    );
    assert_eq!(
        reason(
            &TableCellFormat::general(),
            TableCellValue::Number(f64::NEG_INFINITY)
        ),
        TableFormatReason::NonFiniteValue
    );
    // A conversion factor that overflows the value is refused too.
    assert_eq!(
        reason(
            &decimal("%lu2%pr2%ct8[1e308]"),
            TableCellValue::Number(1e308)
        ),
        TableFormatReason::NonFiniteValue
    );
}

#[test]
fn recognised_but_unrendered_data_types_are_explicitly_unsupported() {
    for (data_type, unit) in [
        ("Percentage", "Percentage"),
        ("Currency", "Currency"),
        ("Date", "Unitless"),
        ("Angle", "Angle"),
        ("Point", "Unitless"),
    ] {
        let format = TableCellFormat::new(data_type, unit, "");
        assert_eq!(
            reason(&format, TableCellValue::Number(1.0)),
            TableFormatReason::UnsupportedDataType,
            "{data_type}"
        );
        // Stored verbatim; no normalisation on read back.
        assert_eq!(format.data_type, data_type);
        assert_eq!(format.unit_type, unit);
    }
}
