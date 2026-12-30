//! Document-level project information (`tables/project-info.json`, minor 114).
//!
//! One whole-slot write is one revision with only `TableKind::ProjectInfo`
//! dirty; an identical write is refused as `projectinfo.no_change`; the
//! snapshot writes the table only when a non-empty record exists; clearing the
//! last field (or writing an all-`None` record) clears the slot; and the strict
//! object codec refuses unknown keys, non-string values, over-long values,
//! control characters, untrimmed strings and empty strings instead of dropping
//! or defaulting a field.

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

fn info(field: ProjectInfoField, value: &str) -> ProjectInfo {
    let mut info = ProjectInfo::new();
    info.set_field(field, value).expect("valid field");
    info
}

fn full_info() -> ProjectInfo {
    let mut info = ProjectInfo::new();
    info.set_field(ProjectInfoField::Name, "Tower").unwrap();
    info.set_field(ProjectInfoField::Number, "A-100").unwrap();
    info.set_field(ProjectInfoField::Client, "Acme").unwrap();
    info.set_field(ProjectInfoField::Address, "1 Main St")
        .unwrap();
    info.set_field(ProjectInfoField::Status, "Construction")
        .unwrap();
    info.set_field(ProjectInfoField::IssueDate, "2026-12-30")
        .unwrap();
    info.set_field(ProjectInfoField::Author, "Jane Doe")
        .unwrap();
    info
}

#[test]
fn an_empty_document_has_no_project_info_table() {
    let db = empty_db();
    assert_eq!(db.project_info(), None);
    let snapshot = snapshot(&db);
    assert!(!snapshot.has_project_info());
    assert!(snapshot.tables.get(TableKind::ProjectInfo).is_none());
}

#[test]
fn a_project_info_write_is_one_revision_and_one_table_dirty_mark() {
    let mut db = empty_db();
    let before = db.revision();
    let next = info(ProjectInfoField::Name, "Tower");
    let changes = db
        .apply_project_info(next.clone(), TransactionId(1), "PROJECTINFO SET")
        .expect("apply");
    assert_eq!(db.revision(), Revision(before.0 + 1));
    assert_eq!(changes.before, before);
    assert_eq!(changes.after, db.revision());
    assert!(changes.changes.is_empty(), "no geometry row moved");
    assert!(changes.scope.tables.contains(&TableKind::ProjectInfo));
    assert_eq!(changes.scope.tables.len(), 1);
    assert!(!changes.scope.header);
    assert_eq!(db.project_info(), Some(next));
}

#[test]
fn every_field_round_trips_through_the_snapshot_as_one_object_row() {
    let mut db = empty_db();
    let next = full_info();
    db.apply_project_info(next.clone(), TransactionId(1), "PROJECTINFO SET")
        .unwrap();
    let snapshot = snapshot(&db);
    assert!(snapshot.has_project_info());
    let rows = snapshot
        .tables
        .get(TableKind::ProjectInfo)
        .expect("table entry");
    assert_eq!(rows.len(), 1, "the record is one object row");
    assert_eq!(
        rows[0],
        serde_json::json!({
            "address": "1 Main St",
            "author": "Jane Doe",
            "client": "Acme",
            "issue_date": "2026-12-30",
            "name": "Tower",
            "number": "A-100",
            "status": "Construction"
        })
    );
    let loaded = DrawingDatabase::from_snapshot(&snapshot).unwrap();
    assert_eq!(loaded.project_info(), Some(next));
}

#[test]
fn optional_fields_default_to_none_and_only_set_keys_serialize() {
    let next = info(ProjectInfoField::Client, "Acme");
    assert_eq!(next.name, None);
    assert_eq!(next.number, None);
    assert_eq!(next.address, None);
    assert_eq!(next.status, None);
    assert_eq!(next.issue_date, None);
    assert_eq!(next.author, None);
    assert_eq!(
        next.to_json(),
        serde_json::json!({ "client": "Acme" }),
        "unset fields are omitted, never stored as null or empty"
    );
    assert_eq!(
        ProjectInfo::from_json(&serde_json::json!({})).unwrap(),
        ProjectInfo::new(),
        "an empty object is an all-unset record"
    );
}

#[test]
fn field_tokens_are_ascii_case_insensitive_and_have_canonical_keys() {
    for raw in ["name", "NAME", "Name"] {
        assert_eq!(
            ProjectInfoField::parse(raw),
            Some(ProjectInfoField::Name),
            "{raw}"
        );
    }
    for raw in ["issue_date", "ISSUE_DATE", "Issue_Date"] {
        assert_eq!(
            ProjectInfoField::parse(raw),
            Some(ProjectInfoField::IssueDate),
            "{raw}"
        );
    }
    assert_eq!(ProjectInfoField::parse("issueDate"), None);
    assert_eq!(ProjectInfoField::parse("title"), None);
    assert_eq!(
        ProjectInfoField::ALL.map(ProjectInfoField::key),
        [
            "name",
            "number",
            "client",
            "address",
            "status",
            "issue_date",
            "author"
        ]
    );
}

#[test]
fn set_field_trims_and_stored_values_may_contain_internal_spaces() {
    let mut info = ProjectInfo::new();
    info.set_field(ProjectInfoField::Name, "  Tower  ").unwrap();
    assert_eq!(
        info.name.as_deref(),
        Some("Tower"),
        "the stored value is trimmed"
    );
    info.set_field(ProjectInfoField::Address, " 1  Main  St ")
        .unwrap();
    assert_eq!(info.address.as_deref(), Some("1  Main  St"));
    assert_eq!(
        info.listed_rows(),
        vec![
            "name = Tower".to_string(),
            "address = 1  Main  St".to_string()
        ],
        "listing follows the fixed field order"
    );
}

#[test]
fn an_identical_write_is_refused_and_writes_nothing() {
    let mut db = empty_db();
    let next = info(ProjectInfoField::Name, "Tower");
    db.apply_project_info(next.clone(), TransactionId(1), "PROJECTINFO SET")
        .unwrap();
    let revision = db.revision();
    let error = db
        .apply_project_info(next, TransactionId(2), "same")
        .expect_err("the record is already this record");
    assert!(
        format!("{error:?}").contains("projectinfo.no_change"),
        "{error:?}"
    );
    assert_eq!(db.revision(), revision);
}

#[test]
fn an_all_unset_record_normalizes_to_no_table() {
    let mut db = empty_db();
    let error = db
        .apply_project_info(ProjectInfo::new(), TransactionId(1), "empty")
        .expect_err("no table to None is no change");
    assert!(
        format!("{error:?}").contains("projectinfo.no_change"),
        "{error:?}"
    );

    let next = info(ProjectInfoField::Name, "Tower");
    db.apply_project_info(next.clone(), TransactionId(2), "seed")
        .unwrap();
    let patch = ProjectInfoPatch {
        before: Some(next),
        after: Some(ProjectInfo::new()),
    };
    db.apply_project_info_patches(
        std::slice::from_ref(&patch),
        TransactionId(3),
        "clear last field",
    )
    .expect("an all-unset record clears the slot");
    assert_eq!(db.project_info(), None);
    let snapshot = snapshot(&db);
    assert!(!snapshot.has_project_info());
    assert!(snapshot.tables.get(TableKind::ProjectInfo).is_none());
}

#[test]
fn clearing_the_last_field_drops_the_slot() {
    let mut db = empty_db();
    let mut next = ProjectInfo::new();
    next.set_field(ProjectInfoField::Name, "Tower").unwrap();
    next.set_field(ProjectInfoField::Status, "Design").unwrap();
    db.apply_project_info(next.clone(), TransactionId(1), "seed")
        .unwrap();

    let mut remaining = next.clone();
    remaining.clear_field(ProjectInfoField::Status);
    let patch = ProjectInfoPatch {
        before: Some(next),
        after: Some(remaining.clone()),
    };
    db.apply_project_info_patches(
        std::slice::from_ref(&patch),
        TransactionId(2),
        "clear status",
    )
    .expect("clear one field");
    assert_eq!(db.project_info(), Some(remaining));

    let last = ProjectInfoPatch {
        before: db.project_info(),
        after: None,
    };
    db.apply_project_info_patches(std::slice::from_ref(&last), TransactionId(3), "clear name")
        .expect("clear last field");
    assert_eq!(db.project_info(), None);
    let snapshot = snapshot(&db);
    assert!(!snapshot.has_project_info());
}

#[test]
fn a_patch_replays_the_whole_slot_with_its_sides_swapped() {
    let mut db = empty_db();
    let next = full_info();
    let patch = ProjectInfoPatch {
        before: None,
        after: Some(next.clone()),
    };
    db.apply_project_info_patches(
        std::slice::from_ref(&patch),
        TransactionId(1),
        "PROJECTINFO SET",
    )
    .expect("forward");
    assert_eq!(db.project_info(), Some(next.clone()));
    let after_forward = db.revision();
    db.apply_project_info_patches(
        std::slice::from_ref(&patch.inverse()),
        TransactionId(2),
        "undo",
    )
    .expect("inverse");
    assert_eq!(db.project_info(), None);
    assert_eq!(db.revision(), Revision(after_forward.0 + 1));
    db.apply_project_info_patches(std::slice::from_ref(&patch), TransactionId(3), "redo")
        .expect("redo");
    assert_eq!(db.project_info(), Some(next.clone()));
    let revision = db.revision();
    let stale = db
        .apply_project_info_patches(
            std::slice::from_ref(&patch),
            TransactionId(4),
            "already applied",
        )
        .expect_err("stale before slot");
    assert!(
        format!("{stale:?}").contains("projectinfo.stale_patch"),
        "{stale:?}"
    );
    assert_eq!(db.revision(), revision);
    assert_eq!(db.project_info(), Some(next));
}

#[test]
fn the_builder_installs_a_decoded_record_and_normalizes_empty() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    let next = info(ProjectInfoField::Author, "Jane Doe");
    builder
        .set_project_info(Some(next.clone()))
        .expect("builder setter");
    let db = builder.finish().expect("finish");
    assert_eq!(db.project_info(), Some(next));

    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .set_project_info(Some(ProjectInfo::new()))
        .expect("empty normalizes");
    let db = builder.finish().expect("finish");
    assert_eq!(db.project_info(), None);
}

#[test]
fn boundary_lengths_are_accepted_and_over_long_values_refused() {
    let max = "v".repeat(PROJECT_INFO_VALUE_MAX_CHARS);
    let mut info = ProjectInfo::new();
    info.set_field(ProjectInfoField::Address, max.clone())
        .unwrap();
    let mut db = empty_db();
    db.apply_project_info(info.clone(), TransactionId(1), "max")
        .unwrap();
    let snapshot = snapshot(&db);
    let loaded = DrawingDatabase::from_snapshot(&snapshot).unwrap();
    assert_eq!(loaded.project_info(), Some(info));

    let long = "v".repeat(PROJECT_INFO_VALUE_MAX_CHARS + 1);
    let mut bad = ProjectInfo::new();
    let error = bad
        .set_field(ProjectInfoField::Name, long)
        .expect_err("257 characters are refused");
    assert!(
        format!("{error:?}").contains("projectinfo.name"),
        "{error:?}"
    );
    let mut bad_snapshot = snapshot(&empty_db());
    bad_snapshot.tables.set(
        TableKind::ProjectInfo,
        vec![serde_json::json!({ "name": "v".repeat(PROJECT_INFO_VALUE_MAX_CHARS + 1) })],
    );
    let error = DrawingDatabase::from_snapshot(&bad_snapshot).expect_err("257 chars");
    assert!(
        format!("{error:?}").contains("tables/project-info.json"),
        "{error:?}"
    );
}

#[test]
fn malformed_project_info_row_is_refused() {
    let rows = vec![serde_json::json!({ "name": "Tower" })];
    let mut bad_snapshot = snapshot(&empty_db());
    bad_snapshot.tables.set(TableKind::ProjectInfo, Vec::new());
    // An empty row array is the empty table and decodes as no table.
    let loaded = DrawingDatabase::from_snapshot(&bad_snapshot).expect("empty table");
    assert_eq!(loaded.project_info(), None);
    assert!(!bad_snapshot.has_project_info());

    let mut empty_object = snapshot(&empty_db());
    empty_object
        .tables
        .set(TableKind::ProjectInfo, vec![serde_json::json!({})]);
    assert!(!empty_object.has_project_info());
    let loaded = DrawingDatabase::from_snapshot(&empty_object).expect("empty object");
    assert_eq!(loaded.project_info(), None);

    let mut extra = snapshot(&empty_db());
    let mut bad_row = rows[0].clone();
    bad_row
        .as_object_mut()
        .unwrap()
        .insert("title".into(), serde_json::json!("Tower"));
    extra.tables.set(TableKind::ProjectInfo, vec![bad_row]);
    let error = DrawingDatabase::from_snapshot(&extra).expect_err("unknown key");
    assert!(
        format!("{error:?}").contains("tables/project-info.json"),
        "{error:?}"
    );

    for (label, bad) in [
        ("non-string name", serde_json::json!({ "name": 1 })),
        ("null name", serde_json::json!({ "name": null })),
        ("array row", serde_json::json!([{ "name": "Tower" }])),
        ("empty value", serde_json::json!({ "name": "" })),
        (
            "untrimmed value",
            serde_json::json!({ "address": " 1 Main St" }),
        ),
        ("trailing space", serde_json::json!({ "client": "Acme " })),
        (
            "NUL control",
            serde_json::json!({ "name": "To\u{0000}wer" }),
        ),
        ("US control", serde_json::json!({ "name": "To\u{001f}wer" })),
        (
            "DEL control",
            serde_json::json!({ "name": "To\u{007f}wer" }),
        ),
        ("C1 control", serde_json::json!({ "name": "To\u{009f}wer" })),
        (
            "over-long value",
            serde_json::json!({ "author": "a".repeat(257) }),
        ),
    ] {
        let mut bad_snapshot = snapshot(&empty_db());
        bad_snapshot.tables.set(TableKind::ProjectInfo, vec![bad]);
        let error = DrawingDatabase::from_snapshot(&bad_snapshot)
            .expect_err(&format!("{label} is refused"));
        assert!(
            format!("{error:?}").contains("tables/project-info.json"),
            "{label}: {error:?}"
        );
    }

    let mut multiple = snapshot(&empty_db());
    multiple.tables.set(
        TableKind::ProjectInfo,
        vec![
            serde_json::json!({ "name": "Tower" }),
            serde_json::json!({ "number": "A-100" }),
        ],
    );
    let error = DrawingDatabase::from_snapshot(&multiple).expect_err("two rows");
    assert!(
        format!("{error:?}").contains("tables/project-info.json"),
        "{error:?}"
    );
}

#[test]
fn malformed_patch_counts_are_refused() {
    let mut db = empty_db();
    let error = db
        .apply_project_info_patches(&[], TransactionId(1), "none")
        .expect_err("zero patches");
    assert!(
        format!("{error:?}").contains("projectinfo.invalid_patch"),
        "{error:?}"
    );
    let patch = ProjectInfoPatch {
        before: None,
        after: Some(info(ProjectInfoField::Name, "Tower")),
    };
    let error = db
        .apply_project_info_patches(&[patch.clone(), patch], TransactionId(1), "two")
        .expect_err("two patches");
    assert!(
        format!("{error:?}").contains("projectinfo.invalid_patch"),
        "{error:?}"
    );
    assert_eq!(db.revision(), Revision(0));
}
