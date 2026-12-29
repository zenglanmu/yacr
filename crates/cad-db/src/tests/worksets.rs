//! Document-level project worksets (`tables/worksets.json`, minor 105).
//!
//! One whole-slot write is one revision with only `TableKind::Worksets` dirty;
//! an identical write is refused as `worksets.no_change`; the snapshot writes
//! the table only when a record exists; the strict row codec refuses malformed,
//! extra, duplicate or invalid rows instead of dropping the configuration; and
//! the reload path may only rewind the revision (never move it forward).

use std::collections::BTreeMap;

use cad_domain::{DatabaseId, DocumentIdentity, EntityId, Revision, TransactionId, UnitContext};

use super::*;

fn empty_db() -> DrawingDatabase {
    DrawingDatabaseBuilder::new(DatabaseId(1))
        .finish()
        .expect("an empty database")
}

fn worksets(
    active: &str,
    list: &[&str],
    assignments: &[(u128, &str)],
    synced_revision: u64,
) -> Worksets {
    let assignments: BTreeMap<EntityId, String> = assignments
        .iter()
        .map(|(id, workset)| (EntityId(*id), workset.to_string()))
        .collect();
    Worksets::new(
        active,
        list.iter().map(|name| name.to_string()).collect(),
        assignments,
        synced_revision,
    )
    .expect("valid worksets")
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
fn an_empty_document_has_no_worksets_table() {
    let db = empty_db();
    assert_eq!(db.worksets(), None);
    let snapshot = snapshot(&db);
    assert!(!snapshot.has_worksets());
    assert!(snapshot.tables.get(TableKind::Worksets).is_none());
}

#[test]
fn a_worksets_write_is_one_revision_and_one_table_dirty_mark() {
    let mut db = empty_db();
    let before = db.revision();
    let next = worksets(
        "Architecture",
        &["Main Model", "Architecture"],
        &[(10, "Architecture")],
        0,
    );
    let changes = db
        .apply_worksets(next.clone(), TransactionId(1), "WORKSETS")
        .expect("apply");
    assert_eq!(db.revision(), Revision(before.0 + 1));
    assert_eq!(changes.before, before);
    assert_eq!(changes.after, db.revision());
    assert!(changes.changes.is_empty(), "no geometry row moved");
    assert!(changes.scope.tables.contains(&TableKind::Worksets));
    assert!(!changes.scope.header);
    assert_eq!(db.worksets(), Some(next));
}

#[test]
fn worksets_round_trip_through_the_snapshot() {
    let mut db = empty_db();
    let next = worksets(
        "Architecture",
        &["Main Model", "Architecture"],
        &[(2, "Architecture"), (10, "Main Model")],
        7,
    );
    db.apply_worksets(next.clone(), TransactionId(1), "WORKSETS")
        .unwrap();
    let snapshot = snapshot(&db);
    assert!(snapshot.has_worksets());
    let rows = snapshot
        .tables
        .get(TableKind::Worksets)
        .expect("table entry");
    assert_eq!(rows.len(), 1, "the table is a singleton row");
    assert_eq!(
        rows[0],
        serde_json::json!({
            "active": "Architecture",
            "worksets": ["Main Model", "Architecture"],
            "assignments": { "2": "Architecture", "10": "Main Model" },
            "synced_revision": 7
        })
    );
    let loaded = DrawingDatabase::from_snapshot(&snapshot).unwrap();
    assert_eq!(loaded.worksets(), Some(next));
}

#[test]
fn an_identical_write_is_refused_and_writes_nothing() {
    let mut db = empty_db();
    let next = worksets("Main Model", &["Main Model"], &[], 0);
    db.apply_worksets(next.clone(), TransactionId(1), "WORKSETS")
        .unwrap();
    let revision = db.revision();
    let error = db
        .apply_worksets(next, TransactionId(2), "same")
        .expect_err("the worksets are already these worksets");
    assert!(
        format!("{error:?}").contains("worksets.no_change"),
        "{error:?}"
    );
    assert_eq!(db.revision(), revision);
}

#[test]
fn a_patch_replays_the_whole_slot_with_its_sides_swapped() {
    let mut db = empty_db();
    let next = worksets("Main Model", &["Main Model"], &[(1, "Main Model")], 0);
    let patch = WorksetsPatch {
        before: None,
        after: Some(next.clone()),
    };
    db.apply_worksets_patches(std::slice::from_ref(&patch), TransactionId(1), "WORKSETS")
        .unwrap();
    assert_eq!(db.worksets(), Some(next));
    db.apply_worksets_patches(
        std::slice::from_ref(&patch.inverse()),
        TransactionId(2),
        "undo",
    )
    .unwrap();
    assert_eq!(db.worksets(), None);
    let revision = db.revision();
    let error = db
        .apply_worksets_patches(
            std::slice::from_ref(&patch.inverse()),
            TransactionId(3),
            "stale",
        )
        .expect_err("the patch's before side is the record, not None");
    assert!(
        format!("{error:?}").contains("worksets.stale_patch"),
        "{error:?}"
    );
    assert_eq!(db.revision(), revision);
    db.apply_worksets_patches(&[], TransactionId(4), "empty")
        .expect_err("a worksets step carries exactly one patch");
}

#[test]
fn invalid_records_are_refused() {
    for name in ["", "   ", "bad\nname", " padded", "padded "] {
        let error = Worksets::new(name, vec![name.to_string()], BTreeMap::new(), 0)
            .expect_err("invalid name");
        assert!(
            format!("{error:?}").contains("worksets.name"),
            "{name:?}: {error:?}"
        );
    }
    let too_long = "a".repeat(65);
    let error = Worksets::new(too_long.clone(), vec![too_long.clone()], BTreeMap::new(), 0)
        .expect_err("too long");
    assert!(format!("{error:?}").contains("worksets.name"), "{error:?}");
    // Empty list, duplicate entries and an active name outside the list.
    let empty = Worksets::new("Main", Vec::new(), BTreeMap::new(), 0).expect_err("empty");
    assert!(
        format!("{empty:?}").contains("worksets.invalid"),
        "{empty:?}"
    );
    let duplicate = Worksets::new(
        "Main",
        vec!["Main".to_string(), "Main".to_string()],
        BTreeMap::new(),
        0,
    )
    .expect_err("duplicate");
    assert!(
        format!("{duplicate:?}").contains("worksets.duplicate"),
        "{duplicate:?}"
    );
    let active = Worksets::new("Missing", vec!["Main".to_string()], BTreeMap::new(), 0)
        .expect_err("active outside list");
    assert!(
        format!("{active:?}").contains("worksets.active"),
        "{active:?}"
    );
    // The list holds at most 256 entries.
    let too_many: Vec<String> = (0..257).map(|index| format!("W{index}")).collect();
    assert!(Worksets::new("W0", too_many, BTreeMap::new(), 0).is_err());
    // An assignment must name a listed workset.
    let mut assignments = BTreeMap::new();
    assignments.insert(EntityId(1), "Missing".to_string());
    let assignment = Worksets::new("Main", vec!["Main".to_string()], assignments, 0)
        .expect_err("unknown assignment target");
    assert!(
        format!("{assignment:?}").contains("worksets.assignment"),
        "{assignment:?}"
    );
}

#[test]
fn malformed_extra_duplicate_or_invalid_rows_are_refused() {
    let mut db = empty_db();
    let next = worksets(
        "Architecture",
        &["Main Model", "Architecture"],
        &[(1, "Architecture")],
        3,
    );
    db.apply_worksets(next, TransactionId(1), "WORKSETS")
        .unwrap();
    let row = snapshot(&db).tables.get(TableKind::Worksets).unwrap()[0].clone();

    let mut two_rows = snapshot(&db);
    two_rows
        .tables
        .set(TableKind::Worksets, vec![row.clone(), row.clone()]);
    let error = DrawingDatabase::from_snapshot(&two_rows).expect_err("two rows");
    assert!(
        format!("{error:?}").contains("tables/worksets.json"),
        "{error:?}"
    );

    let mut empty_table = snapshot(&db);
    empty_table.tables.set(TableKind::Worksets, Vec::new());
    let error = DrawingDatabase::from_snapshot(&empty_table).expect_err("empty table");
    assert!(
        format!("{error:?}").contains("tables/worksets.json"),
        "{error:?}"
    );

    for (label, bad_row) in [
        ("unknown field", {
            let mut row = row.clone();
            row.as_object_mut()
                .unwrap()
                .insert("extra".into(), serde_json::json!(1));
            row
        }),
        ("missing assignments", {
            let mut row = row.clone();
            row.as_object_mut().unwrap().remove("assignments");
            row
        }),
        ("wrong active type", {
            let mut row = row.clone();
            row.as_object_mut()
                .unwrap()
                .insert("active".into(), serde_json::json!(1));
            row
        }),
        (
            "empty workset list",
            serde_json::json!({
                "active": "Main", "worksets": [], "assignments": {}, "synced_revision": 0
            }),
        ),
        (
            "duplicate workset",
            serde_json::json!({
                "active": "Main", "worksets": ["Main", "Main"], "assignments": {}, "synced_revision": 0
            }),
        ),
        (
            "active outside list",
            serde_json::json!({
                "active": "Other", "worksets": ["Main"], "assignments": {}, "synced_revision": 0
            }),
        ),
        (
            "untrimmed workset",
            serde_json::json!({
                "active": " Main", "worksets": [" Main"], "assignments": {}, "synced_revision": 0
            }),
        ),
        (
            "non-decimal assignment key",
            serde_json::json!({
                "active": "Main", "worksets": ["Main"],
                "assignments": { "x": "Main" }, "synced_revision": 0
            }),
        ),
        (
            "leading-zero assignment key",
            serde_json::json!({
                "active": "Main", "worksets": ["Main"],
                "assignments": { "01": "Main" }, "synced_revision": 0
            }),
        ),
        (
            "negative assignment key",
            serde_json::json!({
                "active": "Main", "worksets": ["Main"],
                "assignments": { "-1": "Main" }, "synced_revision": 0
            }),
        ),
        (
            "assignment to unknown workset",
            serde_json::json!({
                "active": "Main", "worksets": ["Main"],
                "assignments": { "1": "Missing" }, "synced_revision": 0
            }),
        ),
        (
            "assignment value not a string",
            serde_json::json!({
                "active": "Main", "worksets": ["Main"],
                "assignments": { "1": 7 }, "synced_revision": 0
            }),
        ),
        (
            "synced_revision wrong type",
            serde_json::json!({
                "active": "Main", "worksets": ["Main"], "assignments": {},
                "synced_revision": "7"
            }),
        ),
        (
            "synced_revision negative",
            serde_json::json!({
                "active": "Main", "worksets": ["Main"], "assignments": {},
                "synced_revision": -1
            }),
        ),
        ("row not an object", serde_json::json!(["Main"])),
    ] {
        let mut bad_snapshot = snapshot(&db);
        bad_snapshot
            .tables
            .set(TableKind::Worksets, vec![bad_row.clone()]);
        let error = DrawingDatabase::from_snapshot(&bad_snapshot)
            .expect_err(&format!("{label} is refused"));
        assert!(
            format!("{error:?}").contains("tables/worksets.json"),
            "{label}: {error:?}"
        );
        // The row-level decoder refuses the same shape directly.
        assert!(
            Worksets::from_json(&bad_row).is_err(),
            "{label}: the row codec must refuse it"
        );
    }
}

#[test]
fn reload_rewind_moves_the_revision_backward_only() {
    let mut db = empty_db();
    db.apply_worksets(
        worksets("Main", &["Main"], &[], 4),
        TransactionId(1),
        "WORKSETS",
    )
    .unwrap();
    // A second, different write moves the revision to 2 so a backward rewind
    // is actually behind the current revision.
    db.apply_worksets(
        worksets("Main", &["Main"], &[], 9),
        TransactionId(2),
        "SYNC",
    )
    .unwrap();
    let after_writes = db.revision();
    assert_eq!(after_writes, Revision(2));
    // A target above the current revision is refused and changes nothing.
    let error = db
        .rewind_revision_for_reload(Revision(after_writes.0 + 1))
        .expect_err("a newer target is refused");
    assert!(
        format!("{error:?}").contains("worksets.reload_revision"),
        "{error:?}"
    );
    assert_eq!(db.revision(), after_writes);
    // A target at the current revision is allowed.
    db.rewind_revision_for_reload(after_writes)
        .expect("same target is allowed");
    assert_eq!(db.revision(), after_writes);
    // A strictly earlier target is installed.
    db.rewind_revision_for_reload(Revision(1)).expect("rewind");
    assert_eq!(db.revision(), Revision(1));
    db.rewind_revision_for_reload(Revision(1))
        .expect("same target is allowed");
    assert_eq!(db.revision(), Revision(1));
}
