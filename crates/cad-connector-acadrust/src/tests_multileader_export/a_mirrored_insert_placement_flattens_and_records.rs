#![allow(unused_imports, unused_macros)]
use super::*;

/// A mirrored insert also flattens. **Observed**: the leader polyline,
/// arrowhead mesh and dogleg line are written (they accept a mirror), while the
/// `Text` child is refused by the domain's mirror guard and recorded as that
/// child's own `export.dropped.transform` outcome — the refusal is not
/// swallowed and the parent is still not a drop.
#[test]
pub(crate) fn a_mirrored_insert_placement_flattens_and_records_the_text_refusal() {
    // A true reflection (determinant -1): x -> 10 - x. `Transform3::from_basis`
    // derives a right-handed Z column, so it cannot express this one.
    let mut mirror = Transform3::identity().matrix;
    mirror[0][0] = -1.0;
    mirror[0][3] = 10.0;
    let db = db_with_block(
        SemanticGeometry::MultiLeader(Box::new(straight_multileader())),
        Transform3 { matrix: mirror },
    );
    let (bytes, report) = export_db(&db);
    let all = records(&pairs(&bytes));
    let kinds: Vec<&str> = all.iter().map(|(name, _)| name.as_str()).collect();
    assert!(!kinds.contains(&"MULTILEADER"), "{kinds:?}");

    let polylines = bodies(&all, "LWPOLYLINE");
    assert_eq!(polylines.len(), 1, "{kinds:?}");
    // x -> 10 - x: (0,0) -> (10,0), (5,0) -> (5,0), (9,1) -> (1,1).
    assert_eq!(values(polylines[0], 10), vec!["10.0", "5.0", "1.0"]);
    assert_eq!(bodies(&all, "POLYLINE").len(), 1, "{kinds:?}");
    assert_eq!(bodies(&all, "VERTEX").len(), 4, "{kinds:?}");
    assert_eq!(bodies(&all, "LINE").len(), 1, "{kinds:?}");
    // The flat-text domain cannot represent reflected glyphs (ADR 0019 B).
    assert!(bodies(&all, "TEXT").is_empty(), "{kinds:?}");

    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.code == "export.converted.multileader_flattened"),
        "{:?}",
        report.entries
    );
    assert!(
        report.entries.iter().any(|entry| {
            entry.code == "export.dropped.transform" && entry.message.contains("Text")
        }),
        "the text child's own refusal must be recorded: {:?}",
        report.entries
    );
}
