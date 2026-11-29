#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_key_that_does_not_name_its_bytes_is_refused_on_write() {
    let mut snapshot = snapshot();
    let wrong = format!("{}.ttf", "0".repeat(32));
    let id = (BundledKind::Font, wrong.clone());
    snapshot.resources.insert(id.clone(), Arc::from(FONT));
    snapshot.resource_names.insert(id, "arial.ttf".to_string());
    // Both representations agree, so the refusal is the key/content invariant and
    // not the mapping check.
    add_row(&mut snapshot, BundledKind::Font, &wrong, "arial.ttf", None);

    let mut sink = MemorySink::new();
    let error = ZipDocumentStore::new()
        .write(&snapshot, &ChangeScope::default(), &mut sink)
        .expect_err("a wrong key must refuse the save");
    // A collector that computed the wrong key is not a corrupt document: F4's
    // distinct write-side marker, not `ymodel.invalid_document`.
    assert_eq!(error.marker, markers::RESOURCE_INVALID_KEY, "{error}");
    assert!(
        error.to_string().contains("does not name its own payload"),
        "{error}"
    );
    assert!(
        sink.committed_bytes().is_none(),
        "a refused save commits nothing"
    );
}
#[test]
pub(crate) fn a_name_edited_in_one_representation_only_refuses_the_save() {
    let mut document = snapshot();
    let key = add_resource(
        &mut document,
        BundledKind::Font,
        "arial.ttf",
        "ttf",
        FONT,
        Some("C:/proj/fonts/arial.ttf"),
    );
    // Edit only `resource_names`: the row still says "arial.ttf".
    document
        .resource_names
        .insert((BundledKind::Font, key.clone()), "renamed.ttf".to_string());
    let mut sink = MemorySink::new();
    let error = ZipDocumentStore::new()
        .write(&document, &ChangeScope::default(), &mut sink)
        .expect_err("a name edited in one place must refuse the save");
    assert_eq!(error.marker, markers::INVALID_DOCUMENT, "{error}");
    assert!(error.to_string().contains("disagree"), "{error}");
    assert!(sink.committed_bytes().is_none());

    // Same for `resource_sources`: a different path in the map than in the row.
    let mut edited = snapshot();
    let key = add_resource(
        &mut edited,
        BundledKind::Font,
        "arial.ttf",
        "ttf",
        FONT,
        Some("C:/proj/fonts/arial.ttf"),
    );
    edited.resource_sources.insert(
        (BundledKind::Font, key),
        Some("D:/elsewhere/arial.ttf".to_string()),
    );
    let mut sink = MemorySink::new();
    let error = ZipDocumentStore::new()
        .write(&edited, &ChangeScope::default(), &mut sink)
        .expect_err("a source edited in one place must refuse the save");
    assert_eq!(error.marker, markers::INVALID_DOCUMENT, "{error}");
    assert!(sink.committed_bytes().is_none());
}
#[test]
pub(crate) fn rows_without_payloads_are_refused_not_written_as_a_lower_minor() {
    // A row names bytes the snapshot does not carry. Writing it would produce an
    // archive this build's own reader refuses (`check_mapping`), so the save is
    // refused instead — the only choice that cannot emit an unopenable file.
    let mut snapshot = snapshot();
    add_row(
        &mut snapshot,
        BundledKind::Font,
        &format!("{}.ttf", "0".repeat(32)),
        "arial.ttf",
        None,
    );
    let mut sink = MemorySink::new();
    let error = ZipDocumentStore::new()
        .write(&snapshot, &ChangeScope::default(), &mut sink)
        .expect_err("a row without a payload must refuse the save");
    assert_eq!(error.marker, markers::INVALID_DOCUMENT, "{error}");
    assert!(
        sink.committed_bytes().is_none(),
        "no archive may be committed at all"
    );
}
#[test]
pub(crate) fn a_key_that_does_not_name_its_bytes_is_refused_on_read_too() {
    let mut snapshot = snapshot();
    let key = add_resource(
        &mut snapshot,
        BundledKind::Font,
        "arial.ttf",
        "ttf",
        FONT,
        None,
    );
    let (base, _) = write_snapshot(&mut ZipDocumentStore::new(), &snapshot);

    // A canonical-looking key whose hex prefix is not this payload's digest. The
    // manifest still describes the bytes, so only the key/content check can catch
    // it — and it must, or the next save would raw-copy the stale bytes.
    let wrong = format!("{}.ttf", "0".repeat(32));
    let archive = rename_entry(
        &base,
        &format!("resources/font/{key}"),
        &format!("resources/font/{wrong}"),
    );
    let error = read_archive(&archive).expect_err("key/content mismatch");
    assert_eq!(error.marker, markers::INVALID_DOCUMENT, "{error}");
    assert!(
        error.to_string().contains("does not name its own payload"),
        "{error}"
    );
}
#[test]
pub(crate) fn illegal_key_forms_are_refused_on_write_and_yield_unsupported_minor_on_read() {
    let hex = &sha256_hex(FONT)[..32];
    for key in [
        "../x.ttf".to_string(),
        "/tmp/x.ttf".to_string(),
        format!("{hex}.TTF"),
        format!("{hex}.docx"),
    ] {
        let mut snapshot = snapshot();
        let id = (BundledKind::Font, key.clone());
        snapshot.resources.insert(id.clone(), Arc::from(FONT));
        snapshot.resource_names.insert(id, "arial.ttf".to_string());
        let mut sink = MemorySink::new();
        let error = ZipDocumentStore::new()
            .write(&snapshot, &ChangeScope::default(), &mut sink)
            .expect_err(&key);
        assert_eq!(
            error.marker,
            markers::RESOURCE_UNSUPPORTED_KIND,
            "{key}: {error}"
        );
    }

    // A **listed** entry with a non-canonical path is a newer writer's data: the
    // version gate refuses it instead of dropping the bytes on the next save.
    let mut snapshot = snapshot();
    add_resource(
        &mut snapshot,
        BundledKind::Font,
        "arial.ttf",
        "ttf",
        FONT,
        None,
    );
    let (base, _) = write_snapshot(&mut ZipDocumentStore::new(), &snapshot);
    for path in [
        "resources/font/../x.ttf".to_string(),
        format!("resources/font/{}.TTF", "0".repeat(32)),
    ] {
        let archive = with_listed_entry(&base, &path, b"a blob");
        let error = read_archive(&archive).expect_err(&path);
        assert_eq!(error.marker, markers::UNSUPPORTED_MINOR, "{path}: {error}");
    }
}

// ------------------------------------------------------- foreign collision ---
#[test]
pub(crate) fn a_foreign_blob_at_a_resource_path_is_taken_over_or_refused() {
    let mut snapshot = snapshot();
    let key = add_resource(
        &mut snapshot,
        BundledKind::Font,
        "arial.ttf",
        "ttf",
        FONT,
        None,
    );
    let path = format!("resources/font/{key}");
    let (first, _) = write_snapshot(&mut ZipDocumentStore::new(), &snapshot);

    // Same bytes, but the previous archive does not list them: the modelled entry
    // is the same asset, so it takes over without a conflict (D8).
    let previous = unlist(&first, &path);
    let mut store = ZipDocumentStore::new().with_previous(Some(previous));
    let (second, _) = write_snapshot(&mut store, &snapshot);
    let (entries, manifest) = explode(&second);
    assert_eq!(
        entries
            .iter()
            .find(|(name, _)| name == &path)
            .expect("the resource is still written")
            .1,
        FONT
    );
    assert_eq!(
        manifest_entry(&manifest, &path)["foreign"],
        Value::Bool(false)
    );

    // Different bytes at the same content-addressed path are a real conflict.
    let previous = replace_unlisted(&first, &path, b"different bytes entirely");
    let mut store = ZipDocumentStore::new().with_previous(Some(previous));
    let mut sink = MemorySink::new();
    let error = store
        .write(&snapshot, &ChangeScope::default(), &mut sink)
        .expect_err("different bytes must refuse the save");
    assert_eq!(error.marker, markers::RESOURCE_CONFLICT, "{error}");
    assert!(sink.committed_bytes().is_none());
}

// -------------------------------------------------------------- retention ---
#[test]
pub(crate) fn a_resource_only_archive_is_kept_as_the_next_save_s_base() {
    let mut snapshot = snapshot();
    add_resource(
        &mut snapshot,
        BundledKind::Image,
        "logo.png",
        "png",
        b"\x89PNG\r\n\x1a\nbody",
        None,
    );
    let (bytes, _) = write_snapshot(&mut ZipDocumentStore::new(), &snapshot);
    assert!(
        explode(&bytes).1["entries"]
            .as_array()
            .expect("entries")
            .iter()
            .all(|record| record["foreign"] != Value::Bool(true)),
        "fixture precondition: no foreign entries"
    );

    // D18: read keeps the archive because a modelled resource is a raw-copy base.
    let mut store = ZipDocumentStore::new();
    let mut source = MemorySource::new(bytes.clone());
    let loaded = store.read(&mut source).expect("read");
    assert!(
        store.previous_archive().is_some(),
        "a resource entry must be enough to keep the previous bytes"
    );
    assert_eq!(loaded.manifest.foreign_entries, Vec::<String>::new());

    let (resaved, report) = write_snapshot(&mut store, &loaded.snapshot);
    assert_eq!(report.entries_copied, 1, "{report:?}");
    // The copy proves the base was kept; the payload is what reopens.
    let (entries, _) = explode(&resaved);
    assert!(
        entries
            .iter()
            .any(|(name, _)| name.starts_with("resources/")),
        "the resource survived the load → save cycle"
    );
    let reloaded = read_archive(&resaved).expect("reopen");
    assert_eq!(reloaded.snapshot, loaded.snapshot);
    // Saving again from the copied archive is byte-identical: a raw copy is a
    // fixed point even though it re-writes the local header once.
    let mut store = ZipDocumentStore::new().with_previous(Some(resaved.clone()));
    let (third, _) = write_snapshot(&mut store, &reloaded.snapshot);
    assert_eq!(third, resaved);
}
/// The map the reader hands back is the same `(kind, key)` map the snapshot had.
#[test]
pub(crate) fn the_loaded_resource_map_is_keyed_by_kind_and_key() {
    let mut snapshot = snapshot();
    let key = add_resource(
        &mut snapshot,
        BundledKind::Xref,
        "STRUCT",
        "dwg",
        FONT,
        None,
    );
    let (bytes, _) = write_snapshot(&mut ZipDocumentStore::new(), &snapshot);
    let loaded = read_archive(&bytes).expect("read");
    let expected: BTreeMap<(BundledKind, String), Arc<[u8]>> =
        BTreeMap::from([((BundledKind::Xref, key.clone()), Arc::from(FONT))]);
    assert_eq!(loaded.snapshot.resources, expected);
    assert_eq!(
        loaded.snapshot.resource_names[&(BundledKind::Xref, key)],
        "STRUCT"
    );
}
/// F2: a sourceless resource must survive `snapshot → database → snapshot`.
///
/// `cad-db` has one spelling for "no path" (the absent key, its builder removes
/// the entry). The store used to insert a `None` on read, so the reloaded snapshot
/// disagreed with the one the database produced and every load → save rewrote the
/// archive. This fixture starts from the **producer**, not from a hand-built map,
/// which is why the store-level round-trip tests could not see it.
#[test]
pub(crate) fn a_sourceless_resource_is_a_fixed_point_through_a_database() {
    let key = key_for(FONT, "ttf");
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(11));
    builder
        .insert_resource(BundledKind::Font, &key, "arial.ttf", Arc::from(FONT))
        .expect("insert the resource");
    builder
        .set_resource_source(BundledKind::Font, &key, None)
        .expect("clear the source path");
    let db = builder.finish().expect("build the database");
    let first = db
        .snapshot(
            UnitContext::drawing_units(),
            DocumentIdentity::Temporary(2),
            Vec::new(),
            Revision(3),
        )
        .expect("encode the snapshot");
    assert!(
        first.resource_sources.is_empty(),
        "fixture precondition: cad-db spells 'no path' by omitting the entry"
    );

    let (bytes, _) = write_snapshot(&mut ZipDocumentStore::new(), &first);
    let loaded = read_archive(&bytes).expect("read");
    // The `source: null` row must not resurrect a `None` entry on read.
    assert!(
        loaded.snapshot.resource_sources.is_empty(),
        "read must not invent a second spelling for 'no path'"
    );
    assert_eq!(
        &loaded.snapshot.resources[&(BundledKind::Font, key.clone())][..],
        FONT
    );
    // The row still carries `source: null`, so nothing was lost on disk.
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Resources)
        .expect("the mapping table");
    assert_eq!(rows[0]["source"], Value::Null);

    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("hydrate");
    let second = reopened
        .snapshot(
            UnitContext::drawing_units(),
            DocumentIdentity::Temporary(2),
            Vec::new(),
            Revision(3),
        )
        .expect("encode the snapshot again");
    assert_eq!(
        second, loaded.snapshot,
        "snapshot → database → snapshot is a fixed point"
    );
    assert!(second.bytes_equal(&loaded.snapshot));
}
