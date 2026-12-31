#![allow(unused_imports, unused_macros)]
use super::*;

/// Review N1: `DIMLUNIT`/`DIMDSEP` drive the drawn text (they live in the
/// entity snapshot), so the exported DIMSTYLE record must carry the snapshot's
/// values, not the DB table's. Here the snapshot uses `,` (44) and architectural
/// (4) against a table `Standard` of `.` (46) and decimal (2). Since Round 59
/// architectural units are rendered (not a decimal degradation): 42 inches is
/// `3'-6"`, and `DIMDSEP` only reaches decimal components, so this case pins
/// the DIMLUNIT snapshot value rather than the separator.
#[test]
pub(crate) fn dimension_dimstyle_record_writes_the_snapshot_dimlunit_and_dimdsep() {
    let mut style = style_values();
    style.decimals = 2;
    style.decimal_separator = 44; // ','
    style.linear_unit_format = 4; // architectural
    let dimension =
        DimensionGeometry::synthesized(aligned_definition(), "Standard".to_string(), style, None)
            .expect("synthesized");

    // The drawn text is the architectural rendering of the snapshot DIMLUNIT.
    let drawn = dimension
        .display()
        .iter()
        .find_map(|child| match child {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .expect("text child");
    assert_eq!(drawn, "3'-6\"", "the drawn text uses the snapshot DIMLUNIT");

    let (bytes, _report) = export_one(SemanticGeometry::Dimension(Box::new(dimension)));
    let document = DxfReader::from_reader(Cursor::new(bytes))
        .unwrap()
        .read()
        .unwrap();
    let record = document
        .dim_styles
        .get("Standard")
        .expect("the DIMSTYLE record is written");
    assert_eq!(
        record.dimdsep, 44,
        "DIMDSEP must be the snapshot's value, not the table's 46"
    );
    assert_eq!(
        record.dimlunit, 4,
        "DIMLUNIT must be the snapshot's value, not the table's 2"
    );
}
/// Review N2: a uniform scale scales the style snapshot's sizes, so the exported
/// DIMSTYLE record's `DIMTXT`/`DIMASZ` match the scaled display rather than the
/// pre-scale sizes (a re-import would otherwise render `1/k` text and arrows).
#[test]
pub(crate) fn uniform_scale_scales_the_exported_dimstyle_sizes() {
    let dimension = DimensionGeometry::synthesized(
        aligned_definition(),
        "Standard".to_string(),
        style_values(),
        None,
    )
    .expect("synthesized");
    let scaled = dimension
        .transformed(&Transform3::scale(3.0))
        .expect("scaled");

    // The scaled display's text height is 3 * 2.5 = 7.5, and so is the snapshot.
    let height = scaled
        .display()
        .iter()
        .find_map(|child| match child {
            SemanticGeometry::Text { height, .. } => Some(*height),
            _ => None,
        })
        .expect("text child");
    assert!((height - 7.5).abs() < 1e-9, "scaled text height = {height}");
    assert!((scaled.style().text_height - 7.5).abs() < 1e-9);
    assert!((scaled.style().arrow_size - 7.5).abs() < 1e-9);

    let (bytes, _report) = export_one(SemanticGeometry::Dimension(Box::new(scaled)));
    let document = DxfReader::from_reader(Cursor::new(bytes))
        .unwrap()
        .read()
        .unwrap();
    let record = document
        .dim_styles
        .get("Standard")
        .expect("the DIMSTYLE record is written");
    assert!(
        (record.dimtxt - 7.5).abs() < 1e-9,
        "DIMTXT must match the scaled display: {}",
        record.dimtxt
    );
    assert!(
        (record.dimasz - 7.5).abs() < 1e-9,
        "DIMASZ must match the scaled display: {}",
        record.dimasz
    );
}
/// Review N4: the export report is not silent about the pinned-Standard fallback
/// (a style name absent from the table), the `DIMLUNIT` degradation, or the
/// declared NOT-IMPLEMENTED variables written as `DimStyle::new` neutrals.
#[test]
pub(crate) fn dimension_export_report_declares_the_style_fallbacks() {
    let mut style = style_values();
    style.linear_unit_format = 6; // Windows desktop: declared degradation
    let dimension =
        DimensionGeometry::synthesized(aligned_definition(), "Unlisted".to_string(), style, None)
            .expect("synthesized");
    let (_bytes, report) = export_one(SemanticGeometry::Dimension(Box::new(dimension)));
    let text = report
        .entries
        .iter()
        .filter(|e| e.code == "export.converted.dimension")
        .map(|e| e.message.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        text.contains("not in the table"),
        "the pinned-Standard fallback must be declared: {text}"
    );
    assert!(
        text.contains("DIMLUNIT"),
        "the DIMLUNIT degradation must be declared: {text}"
    );
    assert!(
        text.contains("NOT-IMPLEMENTED"),
        "the NOT-IMPLEMENTED variables must be declared: {text}"
    );
}
