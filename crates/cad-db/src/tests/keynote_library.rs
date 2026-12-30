//! Document-level keynote library (`tables/keynote-library.json`, minor 111).
//!
//! One whole-slot write is one revision with only
//! `TableKind::KeynoteLibrary` dirty; an identical write is refused as
//! `keynotelibrary.no_change`; the snapshot writes the table only when a table
//! exists; deleting the last row clears the slot; and the strict row-array
//! codec refuses malformed, extra, unsorted, duplicate, over-long or empty rows
//! instead of dropping the library.

use cad_domain::{DatabaseId, DocumentIdentity, Revision, TransactionId, UnitContext};

use super::*;

fn empty_db() -> DrawingDatabase {
    DrawingDatabaseBuilder::new(DatabaseId(1))
        .finish()
        .expect("an empty database")
}

fn entry(key: &str, text: &str) -> KeynoteLibraryEntry {
    KeynoteLibraryEntry::new(key, text).expect("valid entry")
}

fn table(entries: Vec<KeynoteLibraryEntry>) -> KeynoteLibrary {
    KeynoteLibrary::new(entries).expect("valid table")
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
fn an_empty_document_has_no_keynote_library_table() {
    let db = empty_db();
    assert_eq!(db.keynote_library(), None);
    let snapshot = snapshot(&db);
    assert!(!snapshot.has_keynote_library());
    assert!(snapshot.tables.get(TableKind::KeynoteLibrary).is_none());
}

#[test]
fn a_keynote_library_write_is_one_revision_and_one_table_dirty_mark() {
    let mut db = empty_db();
    let before = db.revision();
    let next = table(vec![entry("A1", "Wall")]);
    let changes = db
        .apply_keynote_library(next.clone(), TransactionId(1), "KEYNOTEKEY ADD")
        .expect("apply");
    assert_eq!(db.revision(), Revision(before.0 + 1));
    assert_eq!(changes.before, before);
    assert_eq!(changes.after, db.revision());
    assert!(changes.changes.is_empty(), "no geometry row moved");
    assert!(changes.scope.tables.contains(&TableKind::KeynoteLibrary));
    assert_eq!(changes.scope.tables.len(), 1);
    assert!(!changes.scope.header);
    assert_eq!(db.keynote_library(), Some(next));
}

#[test]
fn a_keynote_library_table_round_trips_through_the_snapshot() {
    let mut db = empty_db();
    let next = table(vec![entry("A2", "Load Bearing Wall"), entry("A1", "Wall")]);
    db.apply_keynote_library(next.clone(), TransactionId(1), "KEYNOTEKEY ADD")
        .unwrap();
    let snapshot = snapshot(&db);
    assert!(snapshot.has_keynote_library());
    let rows = snapshot
        .tables
        .get(TableKind::KeynoteLibrary)
        .expect("table entry");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0], serde_json::json!({ "key": "A1", "text": "Wall" }));
    assert_eq!(
        rows[1],
        serde_json::json!({ "key": "A2", "text": "Load Bearing Wall" })
    );
    let loaded = DrawingDatabase::from_snapshot(&snapshot).unwrap();
    assert_eq!(loaded.keynote_library(), Some(next));
}

#[test]
fn a_keynote_library_table_is_sorted_by_key() {
    let table = table(vec![
        entry("Zeta", "Last"),
        entry("Alpha", "First"),
        entry("A1", "Wall"),
    ]);
    let names: Vec<&str> = table.entries.iter().map(|e| e.key.as_str()).collect();
    assert_eq!(names, ["A1", "Alpha", "Zeta"]);
    assert_eq!(
        table.listed_rows(),
        vec![
            "A1 = Wall".to_string(),
            "Alpha = First".to_string(),
            "Zeta = Last".to_string()
        ]
    );
}

#[test]
fn an_identical_write_is_refused_and_writes_nothing() {
    let mut db = empty_db();
    let next = table(vec![entry("A1", "Wall")]);
    db.apply_keynote_library(next.clone(), TransactionId(1), "KEYNOTEKEY ADD")
        .unwrap();
    let revision = db.revision();
    let error = db
        .apply_keynote_library(next, TransactionId(2), "same")
        .expect_err("the table is already this table");
    assert!(
        format!("{error:?}").contains("keynotelibrary.no_change"),
        "{error:?}"
    );
    assert_eq!(db.revision(), revision);
}

#[test]
fn a_patch_replays_the_whole_slot_with_its_sides_swapped() {
    let mut db = empty_db();
    let next = table(vec![entry("A1", "Wall")]);
    let patch = KeynoteLibraryPatch {
        before: None,
        after: Some(next.clone()),
    };
    db.apply_keynote_library_patches(
        std::slice::from_ref(&patch),
        TransactionId(1),
        "KEYNOTEKEY ADD",
    )
    .expect("forward");
    assert_eq!(db.keynote_library(), Some(next.clone()));
    let after_forward = db.revision();
    db.apply_keynote_library_patches(
        std::slice::from_ref(&patch.inverse()),
        TransactionId(2),
        "undo",
    )
    .expect("inverse");
    assert_eq!(db.keynote_library(), None);
    assert_eq!(db.revision(), Revision(after_forward.0 + 1));
    // Redo is the ordinary forward replay: before (None) is the current slot.
    db.apply_keynote_library_patches(std::slice::from_ref(&patch), TransactionId(3), "redo")
        .expect("redo");
    assert_eq!(db.keynote_library(), Some(next.clone()));
    // Replaying the same forward patch now that the slot already holds its
    // after side is stale: before (None) no longer matches the table.
    let revision = db.revision();
    let stale = db
        .apply_keynote_library_patches(
            std::slice::from_ref(&patch),
            TransactionId(4),
            "already applied",
        )
        .expect_err("stale before slot");
    assert!(
        format!("{stale:?}").contains("keynotelibrary.stale_patch"),
        "{stale:?}"
    );
    assert_eq!(db.revision(), revision);
    assert_eq!(db.keynote_library(), Some(next));
}

#[test]
fn deleting_the_last_row_clears_the_table_slot() {
    let mut db = empty_db();
    let next = table(vec![entry("A1", "Wall")]);
    db.apply_keynote_library(next.clone(), TransactionId(1), "KEYNOTEKEY ADD")
        .unwrap();
    let patch = KeynoteLibraryPatch {
        before: Some(next),
        after: None,
    };
    db.apply_keynote_library_patches(
        std::slice::from_ref(&patch),
        TransactionId(2),
        "KEYNOTEKEY DELETE",
    )
    .expect("clear");
    assert_eq!(db.keynote_library(), None);
    let snapshot = snapshot(&db);
    assert!(!snapshot.has_keynote_library());
    assert!(snapshot.tables.get(TableKind::KeynoteLibrary).is_none());
}

#[test]
fn the_builder_installs_a_decoded_table() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    let next = table(vec![entry("A1", "Wall")]);
    builder
        .set_keynote_library(Some(next.clone()))
        .expect("builder setter");
    let db = builder.finish().expect("finish");
    assert_eq!(db.keynote_library(), Some(next));
}

#[test]
fn get_matches_the_key_exactly_and_returns_the_library_text() {
    let table = table(vec![
        entry("A1", "Wall"),
        entry("a2", "Lowercase key"),
        entry("EW-1.2/A_9:#", "Punctuated"),
    ]);
    assert_eq!(table.get("A1").map(|e| e.text.as_str()), Some("Wall"));
    assert_eq!(
        table.get("a2").map(|e| e.text.as_str()),
        Some("Lowercase key")
    );
    assert_eq!(
        table.get("EW-1.2/A_9:#").map(|e| e.text.as_str()),
        Some("Punctuated")
    );
    assert_eq!(table.get("A"), None);
    assert_eq!(table.get("a1"), None, "the lookup is case-sensitive");
}

#[test]
fn boundary_lengths_are_accepted_with_internal_spaces_in_text() {
    let key = "K".repeat(KEYNOTE_LIBRARY_KEY_MAX_CHARS);
    let text = format!(
        "{}  with spaces",
        "T".repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS - 13)
    );
    assert_eq!(text.chars().count(), KEYNOTE_LIBRARY_TEXT_MAX_CHARS);
    let entry = entry(&key, &text);
    let table = table(vec![entry.clone()]);
    assert_eq!(table.get(&key), Some(&entry));
    let mut db = empty_db();
    db.apply_keynote_library(table.clone(), TransactionId(1), "seed")
        .unwrap();
    let snapshot = snapshot(&db);
    let loaded = DrawingDatabase::from_snapshot(&snapshot).unwrap();
    assert_eq!(loaded.keynote_library(), Some(table));
}

#[test]
fn malformed_keynote_library_rows_are_refused() {
    let mut db = empty_db();
    let next = table(vec![entry("A1", "Wall")]);
    db.apply_keynote_library(next, TransactionId(1), "seed")
        .unwrap();
    let rows = snapshot(&db)
        .tables
        .get(TableKind::KeynoteLibrary)
        .unwrap()
        .to_vec();

    let mut empty_table = snapshot(&db);
    empty_table
        .tables
        .set(TableKind::KeynoteLibrary, Vec::new());
    let error = DrawingDatabase::from_snapshot(&empty_table).expect_err("empty table");
    assert!(
        format!("{error:?}").contains("tables/keynote-library.json"),
        "{error:?}"
    );

    let mut extra = snapshot(&db);
    let mut bad_row = rows[0].clone();
    bad_row
        .as_object_mut()
        .unwrap()
        .insert("extra".into(), serde_json::json!(1));
    extra.tables.set(TableKind::KeynoteLibrary, vec![bad_row]);
    let error = DrawingDatabase::from_snapshot(&extra).expect_err("unknown field");
    assert!(
        format!("{error:?}").contains("tables/keynote-library.json"),
        "{error:?}"
    );

    let good = serde_json::json!({ "key": "A1", "text": "Wall" });
    for (label, bad) in [
        ("missing key", serde_json::json!({ "text": "Wall" })),
        ("missing text", serde_json::json!({ "key": "A1" })),
        (
            "non-string key",
            serde_json::json!({ "key": 1, "text": "Wall" }),
        ),
        (
            "non-string text",
            serde_json::json!({ "key": "A1", "text": null }),
        ),
        (
            "blank key",
            serde_json::json!({ "key": "", "text": "Wall" }),
        ),
        (
            "untrimmed key",
            serde_json::json!({ "key": " A1", "text": "Wall" }),
        ),
        (
            "control character in key",
            serde_json::json!({ "key": "A\u{0007}1", "text": "Wall" }),
        ),
        (
            "internal whitespace in key",
            serde_json::json!({ "key": "A 1", "text": "Wall" }),
        ),
        (
            "over-long key",
            serde_json::json!({ "key": "k".repeat(65), "text": "Wall" }),
        ),
        ("blank text", serde_json::json!({ "key": "A1", "text": "" })),
        (
            "untrimmed text",
            serde_json::json!({ "key": "A1", "text": "Wall " }),
        ),
        (
            "control character in text",
            serde_json::json!({ "key": "A1", "text": "Wa\u{0007}ll" }),
        ),
        (
            "multi-line text",
            serde_json::json!({ "key": "A1", "text": "Wall\nOther" }),
        ),
        (
            "DEL in text",
            serde_json::json!({ "key": "A1", "text": "Wa\u{007f}ll" }),
        ),
        (
            "C1 control in text",
            serde_json::json!({ "key": "A1", "text": "Wa\u{0085}ll" }),
        ),
        (
            "over-long text",
            serde_json::json!({ "key": "A1", "text": "t".repeat(129) }),
        ),
        ("row is not an object", serde_json::json!(["A1", "Wall"])),
    ] {
        let mut bad_snapshot = snapshot(&db);
        bad_snapshot
            .tables
            .set(TableKind::KeynoteLibrary, vec![bad]);
        let error = DrawingDatabase::from_snapshot(&bad_snapshot)
            .expect_err(&format!("{label} is refused"));
        assert!(
            format!("{error:?}").contains("tables/keynote-library.json"),
            "{label}: {error:?}"
        );
    }

    for (label, rows) in [
        ("duplicate keys", vec![good.clone(), good.clone()]),
        (
            "unsorted keys",
            vec![
                serde_json::json!({ "key": "Zeta", "text": "Last" }),
                good.clone(),
            ],
        ),
    ] {
        let mut bad_snapshot = snapshot(&db);
        bad_snapshot.tables.set(TableKind::KeynoteLibrary, rows);
        let error = DrawingDatabase::from_snapshot(&bad_snapshot)
            .expect_err(&format!("{label} is refused"));
        assert!(
            format!("{error:?}").contains("tables/keynote-library.json"),
            "{label}: {error:?}"
        );
    }
}

#[test]
fn more_than_the_maximum_number_of_entries_is_refused() {
    let rows: Vec<serde_json::Value> = (0..=KEYNOTE_LIBRARY_MAX_ENTRIES)
        .map(|index| serde_json::json!({ "key": format!("K{index:03}"), "text": "Text" }))
        .collect();
    let mut bad_snapshot = snapshot(&empty_db());
    bad_snapshot.tables.set(TableKind::KeynoteLibrary, rows);
    let error = DrawingDatabase::from_snapshot(&bad_snapshot).expect_err("257 entries are refused");
    assert!(
        format!("{error:?}").contains("tables/keynote-library.json"),
        "{error:?}"
    );
    for count in [KEYNOTE_LIBRARY_MAX_ENTRIES, 1] {
        let rows: Vec<serde_json::Value> = (0..count)
            .map(|index| serde_json::json!({ "key": format!("K{index:03}"), "text": "Text" }))
            .collect();
        let mut ok = snapshot(&empty_db());
        ok.tables.set(TableKind::KeynoteLibrary, rows);
        DrawingDatabase::from_snapshot(&ok)
            .unwrap_or_else(|error| panic!("{count} entries must be accepted: {error}"));
    }
}
