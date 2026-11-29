#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const FONT_KEY: &str = "9f3a1c0d5e7b2468ace013579bdf2468.ttf";
pub(crate) const OTHER_FONT_KEY: &str = "1b074c2f2e0a5f3d9b7c1e8a6d4b2c0f.ttf";
pub(crate) const XREF_KEY: &str = "2c184d3f0e1b9a7c5d2e0f8b6a4c3e12.dwg";
pub(crate) const IMAGE_KEY: &str = "3d295e4f1a2c0b8d6e3f1a9c7b5d4e23.png";
pub(crate) fn font_bytes() -> Arc<[u8]> {
    Arc::from(vec![0x00u8, 0x01, 0x00, 0x00])
}
pub(crate) fn xref_bytes() -> Arc<[u8]> {
    Arc::from(b"AC1032".to_vec())
}
pub(crate) fn image_bytes() -> Arc<[u8]> {
    Arc::from(vec![0x89u8, 0x50, 0x4e, 0x47])
}
pub(crate) fn database_with_resources() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_resource(BundledKind::Font, FONT_KEY, "arial.ttf", font_bytes())
        .expect("font");
    builder
        .set_resource_source(BundledKind::Font, FONT_KEY, Some("C:/proj/fonts/arial.ttf"))
        .expect("font source");
    builder
        .insert_resource(BundledKind::Xref, XREF_KEY, "STRUCT", xref_bytes())
        .expect("xref");
    builder
        .insert_resource(BundledKind::Image, IMAGE_KEY, "logo.png", image_bytes())
        .expect("image");
    builder.finish().expect("database")
}
pub(crate) fn snapshot_of(db: &DrawingDatabase) -> DocumentSnapshot {
    db.snapshot(
        UnitContext::drawing_units(),
        DocumentIdentity::Temporary(1),
        Vec::new(),
        Revision(1),
    )
    .expect("snapshot")
}

// ---------------------------------------------------------------------------
// Insert-time refusals.
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn insert_resource_refuses_a_key_the_archive_could_not_name() {
    for (kind, key) in [
        // Paths, separators and traversal never name an entry.
        (BundledKind::Font, "/tmp/arial.ttf".to_string()),
        (BundledKind::Font, "resources/arial.ttf".to_string()),
        (BundledKind::Font, "..".to_string()),
        (BundledKind::Font, "C:\\fonts\\arial.ttf".to_string()),
        // Case is never normalised.
        (BundledKind::Font, FONT_KEY.to_uppercase()),
        (
            BundledKind::Font,
            "9f3a1c0d5e7b2468ace013579bdf2468.TTF".to_string(),
        ),
        // Not in this kind's allowlist.
        (
            BundledKind::Font,
            "9f3a1c0d5e7b2468ace013579bdf2468.png".to_string(),
        ),
        (BundledKind::Image, FONT_KEY.to_string()),
        (BundledKind::Xref, FONT_KEY.to_string()),
        // Not the canonical hex prefix.
        (BundledKind::Font, "arial.ttf".to_string()),
        (BundledKind::Font, "9f3a.ttf".to_string()),
        (
            BundledKind::Font,
            "9f3a1c0d5e7b2468ace013579bdf24689.ttf".to_string(),
        ),
        (BundledKind::Font, String::new()),
    ] {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        let error = builder
            .insert_resource(kind, &key, "arial.ttf", font_bytes())
            .expect_err("an invalid key must be refused");
        assert!(
            matches!(&error, CadError::InvalidInput(_)),
            "{kind} {key:?}: {error:?}"
        );
        assert!(
            error.to_string().contains("resource.unsupported_kind"),
            "{kind} {key:?}: {error}"
        );
    }
    // The canonical form is accepted for every kind.
    for (kind, key) in [
        (BundledKind::Font, FONT_KEY),
        (BundledKind::Xref, XREF_KEY),
        (BundledKind::Image, IMAGE_KEY),
    ] {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        builder
            .insert_resource(kind, key, "name", font_bytes())
            .expect("canonical key");
    }
}
#[test]
pub(crate) fn insert_resource_refuses_an_empty_payload_or_name() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    let error = builder
        .insert_resource(
            BundledKind::Font,
            FONT_KEY,
            "arial.ttf",
            Arc::from(Vec::new()),
        )
        .expect_err("a zero-byte font can never resolve");
    assert!(
        error.to_string().contains("resource.unavailable"),
        "{error}"
    );

    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for name in ["", "   "] {
        let error = builder
            .insert_resource(BundledKind::Font, FONT_KEY, name, font_bytes())
            .expect_err("a nameless resource is unreachable");
        assert!(matches!(&error, CadError::InvalidInput(_)), "{error:?}");
        assert!(error.to_string().contains("empty logical name"), "{error}");
    }
}
#[test]
pub(crate) fn insert_resource_is_idempotent_for_one_content_addressed_key() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_resource(BundledKind::Font, FONT_KEY, "arial.ttf", font_bytes())
        .expect("first");
    builder
        .insert_resource(BundledKind::Font, FONT_KEY, "arial.ttf", font_bytes())
        .expect("the same key and bytes are a no-op");
    // Different bytes under one content-addressed key is a caller bug, not a
    // silent replace: whatever references the key must keep its payload.
    assert!(builder
        .insert_resource(BundledKind::Font, FONT_KEY, "arial.ttf", xref_bytes())
        .is_err());
    // Same bytes, different logical name: one payload cannot answer to two names.
    let error = builder
        .insert_resource(BundledKind::Font, FONT_KEY, "arial-bold.ttf", font_bytes())
        .expect_err("a second name for one key");
    assert!(
        error.to_string().contains("resource.name_conflict"),
        "{error}"
    );

    let db = builder.finish().expect("database");
    assert_eq!(db.resources().count(), 1);
    assert_eq!(
        db.resource_name(BundledKind::Font, FONT_KEY),
        Some("arial.ttf")
    );
}
#[test]
pub(crate) fn a_second_key_cannot_claim_a_used_name() {
    // Distinct bytes, same logical name, same kind: the name would resolve to
    // two payloads, so it is refused (ADR-0040 D4).
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_resource(BundledKind::Font, FONT_KEY, "arial.ttf", font_bytes())
        .expect("first");
    let error = builder
        .insert_resource(
            BundledKind::Font,
            OTHER_FONT_KEY,
            "arial.ttf",
            Arc::from(vec![7u8, 7, 7]),
        )
        .expect_err("duplicate name");
    assert!(matches!(&error, CadError::InvalidInput(_)), "{error:?}");
    assert!(
        error.to_string().contains("resource.name_conflict"),
        "{error}"
    );
    assert!(error.to_string().contains(FONT_KEY), "{error}");

    // `(kind, name)` is the uniqueness key, so the same name is fine for another
    // kind (an image and a font may both be called `logo`).
    builder
        .insert_resource(BundledKind::Image, IMAGE_KEY, "arial.ttf", image_bytes())
        .expect("a name is unique per kind, not globally");
}

// ---------------------------------------------------------------------------
// Snapshot round trip.
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn resources_name_mapping_and_sources_round_trip_through_a_snapshot() {
    let db = database_with_resources();
    let snapshot = snapshot_of(&db);
    assert_eq!(snapshot.resources.len(), 3);
    assert_eq!(
        snapshot.resource_names[&(BundledKind::Font, FONT_KEY.to_string())],
        "arial.ttf"
    );
    assert_eq!(
        snapshot.resource_sources[&(BundledKind::Font, FONT_KEY.to_string())],
        Some("C:/proj/fonts/arial.ttf".to_string())
    );
    // An unrecorded source is simply absent from the map: "no path" and
    // `Some(None)` mean the same thing, and the table writes both as `null`.
    assert_eq!(
        snapshot
            .resource_sources
            .get(&(BundledKind::Xref, XREF_KEY.to_string())),
        None
    );

    let hydrated = DrawingDatabase::from_snapshot(&snapshot).expect("hydrate");
    // Bytes are document state: identical, not merely the same length.
    assert_eq!(
        hydrated
            .resource(BundledKind::Font, FONT_KEY)
            .map(|bytes| &bytes[..]),
        Some(&font_bytes()[..])
    );
    assert_eq!(
        hydrated
            .resource(BundledKind::Xref, XREF_KEY)
            .map(|bytes| &bytes[..]),
        Some(&xref_bytes()[..])
    );
    assert_eq!(
        hydrated
            .resource(BundledKind::Image, IMAGE_KEY)
            .map(|bytes| &bytes[..]),
        Some(&image_bytes()[..])
    );
    // The key ⇄ name mapping is identical in both directions.
    for (kind, key, name) in [
        (BundledKind::Font, FONT_KEY, "arial.ttf"),
        (BundledKind::Xref, XREF_KEY, "STRUCT"),
        (BundledKind::Image, IMAGE_KEY, "logo.png"),
    ] {
        assert_eq!(hydrated.resource_name(kind, key), Some(name));
        assert_eq!(hydrated.resource_key_for_name(kind, name), Some(key));
        assert_eq!(db.resource_name(kind, key), Some(name));
        assert_eq!(db.resource_key_for_name(kind, name), Some(key));
    }
    assert_eq!(
        hydrated.resource_source(BundledKind::Font, FONT_KEY),
        Some("C:/proj/fonts/arial.ttf")
    );
    assert_eq!(hydrated.resource_source(BundledKind::Xref, XREF_KEY), None);

    // A name is scoped to its kind: the xref named `STRUCT` does not answer as a
    // font, and an unknown name is `None` (never a guessed path).
    assert_eq!(
        hydrated.resource_key_for_name(BundledKind::Font, "STRUCT"),
        None
    );
    assert_eq!(
        hydrated.resource_key_for_name(BundledKind::Font, "missing.ttf"),
        None
    );
    assert_eq!(
        hydrated.resource(BundledKind::Font, XREF_KEY),
        None,
        "the same key text under another kind is a different resource"
    );

    // Snapshot -> database -> snapshot is a fixed point, bytes included.
    let again = snapshot_of(&hydrated);
    assert_eq!(again, snapshot);
    assert!(
        again.bytes_equal(&snapshot),
        "the payload bytes survive the round trip"
    );
}
#[test]
pub(crate) fn embed_resources_is_document_state_and_survives_a_snapshot() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_resource(BundledKind::Font, FONT_KEY, "arial.ttf", font_bytes())
        .expect("font");
    builder.set_embed_resources(true);
    let db = builder.finish().expect("database");
    assert!(db.embed_resources());

    let snapshot = snapshot_of(&db);
    assert!(snapshot.header.embed_resources);
    let hydrated = DrawingDatabase::from_snapshot(&snapshot).expect("hydrate");
    assert!(
        hydrated.embed_resources(),
        "the toggle is document state, not a carrier preference"
    );

    // `false` is the default and survives a round trip as `false`.
    let plain = DrawingDatabaseBuilder::new(DatabaseId(2))
        .finish()
        .expect("database");
    assert!(!plain.embed_resources());
    let hydrated = DrawingDatabase::from_snapshot(&snapshot_of(&plain)).expect("hydrate");
    assert!(!hydrated.embed_resources());
}
#[test]
pub(crate) fn drop_resource_removes_the_payload_name_and_source() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_resource(BundledKind::Font, FONT_KEY, "arial.ttf", font_bytes())
        .expect("font");
    builder
        .set_resource_source(BundledKind::Font, FONT_KEY, Some("arial.ttf"))
        .expect("source");
    assert!(builder.drop_resource(BundledKind::Font, FONT_KEY));
    // Dropping an absent resource is a no-op, not an error: a collector running
    // twice over a changed policy must not fail.
    assert!(!builder.drop_resource(BundledKind::Font, FONT_KEY));

    let db = builder.finish().expect("database");
    assert!(db.resource(BundledKind::Font, FONT_KEY).is_none());
    assert!(db.resource_name(BundledKind::Font, FONT_KEY).is_none());
    assert!(db.resource_source(BundledKind::Font, FONT_KEY).is_none());
    assert_eq!(db.resources().count(), 0);
}
#[test]
pub(crate) fn set_resource_source_refuses_an_absent_resource() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    let error = builder
        .set_resource_source(BundledKind::Font, FONT_KEY, Some("arial.ttf"))
        .expect_err("provenance for an absent resource is unreachable");
    assert!(matches!(&error, CadError::Invariant(_)), "{error:?}");

    // An empty path records `None`, never a `Some("")` a resolver could open.
    builder
        .insert_resource(BundledKind::Font, FONT_KEY, "arial.ttf", font_bytes())
        .expect("font");
    builder
        .set_resource_source(BundledKind::Font, FONT_KEY, Some("  "))
        .expect("blank source");
    assert_eq!(
        builder
            .finish()
            .expect("db")
            .resource_source(BundledKind::Font, FONT_KEY),
        None
    );
}

// ---------------------------------------------------------------------------
// Table presence: `tables/resources.json` only when bytes exist (ADR-0040 D12).
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn a_document_without_resources_writes_no_resource_table_at_all() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(3));
    builder.set_embed_resources(false);
    let db = builder.finish().expect("database");
    let snapshot = snapshot_of(&db);
    assert!(snapshot.resources.is_empty());
    assert!(
        snapshot.tables.get(crate::TableKind::Resources).is_none(),
        "a plain document must not carry tables/resources.json: a pre-0040 reader \
         would refuse the entry it cannot model (D12)"
    );

    // Absence is "no resources", never an error: a document with no table loads
    // to an empty map and the round trip stays a fixed point.
    let hydrated = DrawingDatabase::from_snapshot(&snapshot).expect("hydrate without table");
    assert_eq!(hydrated.resources().count(), 0);
    assert!(hydrated.resource_names.is_empty());
    assert!(hydrated.resource_sources.is_empty());
    let again = snapshot_of(&hydrated);
    assert_eq!(again, snapshot);
    assert!(again.tables.get(crate::TableKind::Resources).is_none());
}
#[test]
pub(crate) fn a_document_with_resources_writes_the_resource_table() {
    let snapshot = snapshot_of(&database_with_resources());
    let rows = snapshot
        .tables
        .get(crate::TableKind::Resources)
        .expect("one resource means the mapping table exists");
    assert_eq!(rows.len(), 3, "one row per bundled resource");
}

// ---------------------------------------------------------------------------
// `tables/resources.json` row shape (ADR-0040 D4).
// ---------------------------------------------------------------------------
