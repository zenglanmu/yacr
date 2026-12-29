//! Document-level area color scheme (`tables/color-schemes.json`, minor 104).
//!
//! One whole-slot write is one revision with only `TableKind::ColorScheme`
//! dirty; an identical write is refused as `colorscheme.no_change`; the
//! snapshot writes the table only when a scheme exists; and the strict row
//! codec refuses malformed, extra, unsorted or duplicate rows instead of
//! dropping the scheme.

use cad_domain::{DatabaseId, DocumentIdentity, Revision, TransactionId, UnitContext};

use super::*;

fn empty_db() -> DrawingDatabase {
    DrawingDatabaseBuilder::new(DatabaseId(1))
        .finish()
        .expect("an empty database")
}

fn rule(label: &str, min: f64, max: f64, color: &str) -> ColorSchemeRule {
    ColorSchemeRule::new(label, min, max, color).expect("valid rule")
}

fn scheme(rules: Vec<ColorSchemeRule>) -> ColorScheme {
    ColorScheme::new("Area", rules).expect("valid scheme")
}

fn snapshot(db: &DrawingDatabase) -> DocumentSnapshot {
    db.snapshot(
        UnitContext::drawing_units(),
        DocumentIdentity::Temporary(1),
        Vec::new(),
        db.revision(),
    )
    .expect("snapshot")
}

#[test]
fn an_empty_document_has_no_color_scheme_table() {
    let db = empty_db();
    assert_eq!(db.color_schemes(), None);
    let snapshot = snapshot(&db);
    assert!(!snapshot.has_color_scheme());
    assert!(snapshot.tables.get(TableKind::ColorScheme).is_none());
}

#[test]
fn a_color_scheme_write_is_one_revision_and_one_table_dirty_mark() {
    let mut db = empty_db();
    let before = db.revision();
    let next = scheme(vec![rule("Small", 0.0, 10.0, "#3c6e9a")]);
    let changes = db
        .apply_color_scheme(next.clone(), TransactionId(1), "COLORSCHEME")
        .expect("apply");
    assert_eq!(db.revision(), Revision(before.0 + 1));
    assert_eq!(changes.before, before);
    assert_eq!(changes.after, db.revision());
    assert!(changes.changes.is_empty(), "no geometry row moved");
    assert!(changes.scope.tables.contains(&TableKind::ColorScheme));
    assert!(!changes.scope.header);
    assert_eq!(db.color_schemes(), Some(next));
}

#[test]
fn a_color_scheme_round_trips_through_the_snapshot() {
    let mut db = empty_db();
    let next = scheme(vec![
        rule("Small", 0.0, 10.0, "#3c6e9a"),
        rule("Large", 10.0, 100.0, "ff0000"),
    ]);
    db.apply_color_scheme(next.clone(), TransactionId(1), "COLORSCHEME")
        .unwrap();
    let snapshot = snapshot(&db);
    assert!(snapshot.has_color_scheme());
    let rows = snapshot
        .tables
        .get(TableKind::ColorScheme)
        .expect("table entry");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["name"], serde_json::json!("Area"));
    assert_eq!(
        rows[0]["rules"],
        serde_json::json!([
            { "label": "Small", "min": 0.0, "max": 10.0, "color": "#3C6E9A" },
            { "label": "Large", "min": 10.0, "max": 100.0, "color": "#FF0000" }
        ])
    );
    let loaded = DrawingDatabase::from_snapshot(&snapshot).unwrap();
    assert_eq!(loaded.color_schemes(), Some(next));
}

#[test]
fn an_identical_write_is_refused_and_writes_nothing() {
    let mut db = empty_db();
    let next = scheme(vec![rule("Small", 0.0, 10.0, "#3C6E9A")]);
    db.apply_color_scheme(next.clone(), TransactionId(1), "COLORSCHEME")
        .unwrap();
    let revision = db.revision();
    let error = db
        .apply_color_scheme(next, TransactionId(2), "same")
        .expect_err("the scheme is already this scheme");
    assert!(
        format!("{error:?}").contains("colorscheme.no_change"),
        "{error:?}"
    );
    assert_eq!(db.revision(), revision);
}

#[test]
fn a_patch_replays_the_whole_slot_with_its_sides_swapped() {
    let mut db = empty_db();
    let next = scheme(vec![rule("Small", 0.0, 10.0, "#3C6E9A")]);
    let patch = ColorSchemePatch {
        before: None,
        after: Some(next.clone()),
    };
    db.apply_color_scheme_patches(
        std::slice::from_ref(&patch),
        TransactionId(1),
        "COLORSCHEME",
    )
    .unwrap();
    assert_eq!(db.color_schemes(), Some(next));
    db.apply_color_scheme_patches(
        std::slice::from_ref(&patch.inverse()),
        TransactionId(2),
        "undo",
    )
    .unwrap();
    assert_eq!(db.color_schemes(), None);
    let revision = db.revision();
    let error = db
        .apply_color_scheme_patches(
            std::slice::from_ref(&patch.inverse()),
            TransactionId(3),
            "stale",
        )
        .expect_err("the patch's before side is the scheme, not None");
    assert!(
        format!("{error:?}").contains("colorscheme.stale_patch"),
        "{error:?}"
    );
    assert_eq!(db.revision(), revision);
    db.apply_color_scheme_patches(&[], TransactionId(4), "empty")
        .expect_err("a color scheme step carries exactly one patch");
}

#[test]
fn invalid_records_are_refused() {
    for label in ["", "   ", "bad\nname"] {
        let error = ColorSchemeRule::new(label, 0.0, 10.0, "#3C6E9A").expect_err("invalid label");
        assert!(
            format!("{error:?}").contains("colorscheme.label"),
            "{label:?}: {error:?}"
        );
    }
    let too_long = "a".repeat(33);
    let error = ColorSchemeRule::new(&too_long, 0.0, 10.0, "#3C6E9A").expect_err("too long");
    assert!(
        format!("{error:?}").contains("colorscheme.label"),
        "{error:?}"
    );
    for min in [-1.0, f64::NAN, f64::INFINITY, 1_000_000_000.1] {
        let error = ColorSchemeRule::new("Small", min, 10.0, "#3C6E9A").expect_err("bad min");
        assert!(
            format!("{error:?}").contains("colorscheme.min"),
            "{min}: {error:?}"
        );
    }
    for (min, max) in [
        (5.0, 5.0),
        (6.0, 5.0),
        (0.0, f64::NAN),
        (0.0, f64::INFINITY),
    ] {
        let error = ColorSchemeRule::new("Small", min, max, "#3C6E9A").expect_err("bad max");
        assert!(
            format!("{error:?}").contains("colorscheme.max"),
            "{min}..{max}: {error:?}"
        );
    }
    for color in ["blue", "#12345", "#GGGGGG", "1234567"] {
        let error = ColorSchemeRule::new("Small", 0.0, 10.0, color).expect_err("bad color");
        assert!(
            format!("{error:?}").contains("colorscheme.color"),
            "{color:?}: {error:?}"
        );
    }
    // Labels are stored trimmed and colors normalized.
    let stored = rule("  Small  ", 0.0, 10.0, "3c6e9a");
    assert_eq!(stored.label, "Small");
    assert_eq!(stored.color, "#3C6E9A");
    // Duplicate labels, an empty rule list and another scheme name are refused.
    let duplicate = ColorScheme::new(
        "Area",
        vec![
            rule("Small", 0.0, 10.0, "#3C6E9A"),
            rule("Small", 10.0, 20.0, "#FF0000"),
        ],
    )
    .expect_err("duplicate label");
    assert!(
        format!("{duplicate:?}").contains("colorscheme.label"),
        "{duplicate:?}"
    );
    assert!(ColorScheme::new("Area", Vec::new()).is_err());
    assert!(ColorScheme::new("Floor", vec![rule("Small", 0.0, 10.0, "#3C6E9A")]).is_err());
}

#[test]
fn rules_sort_by_min_then_label_and_first_match_wins() {
    let scheme = scheme(vec![
        rule("Medium", 10.0, 20.0, "#00FF00"),
        rule("Zeta", 0.0, 10.0, "#0000FF"),
        rule("Small", 0.0, 10.0, "#3C6E9A"),
        rule("Wide", 0.0, 30.0, "#FF0000"),
    ]);
    let labels: Vec<&str> = scheme.rules.iter().map(|r| r.label.as_str()).collect();
    assert_eq!(labels, ["Small", "Wide", "Zeta", "Medium"]);
    // Rules may overlap: the first rule in `(min, label)` order that contains
    // the area wins, even when a later rule would also match. `Wide` (0..30)
    // sits between `Small` and `Medium`, so 10 and 20 are both red even though
    // `Medium` (10..20) contains 10 as well.
    assert_eq!(scheme.rule_color_for_area(0.0), Some([0x3C, 0x6E, 0x9A]));
    assert_eq!(scheme.rule_color_for_area(9.999), Some([0x3C, 0x6E, 0x9A]));
    assert_eq!(scheme.rule_color_for_area(10.0), Some([0xFF, 0x00, 0x00]));
    assert_eq!(scheme.rule_color_for_area(20.0), Some([0xFF, 0x00, 0x00]));
    assert_eq!(scheme.rule_color_for_area(29.999), Some([0xFF, 0x00, 0x00]));
    assert_eq!(scheme.rule_color_for_area(30.0), None);
    // No scheme / no matching rule -> None (the legend falls back to palette).
}

#[test]
fn half_open_ranges_use_the_next_rule_at_the_max_boundary() {
    let scheme = scheme(vec![
        rule("Large", 10.0, 20.0, "#FF0000"),
        rule("Small", 0.0, 10.0, "#3C6E9A"),
    ]);
    let labels: Vec<&str> = scheme.rules.iter().map(|r| r.label.as_str()).collect();
    assert_eq!(labels, ["Small", "Large"]);
    // Half-open [min, max): an area exactly at max belongs to the next rule.
    assert_eq!(scheme.rule_color_for_area(0.0), Some([0x3C, 0x6E, 0x9A]));
    assert_eq!(scheme.rule_color_for_area(9.999), Some([0x3C, 0x6E, 0x9A]));
    assert_eq!(scheme.rule_color_for_area(10.0), Some([0xFF, 0x00, 0x00]));
    assert_eq!(scheme.rule_color_for_area(19.999), Some([0xFF, 0x00, 0x00]));
    assert_eq!(scheme.rule_color_for_area(20.0), None);
}

#[test]
fn malformed_extra_duplicate_or_unsorted_rows_are_refused() {
    let mut db = empty_db();
    let next = scheme(vec![
        rule("Small", 0.0, 10.0, "#3C6E9A"),
        rule("Large", 10.0, 100.0, "#FF0000"),
    ]);
    db.apply_color_scheme(next, TransactionId(1), "COLORSCHEME")
        .unwrap();
    let row = snapshot(&db).tables.get(TableKind::ColorScheme).unwrap()[0].clone();

    let mut two_rows = snapshot(&db);
    two_rows
        .tables
        .set(TableKind::ColorScheme, vec![row.clone(), row.clone()]);
    let error = DrawingDatabase::from_snapshot(&two_rows).expect_err("two rows");
    assert!(
        format!("{error:?}").contains("tables/color-schemes.json"),
        "{error:?}"
    );

    let mut empty_table = snapshot(&db);
    empty_table.tables.set(TableKind::ColorScheme, Vec::new());
    let error = DrawingDatabase::from_snapshot(&empty_table).expect_err("empty table");
    assert!(
        format!("{error:?}").contains("tables/color-schemes.json"),
        "{error:?}"
    );

    let mut extra = snapshot(&db);
    let mut bad_row = row.clone();
    bad_row
        .as_object_mut()
        .unwrap()
        .insert("extra".into(), serde_json::json!(1));
    extra.tables.set(TableKind::ColorScheme, vec![bad_row]);
    let error = DrawingDatabase::from_snapshot(&extra).expect_err("unknown field");
    assert!(
        format!("{error:?}").contains("tables/color-schemes.json"),
        "{error:?}"
    );

    for (label, bad) in [
        (
            "empty rules",
            serde_json::json!({ "name": "Area", "rules": [] }),
        ),
        (
            "wrong name",
            serde_json::json!({ "name": "Floor", "rules": [
                { "label": "Small", "min": 0.0, "max": 10.0, "color": "#3C6E9A" }
            ] }),
        ),
        (
            "missing rule key",
            serde_json::json!({ "name": "Area", "rules": [
                { "label": "Small", "min": 0.0, "color": "#3C6E9A" }
            ] }),
        ),
        (
            "extra rule key",
            serde_json::json!({ "name": "Area", "rules": [
                { "label": "Small", "min": 0.0, "max": 10.0, "color": "#3C6E9A", "x": 1 }
            ] }),
        ),
        (
            "wrong type",
            serde_json::json!({ "name": "Area", "rules": [
                { "label": "Small", "min": "0", "max": 10.0, "color": "#3C6E9A" }
            ] }),
        ),
        (
            "lowercase stored color",
            serde_json::json!({ "name": "Area", "rules": [
                { "label": "Small", "min": 0.0, "max": 10.0, "color": "#3c6e9a" }
            ] }),
        ),
        (
            "untrimmed label",
            serde_json::json!({ "name": "Area", "rules": [
                { "label": " Small", "min": 0.0, "max": 10.0, "color": "#3C6E9A" }
            ] }),
        ),
        (
            "duplicate label",
            serde_json::json!({ "name": "Area", "rules": [
                { "label": "Small", "min": 0.0, "max": 10.0, "color": "#3C6E9A" },
                { "label": "Small", "min": 10.0, "max": 20.0, "color": "#FF0000" }
            ] }),
        ),
        (
            "unsorted rules",
            serde_json::json!({ "name": "Area", "rules": [
                { "label": "Large", "min": 10.0, "max": 100.0, "color": "#FF0000" },
                { "label": "Small", "min": 0.0, "max": 10.0, "color": "#3C6E9A" }
            ] }),
        ),
        (
            "inverted range",
            serde_json::json!({ "name": "Area", "rules": [
                { "label": "Small", "min": 10.0, "max": 0.0, "color": "#3C6E9A" }
            ] }),
        ),
    ] {
        let mut bad_snapshot = snapshot(&db);
        bad_snapshot.tables.set(TableKind::ColorScheme, vec![bad]);
        let error = DrawingDatabase::from_snapshot(&bad_snapshot)
            .expect_err(&format!("{label} is refused"));
        assert!(
            format!("{error:?}").contains("tables/color-schemes.json"),
            "{label}: {error:?}"
        );
    }
}
