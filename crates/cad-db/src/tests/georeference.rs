//! Document-level georeference (`tables/georeference.json`, minor 117).
//!
//! One whole-slot write is one revision with only `TableKind::Georeference`
//! dirty; an identical write is refused as `georeference.no_change`; the
//! snapshot writes the table only when a georeference exists; clearing clears
//! the slot; and the strict object codec refuses malformed rows instead of
//! defaulting a coordinate system.

use cad_domain::{DatabaseId, DocumentIdentity, Revision, TransactionId, UnitContext};

use super::*;

fn empty_db() -> DrawingDatabase {
    DrawingDatabaseBuilder::new(DatabaseId(1))
        .finish()
        .expect("an empty database")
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

fn sample() -> GeoReference {
    GeoReference {
        is_georeferenced: true,
        kind: Some(GeoReferenceKind::Projected),
        crs_name: Some("S-JTSK / Krovak East North".into()),
        epsg: Some(5514),
        unit: Some("m".into()),
        axes: Some([GeoReferenceAxis::East, GeoReferenceAxis::North]),
        wkt: Some("PROJCS[\"S-JTSK / Krovak East North\"]".into()),
        definition: "<Dictionary/>".into(),
        design_point: [-742_925.25, -1_043_020.5, 0.0],
        reference_point: [-742_900.0, -1_043_000.0, 0.0],
        north_direction: [0.0, 1.0],
        up_direction: [0.0, 0.0, 1.0],
        horizontal_unit_scale: 1.0,
        vertical_unit_scale: 1.0,
        horizontal_units: 6,
        vertical_units: 6,
        scale_estimation_method: 1,
        user_scale_factor: 1.0,
        sea_level_correction: false,
        sea_level_elevation: 0.0,
        coordinate_projection_radius: 0.0,
    }
}

#[test]
fn an_empty_document_has_no_georeference_table() {
    let db = empty_db();
    assert_eq!(db.georeference(), None);
    let snapshot = snapshot(&db);
    assert!(!snapshot.has_georeference());
    assert!(snapshot.tables.get(TableKind::Georeference).is_none());
}

#[test]
fn a_georeference_write_is_one_revision_and_one_table_dirty_mark() {
    let mut db = empty_db();
    let before = db.revision();
    let next = sample();
    let changes = db
        .apply_georeference(Some(next.clone()), TransactionId(1), "georeference")
        .expect("apply");
    assert_eq!(db.revision(), Revision(before.0 + 1));
    assert_eq!(changes.before, before);
    assert_eq!(changes.after, db.revision());
    assert!(changes.changes.is_empty(), "no geometry row moved");
    assert!(changes.scope.tables.contains(&TableKind::Georeference));
    assert_eq!(changes.scope.tables.len(), 1);
    assert!(!changes.scope.header);
    assert_eq!(db.georeference(), Some(next));
}

#[test]
fn a_georeference_round_trips_through_the_snapshot_as_one_object_row() {
    let mut db = empty_db();
    let next = sample();
    db.apply_georeference(Some(next.clone()), TransactionId(1), "georeference")
        .unwrap();
    let snapshot = snapshot(&db);
    assert!(snapshot.has_georeference());
    let rows = snapshot
        .tables
        .get(TableKind::Georeference)
        .expect("georeference rows");
    assert_eq!(rows.len(), 1, "one object row");
    assert_eq!(rows[0], next.to_json());
    let loaded = DrawingDatabase::from_snapshot(&snapshot).expect("load");
    assert_eq!(loaded.georeference(), Some(next));
}

#[test]
fn clearing_the_georeference_removes_the_table() {
    let mut db = empty_db();
    let next = sample();
    db.apply_georeference(Some(next), TransactionId(1), "seed")
        .unwrap();
    let changes = db
        .clear_georeference(TransactionId(2), "clear")
        .expect("clear");
    assert!(changes.scope.tables.contains(&TableKind::Georeference));
    assert_eq!(db.georeference(), None);
    let snapshot = snapshot(&db);
    assert!(!snapshot.has_georeference());
    assert!(snapshot.tables.get(TableKind::Georeference).is_none());
}

#[test]
fn an_identical_write_is_refused_as_no_change() {
    let mut db = empty_db();
    let next = sample();
    db.apply_georeference(Some(next.clone()), TransactionId(1), "seed")
        .unwrap();
    let error = db
        .apply_georeference(Some(next), TransactionId(2), "same")
        .expect_err("identical write refused");
    assert!(
        error.to_string().contains("georeference.no_change"),
        "{error}"
    );
}

#[test]
fn malformed_georeference_rows_are_refused() {
    let mut bad = snapshot(&empty_db());
    bad.tables
        .set(TableKind::Georeference, vec![serde_json::json!({})]);
    assert!(DrawingDatabase::from_snapshot(&bad).is_err());

    let mut bad = snapshot(&empty_db());
    bad.tables.set(
        TableKind::Georeference,
        vec![sample().to_json(), sample().to_json()],
    );
    assert!(DrawingDatabase::from_snapshot(&bad).is_err());

    let mut extra = sample().to_json();
    extra
        .as_object_mut()
        .unwrap()
        .insert("extra".into(), serde_json::json!(true));
    let mut bad = snapshot(&empty_db());
    bad.tables.set(TableKind::Georeference, vec![extra]);
    assert!(DrawingDatabase::from_snapshot(&bad).is_err());
}

#[test]
fn a_whole_slot_patch_replays_both_ways_and_refuses_a_stale_before_side() {
    let mut db = empty_db();
    let before = db.revision();
    let next = sample();
    let forward = GeoReferencePatch {
        before: None,
        after: Some(next.clone()),
    };
    let changes = db
        .apply_georeference_patches(
            std::slice::from_ref(&forward),
            TransactionId(1),
            "GEOGRAPHICLOCATION SET",
        )
        .expect("forward");
    assert_eq!(db.revision(), Revision(before.0 + 1));
    assert_eq!(changes.before, before);
    assert!(changes.changes.is_empty(), "no geometry row moved");
    assert!(changes.scope.tables.contains(&TableKind::Georeference));
    assert_eq!(db.georeference(), Some(next.clone()));

    // A second forward replay is stale (the before side is no longer current).
    let stale = db
        .apply_georeference_patches(std::slice::from_ref(&forward), TransactionId(2), "stale")
        .expect_err("stale replay refused");
    assert!(
        stale.to_string().contains("georeference.stale_patch"),
        "{stale}"
    );
    assert_eq!(db.georeference(), Some(next.clone()));

    // Undo swaps the sides and clears the slot; redo restores it.
    let undo = forward.inverse();
    db.apply_georeference_patches(
        std::slice::from_ref(&undo),
        TransactionId(3),
        "GEOGRAPHICLOCATION SET undo",
    )
    .expect("undo");
    assert_eq!(db.georeference(), None);
    db.apply_georeference_patches(std::slice::from_ref(&forward), TransactionId(4), "redo")
        .expect("redo");
    assert_eq!(db.georeference(), Some(next));

    // A batched or empty patch list is refused before any write.
    let revision = db.revision();
    assert!(db
        .apply_georeference_patches(&[], TransactionId(5), "empty")
        .is_err());
    assert!(db
        .apply_georeference_patches(&[forward.clone(), forward.clone()], TransactionId(5), "two")
        .is_err());
    assert_eq!(db.revision(), revision);
}
