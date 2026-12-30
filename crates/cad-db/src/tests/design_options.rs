//! Document-level design options (`tables/design-options.json`, minor 107).
//!
//! One whole-slot write is one revision with only `TableKind::DesignOptions`
//! dirty; an identical write is refused as `designoptions.no_change`; the
//! snapshot writes the table only when a record exists; and the strict row codec
//! refuses malformed, extra, duplicate or invalid rows instead of dropping the
//! configuration.

use std::collections::BTreeMap;

use cad_domain::{DatabaseId, DocumentIdentity, EntityId, Revision, TransactionId, UnitContext};

use super::*;

fn empty_db() -> DrawingDatabase {
    DrawingDatabaseBuilder::new(DatabaseId(1))
        .finish()
        .expect("an empty database")
}

fn design_options(
    active: &str,
    options: &[&str],
    assignments: &[(u128, &str)],
) -> DesignOptions {
    let assignments: BTreeMap<EntityId, String> = assignments
        .iter()
        .map(|(id, option)| (EntityId(*id), option.to_string()))
        .collect();
    DesignOptions::new(
        active,
        options.iter().map(|name| name.to_string()).collect(),
        assignments,
    )
    .expect("valid design options")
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
fn an_empty_document_has_no_design_options_table() {
    let db = empty_db();
    assert_eq!(db.design_options(), None);
    let snapshot = snapshot(&db);
    assert!(!snapshot.has_design_options());
    assert!(snapshot.tables.get(TableKind::DesignOptions).is_none());
}

#[test]
fn a_design_options_write_is_one_revision_and_one_table_dirty_mark() {
    let mut db = empty_db();
    let before = db.revision();
    let next = design_options(
        "Option A",
        &["Main Model", "Option A"],
        &[(10, "Option A")],
    );
    let changes = db
        .apply_design_options(next.clone(), TransactionId(1), "DESIGNOPTIONS")
        .expect("apply");
    assert_eq!(db.revision(), Revision(before.0 + 1));
    assert_eq!(changes.before, before);
    assert_eq!(changes.after, db.revision());
    assert!(changes.changes.is_empty(), "no geometry row moved");
    assert!(changes.scope.tables.contains(&TableKind::DesignOptions));
    assert!(!changes.scope.header);
    assert_eq!(db.design_options(), Some(next));
}

#[test]
fn design_options_round_trip_through_the_snapshot() {
    let mut db = empty_db();
    let next = design_options(
        "Option A",
        &["Main Model", "Option A"],
        &[(2, "Option A"), (10, "Main Model")],
    );
    db.apply_design_options(next.clone(), TransactionId(1), "DESIGNOPTIONS")
        .unwrap();
    let snapshot = snapshot(&db);
    assert!(snapshot.has_design_options());
    let rows = snapshot
        .tables
        .get(TableKind::DesignOptions)
        .expect("table entry");
    assert_eq!(rows.len(), 1, "the table is a singleton row");
    assert_eq!(
        rows[0],
        serde_json::json!({
            "active": "Option A",
            "options": ["Main Model", "Option A"],
            "assignments": { "2": "Option A", "10": "Main Model" }
        })
    );
    let loaded = DrawingDatabase::from_snapshot(&snapshot).unwrap();
    assert_eq!(loaded.design_options(), Some(next));
}

#[test]
fn an_identical_write_is_refused_and_writes_nothing() {
    let mut db = empty_db();
    let next = design_options("Main Model", &["Main Model"], &[]);
    db.apply_design_options(next.clone(), TransactionId(1), "DESIGNOPTIONS")
        .unwrap();
    let revision = db.revision();
    let error = db
        .apply_design_options(next, TransactionId(2), "same")
        .expect_err("the design options are already these design options");
    assert!(
        format!("{error:?}").contains("designoptions.no_change"),
        "{error:?}"
    );
    assert_eq!(db.revision(), revision);
}

#[test]
fn a_patch_replays_the_whole_slot_with_its_sides_swapped() {
    let mut db = empty_db();
    let next = design_options("Main Model", &["Main Model"], &[(1, "Main Model")]);
    let patch = DesignOptionsPatch {
        before: None,
        after: Some(next.clone()),
    };
    db.apply_design_options_patches(std::slice::from_ref(&patch), TransactionId(1), "DESIGNOPTIONS")
        .unwrap();
    assert_eq!(db.design_options(), Some(next));
    db.apply_design_options_patches(
        std::slice::from_ref(&patch.inverse()),
        TransactionId(2),
        "undo",
    )
    .unwrap();
    assert_eq!(db.design_options(), None);
    let revision = db.revision();
    let error = db
        .apply_design_options_patches(
            std::slice::from_ref(&patch.inverse()),
            TransactionId(3),
            "stale",
        )
        .expect_err("the patch's before side is the record, not None");
    assert!(
        format!("{error:?}").contains("designoptions.stale_patch"),
        "{error:?}"
    );
    assert_eq!(db.revision(), revision);
    db.apply_design_options_patches(&[], TransactionId(4), "empty")
        .expect_err("a design options step carries exactly one patch");
}

#[test]
fn invalid_records_are_refused() {
    for name in ["", "   ", "bad\nname", " padded", "padded "] {
        let error = DesignOptions::new(name, vec![name.to_string()], BTreeMap::new())
            .expect_err("invalid name");
        assert!(
            format!("{error:?}").contains("designoptions.name"),
            "{name:?}: {error:?}"
        );
    }
    let too_long = "a".repeat(65);
    let error = DesignOptions::new(too_long.clone(), vec![too_long.clone()], BTreeMap::new())
        .expect_err("too long");
    assert!(
        format!("{error:?}").contains("designoptions.name"),
        "{error:?}"
    );
    // Empty list, duplicate entries and an active name outside the list.
    let empty = DesignOptions::new("Main", Vec::new(), BTreeMap::new()).expect_err("empty");
    assert!(
        format!("{empty:?}").contains("designoptions.invalid"),
        "{empty:?}"
    );
    let duplicate = DesignOptions::new(
        "Main",
        vec!["Main".to_string(), "Main".to_string()],
        BTreeMap::new(),
    )
    .expect_err("duplicate");
    assert!(
        format!("{duplicate:?}").contains("designoptions.duplicate"),
        "{duplicate:?}"
    );
    let active = DesignOptions::new("Missing", vec!["Main".to_string()], BTreeMap::new())
        .expect_err("active outside list");
    assert!(
        format!("{active:?}").contains("designoptions.active"),
        "{active:?}"
    );
    // The list holds at most 256 entries.
    let too_many: Vec<String> = (0..257).map(|index| format!("O{index}")).collect();
    assert!(DesignOptions::new("O0", too_many, BTreeMap::new()).is_err());
    // An assignment must name a listed option.
    let mut assignments = BTreeMap::new();
    assignments.insert(EntityId(1), "Missing".to_string());
    let assignment = DesignOptions::new("Main", vec!["Main".to_string()], assignments)
        .expect_err("unknown assignment target");
    assert!(
        format!("{assignment:?}").contains("designoptions.assignment"),
        "{assignment:?}"
    );
}

#[test]
fn malformed_extra_duplicate_or_invalid_rows_are_refused() {
    let mut db = empty_db();
    let next = design_options(
        "Option A",
        &["Main Model", "Option A"],
        &[(1, "Option A")],
    );
    db.apply_design_options(next, TransactionId(1), "DESIGNOPTIONS")
        .unwrap();
    let row = snapshot(&db)
        .tables
        .get(TableKind::DesignOptions)
        .unwrap()[0]
        .clone();

    let mut two_rows = snapshot(&db);
    two_rows
        .tables
        .set(TableKind::DesignOptions, vec![row.clone(), row.clone()]);
    let error = DrawingDatabase::from_snapshot(&two_rows).expect_err("two rows");
    assert!(
        format!("{error:?}").contains("tables/design-options.json"),
        "{error:?}"
    );

    let mut empty_table = snapshot(&db);
    empty_table
        .tables
        .set(TableKind::DesignOptions, Vec::new());
    let error = DrawingDatabase::from_snapshot(&empty_table).expect_err("empty table");
    assert!(
        format!("{error:?}").contains("tables/design-options.json"),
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
            "empty option list",
            serde_json::json!({
                "active": "Main", "options": [], "assignments": {}
            }),
        ),
        (
            "duplicate option",
            serde_json::json!({
                "active": "Main", "options": ["Main", "Main"], "assignments": {}
            }),
        ),
        (
            "active outside list",
            serde_json::json!({
                "active": "Other", "options": ["Main"], "assignments": {}
            }),
        ),
        (
            "untrimmed option",
            serde_json::json!({
                "active": " Main", "options": [" Main"], "assignments": {}
            }),
        ),
        (
            "non-decimal assignment key",
            serde_json::json!({
                "active": "Main", "options": ["Main"],
                "assignments": { "x": "Main" }
            }),
        ),
        (
            "leading-zero assignment key",
            serde_json::json!({
                "active": "Main", "options": ["Main"],
                "assignments": { "01": "Main" }
            }),
        ),
        (
            "negative assignment key",
            serde_json::json!({
                "active": "Main", "options": ["Main"],
                "assignments": { "-1": "Main" }
            }),
        ),
        (
            "assignment to unknown option",
            serde_json::json!({
                "active": "Main", "options": ["Main"],
                "assignments": { "1": "Missing" }
            }),
        ),
        (
            "assignment value not a string",
            serde_json::json!({
                "active": "Main", "options": ["Main"],
                "assignments": { "1": 7 }
            }),
        ),
        (
            "option entry not a string",
            serde_json::json!({
                "active": "Main", "options": ["Main", 7], "assignments": {}
            }),
        ),
        (
            "options not an array",
            serde_json::json!({
                "active": "Main", "options": "Main", "assignments": {}
            }),
        ),
        ("row not an object", serde_json::json!(["Main"])),
    ] {
        let mut bad_snapshot = snapshot(&db);
        bad_snapshot
            .tables
            .set(TableKind::DesignOptions, vec![bad_row.clone()]);
        let error = DrawingDatabase::from_snapshot(&bad_snapshot)
            .expect_err(&format!("{label} is refused"));
        assert!(
            format!("{error:?}").contains("tables/design-options.json"),
            "{label}: {error:?}"
        );
        // The row-level decoder refuses the same shape directly.
        assert!(
            DesignOptions::from_json(&bad_row).is_err(),
            "{label}: the row codec must refuse it"
        );
    }
}
