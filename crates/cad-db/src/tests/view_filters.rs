//! Document-level view filters (`tables/view-filters.json`, minor 108).
//!
//! One whole-slot write is one revision with only `TableKind::ViewFilters`
//! dirty; an identical write is refused as `viewfilters.no_change`; the
//! snapshot writes the table only when a table exists; and the strict row-array
//! codec refuses malformed, extra, unsorted, duplicate or empty rows instead of
//! dropping the filters.

use cad_domain::{DatabaseId, DocumentIdentity, Revision, TransactionId, UnitContext};

use super::*;

fn empty_db() -> DrawingDatabase {
    DrawingDatabaseBuilder::new(DatabaseId(1))
        .finish()
        .expect("an empty database")
}

fn filter(name: &str, category: &str) -> ViewFilter {
    ViewFilter::new(name, category).expect("valid filter")
}

fn table(filters: Vec<ViewFilter>) -> ViewFilters {
    ViewFilters::new(filters).expect("valid table")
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
fn an_empty_document_has_no_view_filter_table() {
    let db = empty_db();
    assert_eq!(db.view_filters(), None);
    let snapshot = snapshot(&db);
    assert!(!snapshot.has_view_filters());
    assert!(snapshot.tables.get(TableKind::ViewFilters).is_none());
}

#[test]
fn a_view_filter_write_is_one_revision_and_one_table_dirty_mark() {
    let mut db = empty_db();
    let before = db.revision();
    let next = table(vec![filter("Walls only", "IfcWall")]);
    let changes = db
        .apply_view_filters(next.clone(), TransactionId(1), "VIEWFILTER ADD")
        .expect("apply");
    assert_eq!(db.revision(), Revision(before.0 + 1));
    assert_eq!(changes.before, before);
    assert_eq!(changes.after, db.revision());
    assert!(changes.changes.is_empty(), "no geometry row moved");
    assert!(changes.scope.tables.contains(&TableKind::ViewFilters));
    assert!(!changes.scope.header);
    assert_eq!(db.view_filters(), Some(next));
}

#[test]
fn a_view_filter_table_round_trips_through_the_snapshot() {
    let mut db = empty_db();
    let next = table(vec![
        filter("Walls only", "IfcWall"),
        filter("Everything", "*"),
    ]);
    db.apply_view_filters(next.clone(), TransactionId(1), "VIEWFILTER ADD")
        .unwrap();
    let snapshot = snapshot(&db);
    assert!(snapshot.has_view_filters());
    let rows = snapshot
        .tables
        .get(TableKind::ViewFilters)
        .expect("table entry");
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[0],
        serde_json::json!({ "name": "Everything", "category": "*" })
    );
    assert_eq!(
        rows[1],
        serde_json::json!({ "name": "Walls only", "category": "IfcWall" })
    );
    let loaded = DrawingDatabase::from_snapshot(&snapshot).unwrap();
    assert_eq!(loaded.view_filters(), Some(next));
}

#[test]
fn a_view_filter_table_is_sorted_by_name() {
    let table = table(vec![filter("Zeta", "IfcWall"), filter("Alpha", "*")]);
    let names: Vec<&str> = table.filters.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["Alpha", "Zeta"]);
}

#[test]
fn an_identical_write_is_refused_and_writes_nothing() {
    let mut db = empty_db();
    let next = table(vec![filter("Walls only", "IfcWall")]);
    db.apply_view_filters(next.clone(), TransactionId(1), "VIEWFILTER ADD")
        .unwrap();
    let revision = db.revision();
    let error = db
        .apply_view_filters(next, TransactionId(2), "same")
        .expect_err("the table is already this table");
    assert!(
        format!("{error:?}").contains("viewfilters.no_change"),
        "{error:?}"
    );
    assert_eq!(db.revision(), revision);
}

#[test]
fn a_patch_replays_the_whole_slot_with_its_sides_swapped() {
    let mut db = empty_db();
    let next = table(vec![filter("Walls only", "IfcWall")]);
    let patch = ViewFiltersPatch {
        before: None,
        after: Some(next.clone()),
    };
    db.apply_view_filters_patches(
        std::slice::from_ref(&patch),
        TransactionId(1),
        "VIEWFILTER ADD",
    )
    .expect("forward");
    assert_eq!(db.view_filters(), Some(next.clone()));
    let after_forward = db.revision();
    db.apply_view_filters_patches(
        std::slice::from_ref(&patch.inverse()),
        TransactionId(2),
        "undo",
    )
    .expect("inverse");
    assert_eq!(db.view_filters(), None);
    assert_eq!(db.revision(), Revision(after_forward.0 + 1));
    // Redo is the ordinary forward replay: before (None) is the current slot.
    db.apply_view_filters_patches(std::slice::from_ref(&patch), TransactionId(3), "redo")
        .expect("redo");
    assert_eq!(db.view_filters(), Some(next.clone()));
    // Replaying the same forward patch now that the slot already holds its
    // after side is stale: before (None) no longer matches the table.
    let revision = db.revision();
    let stale = db
        .apply_view_filters_patches(
            std::slice::from_ref(&patch),
            TransactionId(4),
            "already applied",
        )
        .expect_err("stale before slot");
    assert!(
        format!("{stale:?}").contains("viewfilters.stale_patch"),
        "{stale:?}"
    );
    assert_eq!(db.revision(), revision);
    assert_eq!(db.view_filters(), Some(next));
}

#[test]
fn the_builder_installs_a_decoded_table() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    let next = table(vec![filter("Walls only", "IfcWall")]);
    builder
        .set_view_filters(Some(next.clone()))
        .expect("builder setter");
    let db = builder.finish().expect("finish");
    assert_eq!(db.view_filters(), Some(next));
}

#[test]
fn a_filter_matches_its_category_case_insensitively_and_wildcard_matches_all() {
    let walls = filter("Walls only", "IfcWall");
    assert!(walls.matches_category(Some("IfcWall")));
    assert!(walls.matches_category(Some("ifcwall")));
    assert!(walls.matches_category(Some("IFCWALL")));
    assert!(!walls.matches_category(Some("IfcDoor")));
    assert!(!walls.matches_category(None));

    let everything = filter("Everything", "*");
    assert!(everything.matches_category(Some("IfcWall")));
    assert!(everything.matches_category(None));
}

#[test]
fn malformed_view_filter_rows_are_refused() {
    let mut db = empty_db();
    let next = table(vec![filter("Walls only", "IfcWall")]);
    db.apply_view_filters(next, TransactionId(1), "seed")
        .unwrap();
    let db_snapshot = snapshot(&db);
    let row = db_snapshot.tables.get(TableKind::ViewFilters).unwrap()[0].clone();

    let mut empty_table = snapshot(&db);
    empty_table.tables.set(TableKind::ViewFilters, Vec::new());
    let error = DrawingDatabase::from_snapshot(&empty_table).expect_err("empty table");
    assert!(
        format!("{error:?}").contains("tables/view-filters.json"),
        "{error:?}"
    );

    let mut extra = snapshot(&db);
    let mut bad_row = row.clone();
    bad_row
        .as_object_mut()
        .unwrap()
        .insert("extra".into(), serde_json::json!(1));
    extra.tables.set(TableKind::ViewFilters, vec![bad_row]);
    let error = DrawingDatabase::from_snapshot(&extra).expect_err("unknown field");
    assert!(
        format!("{error:?}").contains("tables/view-filters.json"),
        "{error:?}"
    );

    let good = serde_json::json!({ "name": "Plan", "category": "IfcWall" });
    for (label, bad) in [
        ("missing name", serde_json::json!({ "category": "IfcWall" })),
        ("missing category", serde_json::json!({ "name": "Plan" })),
        (
            "non-string name",
            serde_json::json!({ "name": 1, "category": "IfcWall" }),
        ),
        (
            "non-string category",
            serde_json::json!({ "name": "Plan", "category": null }),
        ),
        (
            "blank name",
            serde_json::json!({ "name": "", "category": "IfcWall" }),
        ),
        (
            "untrimmed name",
            serde_json::json!({ "name": " Plan", "category": "IfcWall" }),
        ),
        (
            "control character in name",
            serde_json::json!({ "name": "Pl\u{0007}an", "category": "IfcWall" }),
        ),
        (
            "over-long name",
            serde_json::json!({ "name": "x".repeat(65), "category": "IfcWall" }),
        ),
        (
            "blank category",
            serde_json::json!({ "name": "Plan", "category": "" }),
        ),
        (
            "untrimmed category",
            serde_json::json!({ "name": "Plan", "category": "IfcWall " }),
        ),
        (
            "control character in category",
            serde_json::json!({ "name": "Plan", "category": "Ifc\u{0007}Wall" }),
        ),
        (
            "over-long category",
            serde_json::json!({ "name": "Plan", "category": "c".repeat(65) }),
        ),
        (
            "row is not an object",
            serde_json::json!(["Plan", "IfcWall"]),
        ),
    ] {
        let mut bad_snapshot = snapshot(&db);
        bad_snapshot.tables.set(TableKind::ViewFilters, vec![bad]);
        let error = DrawingDatabase::from_snapshot(&bad_snapshot)
            .expect_err(&format!("{label} is refused"));
        assert!(
            format!("{error:?}").contains("tables/view-filters.json"),
            "{label}: {error:?}"
        );
    }

    for (label, rows) in [
        ("duplicate names", vec![good.clone(), good.clone()]),
        (
            "unsorted names",
            vec![
                serde_json::json!({ "name": "Zeta", "category": "*" }),
                good.clone(),
            ],
        ),
    ] {
        let mut bad_snapshot = snapshot(&db);
        bad_snapshot.tables.set(TableKind::ViewFilters, rows);
        let error = DrawingDatabase::from_snapshot(&bad_snapshot)
            .expect_err(&format!("{label} is refused"));
        assert!(
            format!("{error:?}").contains("tables/view-filters.json"),
            "{label}: {error:?}"
        );
    }
}
