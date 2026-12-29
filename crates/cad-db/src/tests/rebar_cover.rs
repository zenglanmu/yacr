//! Document-level rebar cover settings (`tables/rebar-cover.json`, minor 102).
//!
//! One whole-slot write is one revision with only `TableKind::RebarCover`
//! dirty; an identical write is refused as `cover.no_change`; the snapshot
//! writes the table only when a row exists; and the strict row codec refuses
//! malformed, extra or duplicate rows instead of dropping the setting.

use cad_domain::{DatabaseId, DocumentIdentity, Revision, TransactionId, UnitContext};

use super::*;

fn empty_db() -> DrawingDatabase {
    DrawingDatabaseBuilder::new(DatabaseId(1))
        .finish()
        .expect("an empty database")
}

fn cover(distance: f64, name: &str) -> RebarCover {
    RebarCover::new(distance, name).expect("valid cover")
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
fn an_empty_document_has_no_cover_table() {
    let db = empty_db();
    assert_eq!(db.rebar_cover(), None);
    let snapshot = snapshot(&db);
    assert!(!snapshot.has_rebar_cover());
    assert!(snapshot.tables.get(TableKind::RebarCover).is_none());
}

#[test]
fn a_cover_write_is_one_revision_and_one_table_dirty_mark() {
    let mut db = empty_db();
    let before = db.revision();
    let changes = db
        .apply_rebar_cover(cover(30.0, "Concrete"), TransactionId(1), "COVER")
        .expect("apply");
    assert_eq!(db.revision(), Revision(before.0 + 1));
    assert_eq!(changes.before, before);
    assert_eq!(changes.after, db.revision());
    assert!(changes.changes.is_empty(), "no geometry row moved");
    assert!(changes.scope.tables.contains(&TableKind::RebarCover));
    assert!(!changes.scope.header);
    assert_eq!(db.rebar_cover(), Some(cover(30.0, "Concrete")));
}

#[test]
fn a_cover_write_round_trips_through_the_snapshot() {
    let mut db = empty_db();
    db.apply_rebar_cover(cover(30.0, "Concrete"), TransactionId(1), "COVER")
        .unwrap();
    let snapshot = snapshot(&db);
    assert!(snapshot.has_rebar_cover());
    let rows = snapshot
        .tables
        .get(TableKind::RebarCover)
        .expect("table entry");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["distance"].as_f64(), Some(30.0));
    assert_eq!(rows[0]["name"], serde_json::json!("Concrete"));
    let loaded = DrawingDatabase::from_snapshot(&snapshot).unwrap();
    assert_eq!(loaded.rebar_cover(), Some(cover(30.0, "Concrete")));
}

#[test]
fn an_identical_write_is_refused_and_writes_nothing() {
    let mut db = empty_db();
    db.apply_rebar_cover(cover(30.0, "Concrete"), TransactionId(1), "COVER")
        .unwrap();
    let revision = db.revision();
    let error = db
        .apply_rebar_cover(cover(30.0, "Concrete"), TransactionId(2), "same")
        .expect_err("the record is already this cover");
    assert!(
        format!("{error:?}").contains("cover.no_change"),
        "{error:?}"
    );
    assert_eq!(db.revision(), revision);
}

#[test]
fn a_patch_replays_the_whole_slot_with_its_sides_swapped() {
    let mut db = empty_db();
    let patch = RebarCoverPatch {
        before: None,
        after: Some(cover(30.0, "Concrete")),
    };
    db.apply_rebar_cover_patches(std::slice::from_ref(&patch), TransactionId(1), "COVER")
        .unwrap();
    assert_eq!(db.rebar_cover(), Some(cover(30.0, "Concrete")));
    db.apply_rebar_cover_patches(
        std::slice::from_ref(&patch.inverse()),
        TransactionId(2),
        "undo",
    )
    .unwrap();
    assert_eq!(db.rebar_cover(), None);
    let revision = db.revision();
    let error = db
        .apply_rebar_cover_patches(
            std::slice::from_ref(&patch.inverse()),
            TransactionId(3),
            "stale",
        )
        .expect_err("the patch's before side is the cover record, not None");
    assert!(
        format!("{error:?}").contains("cover.stale_patch"),
        "{error:?}"
    );
    assert_eq!(db.revision(), revision);
    db.apply_rebar_cover_patches(&[], TransactionId(4), "empty")
        .expect_err("a cover step carries exactly one patch");
}

#[test]
fn invalid_records_are_refused() {
    for bad in [0.0, -5.0, f64::NAN, f64::INFINITY, 1_000_000.5] {
        let error = RebarCover::new(bad, "Concrete").expect_err("invalid distance");
        assert!(
            format!("{error:?}").contains("cover.distance"),
            "{bad}: {error:?}"
        );
    }
    for name in ["", "   ", "bad\nname"] {
        let error = RebarCover::new(30.0, name).expect_err("invalid name");
        assert!(
            format!("{error:?}").contains("cover.name"),
            "{name:?}: {error:?}"
        );
    }
    // The command's name bound mirrors `validate_name`'s 64-character cap.
    let too_long = "a".repeat(65);
    let error = RebarCover::new(30.0, too_long.as_str()).expect_err("too long");
    assert!(format!("{error:?}").contains("cover.name"), "{error:?}");
    // A name is stored trimmed.
    assert_eq!(
        RebarCover::new(30.0, "  Concrete  ").unwrap().name,
        "Concrete"
    );
}

#[test]
fn malformed_extra_or_duplicate_rows_are_refused() {
    let mut db = empty_db();
    db.apply_rebar_cover(cover(30.0, "Concrete"), TransactionId(1), "COVER")
        .unwrap();
    let row = snapshot(&db).tables.get(TableKind::RebarCover).unwrap()[0].clone();

    let mut two_rows = snapshot(&db);
    two_rows
        .tables
        .set(TableKind::RebarCover, vec![row.clone(), row.clone()]);
    let error = DrawingDatabase::from_snapshot(&two_rows).expect_err("two rows");
    assert!(
        format!("{error:?}").contains("tables/rebar-cover.json"),
        "{error:?}"
    );

    let mut extra = snapshot(&db);
    let mut bad_row = row.clone();
    bad_row
        .as_object_mut()
        .unwrap()
        .insert("extra".into(), serde_json::json!(1));
    extra.tables.set(TableKind::RebarCover, vec![bad_row]);
    let error = DrawingDatabase::from_snapshot(&extra).expect_err("unknown field");
    assert!(
        format!("{error:?}").contains("tables/rebar-cover.json"),
        "{error:?}"
    );

    let mut wrong_type = snapshot(&db);
    wrong_type.tables.set(
        TableKind::RebarCover,
        vec![serde_json::json!({ "distance": "30", "name": "Concrete" })],
    );
    let error = DrawingDatabase::from_snapshot(&wrong_type).expect_err("wrong type");
    assert!(
        format!("{error:?}").contains("tables/rebar-cover.json"),
        "{error:?}"
    );

    let mut zero = snapshot(&db);
    zero.tables.set(
        TableKind::RebarCover,
        vec![serde_json::json!({ "distance": 0.0, "name": "Concrete" })],
    );
    let error = DrawingDatabase::from_snapshot(&zero).expect_err("zero distance");
    assert!(format!("{error:?}").contains("cover.distance"), "{error:?}");
}

#[test]
fn the_builder_install_path_validates_the_cover() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .set_rebar_cover(Some(cover(25.0, "Default")))
        .expect("valid cover");
    let db = builder.finish().unwrap();
    assert_eq!(db.rebar_cover(), Some(cover(25.0, "Default")));

    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(2));
    let error = builder
        .set_rebar_cover(Some(RebarCover {
            distance: 0.0,
            name: "Concrete".into(),
        }))
        .expect_err("zero distance");
    assert!(format!("{error:?}").contains("cover.distance"), "{error:?}");
}
