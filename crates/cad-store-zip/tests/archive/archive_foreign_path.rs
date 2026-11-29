#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const FOREIGN_PATH: &str = "raw/source-17.bin";
pub(crate) const FOREIGN_BODY: &[u8] = b"\x00\x01\x02opaque source bytes\xff";

// ---------------------------------------------------------------- fixtures ---
pub(crate) fn header(serial: u128) -> DocumentHeader {
    DocumentHeader {
        database: DatabaseId(7),
        units: UnitContext {
            source: Unit::Millimeter,
            display: Unit::Meter,
            display_per_source: Some(0.001),
            decimal_places: 4,
        },
        identity: DocumentIdentity::Temporary(serial),
        resource_keys: vec!["arial.ttf".to_string(), "logo.png".to_string()],
        embed_resources: false,
        application_domain: None,
        // Header variables are owned by `cad-db`; the store only carries them.
        variables: serde_json::json!({}),
        next: IdCounters {
            entity: 41,
            block: 2,
            layer: 4,
            layout: 2,
            style: 3,
            dim_style: 1,
            mleader_style: 1,
            linetype: 3,
            scale: 2,
        },
    }
}
pub(crate) fn element(seq: u128, class: &str) -> Value {
    serde_json::json!({
        "id": EntityId(seq).persistent().raw(),
        "class": class,
        "layer": 1,
        "geometry": {"start": [0.0, 0.0, 0.0], "end": [1.0, 2.0, 0.0]},
    })
}
/// Two models, two shards, three tables — the smallest document that exercises
/// every kind of entry the format has.
pub(crate) fn snapshot() -> DocumentSnapshot {
    let models = vec![
        ModelRecord {
            key: ModelKey::ModelSpace,
            kind: ModelKind::ModelSpace,
            name: Some("Model".to_string()),
            owner: None,
        },
        ModelRecord {
            key: ModelKey::Paper(LayoutId(1)),
            kind: ModelKind::PaperSpace,
            name: Some("Layout 1".to_string()),
            owner: Some(EntityId(9).persistent()),
        },
    ];
    // Order matters for equality: the reader returns models sorted by model id and
    // shards sorted by (model id, shard index).
    let shards = vec![
        ShardSnapshot {
            model: ModelKey::ModelSpace,
            shard: Shard(0),
            elements: vec![
                ElementSnapshot {
                    id: EntityId(1),
                    payload: element(1, "cad:Line"),
                },
                ElementSnapshot {
                    id: EntityId(2),
                    payload: element(2, "cad:Circle"),
                },
            ],
        },
        ShardSnapshot {
            model: ModelKey::Paper(LayoutId(1)),
            shard: Shard(0),
            elements: vec![ElementSnapshot {
                id: EntityId(9),
                payload: element(9, "cad:Text"),
            }],
        },
    ];
    let mut document = DocumentSnapshot {
        header: header(3),
        revision: Revision(12),
        models,
        shards,
        tables: Default::default(),
        textures: Default::default(),
        resources: Default::default(),
        resource_names: Default::default(),
        resource_sources: Default::default(),
    };
    document.tables.set(
        TableKind::Layers,
        vec![
            serde_json::json!({"id": 1, "name": "0", "color": 7}),
            serde_json::json!({"id": 2, "name": "Walls", "color": 1}),
        ],
    );
    document.tables.set(
        TableKind::Styles,
        vec![serde_json::json!({"id": 1, "name": "Standard", "height": 2.5})],
    );
    document.tables.set(
        TableKind::Blocks,
        vec![serde_json::json!({"id": 1, "name": "Door"})],
    );
    document
}
pub(crate) fn write_snapshot(
    store: &mut ZipDocumentStore,
    snapshot: &DocumentSnapshot,
) -> (Vec<u8>, cad_db::SaveReport) {
    let mut sink = MemorySink::new();
    let report = store
        .write(snapshot, &ChangeScope::default(), &mut sink)
        .expect("write");
    let bytes = sink.committed_bytes().expect("committed").to_vec();
    (bytes, report)
}
pub(crate) fn archive_bytes(snapshot: &DocumentSnapshot) -> Vec<u8> {
    write_snapshot(&mut ZipDocumentStore::new(), snapshot).0
}
pub(crate) fn read_archive(bytes: &[u8]) -> Result<cad_db::LoadedDocument, StoreError> {
    let mut source = MemorySource::new(bytes.to_vec());
    ZipDocumentStore::new().read(&mut source)
}

// ------------------------------------------------------- archive surgery ----
/// Add entries this build does not model to `base`.
///
/// `listed` decides whether the entry also appears in `manifest.entries` as an
/// `opaque` foreign record — the two shapes a foreign entry really takes (a
/// conformant writer's unlisted blob, and this store's own record of one it
/// carried over).
pub(crate) fn with_foreign(base: &[u8], path: &str, body: &[u8], listed: bool) -> Vec<u8> {
    let (mut entries, mut manifest) = explode(base);
    entries.push((path.to_string(), body.to_vec()));
    if listed {
        manifest["entries"]
            .as_array_mut()
            .expect("entries")
            .push(v2_record(path, "opaque", body, Some(body)));
        manifest["entries"]
            .as_array_mut()
            .expect("entries")
            .sort_by(|left, right| left["path"].as_str().cmp(&right["path"].as_str()));
    }
    // `assemble` writes the unlisted entry `Stored` verbatim and frames the
    // modelled JSON entries, so the archive is a valid v2 container.
    assemble(&entries, &manifest)
}
/// Replace one entry's bytes, leaving `manifest.json` untouched (tampering).
pub(crate) fn tamper(base: &[u8], path: &str, body: &[u8]) -> Vec<u8> {
    let (entries, manifest) = explode(base);
    let entries: Vec<(String, Vec<u8>)> = if body.is_empty() {
        entries
            .into_iter()
            .filter(|(name, _)| name != path)
            .collect()
    } else {
        entries
            .into_iter()
            .map(|(name, old)| {
                if name == path {
                    (name, body.to_vec())
                } else {
                    (name, old)
                }
            })
            .collect()
    };
    assemble(&entries, &manifest)
}
/// Patch `manifest.json` and leave every entry payload alone.
pub(crate) fn patch_manifest(base: &[u8], patch: impl FnOnce(&mut Value)) -> Vec<u8> {
    with_manifest(base, patch)
}
/// Write entries with no `manifest.json` at all: not an archive this store opens.
pub(crate) fn write_entries_without_manifest(
    entries: &[(String, Vec<u8>, CompressionMethod)],
) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let mut sorted = entries.to_vec();
    sorted.sort_by(|left, right| left.0.cmp(&right.0));
    for (name, body, method) in &sorted {
        let options = SimpleFileOptions::default()
            .compression_method(*method)
            .last_modified_time(DateTime::default());
        writer.start_file(name.as_str(), options).expect("start");
        writer.write_all(body).expect("body");
    }
    writer.finish().expect("finish").into_inner()
}

// ------------------------------------------------------------------ tests ---
#[test]
pub(crate) fn a_snapshot_survives_a_full_round_trip_with_a_foreign_entry() {
    let snapshot = snapshot();
    let previous = with_foreign(&archive_bytes(&snapshot), FOREIGN_PATH, FOREIGN_BODY, true);

    let mut store = ZipDocumentStore::new().with_previous(Some(previous));
    let (bytes, report) = write_snapshot(&mut store, &snapshot);

    // The save encoded the document entries and copied the foreign one through.
    // Untouched shards are raw-copied too now (Phase 2), so the count is an
    // aggregate; the structural checks below prove which entry was preserved.
    assert_eq!(report.saved_revision, Revision(12));
    assert!(report.entries_written >= 6, "{report:?}");
    assert!(report.entries_copied >= 1, "{report:?}");
    assert_eq!(
        report.sha256, None,
        "the sink cannot report the archive hash"
    );
    assert_eq!(report.bytes_written, bytes.len() as u64);

    let loaded = read_archive(&bytes).expect("read back");
    assert_eq!(loaded.snapshot, snapshot, "the document is a fixed point");
    // `PartialEq` compares only keys and lengths for binary payloads (ADR-0040
    // D16), so the shaping assertion above cannot catch corrupted bytes.
    assert!(
        loaded.snapshot.bytes_equal(&snapshot),
        "textures/resources must survive byte for byte"
    );
    assert_eq!(loaded.snapshot.revision, loaded.manifest.saved_revision);
    assert_eq!(
        loaded.manifest.foreign_entries,
        vec![FOREIGN_PATH.to_string()]
    );

    // The foreign bytes are byte-identical, and still outside the model.
    let (entries, manifest) = explode(&bytes);
    let carried = entries
        .iter()
        .find(|(name, _)| name == FOREIGN_PATH)
        .expect("foreign entry preserved");
    assert_eq!(carried.1, FOREIGN_BODY);
    let record = manifest["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .find(|record| record["path"] == FOREIGN_PATH)
        .expect("recorded");
    assert_eq!(record["foreign"], Value::Bool(true));
    assert_eq!(record["codec"], Value::String("opaque".to_string()));
    assert_eq!(record["sha256"], Value::String(sha256_hex(FOREIGN_BODY)));
    // An opaque entry is never decoded, so this contract records no stored
    // payload digest for it (the copied source record is inherited verbatim).
    assert_eq!(record["sha256_c"], Value::Null);
}
#[test]
pub(crate) fn an_unlisted_foreign_entry_is_preserved_too() {
    // The shape another writer's archive takes: an entry nothing records.
    let snapshot = snapshot();
    let previous = with_foreign(&archive_bytes(&snapshot), FOREIGN_PATH, FOREIGN_BODY, false);

    let mut store = ZipDocumentStore::new().with_previous(Some(previous));
    let (bytes, report) = write_snapshot(&mut store, &snapshot);
    // The foreign entry plus the shards this scope leaves untouched.
    assert!(report.entries_copied >= 1, "{report:?}");

    let (entries, manifest) = explode(&bytes);
    assert_eq!(
        entries
            .iter()
            .find(|(name, _)| name == FOREIGN_PATH)
            .map(|(_, body)| body.as_slice()),
        Some(FOREIGN_BODY)
    );
    // It is now recorded, with hashes measured from the bytes (no `sha256_c`: the
    // compressed bytes are not reachable through the zip reader's public API).
    let record = manifest["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .find(|record| record["path"] == FOREIGN_PATH)
        .expect("recorded");
    assert_eq!(record["sha256"], Value::String(sha256_hex(FOREIGN_BODY)));
    assert_eq!(record["len"], Value::from(FOREIGN_BODY.len() as u64));
    assert_eq!(record["sha256_c"], Value::Null);

    // And a second load → save cycle still keeps it, now via the recorded hash.
    let mut store = ZipDocumentStore::new();
    let mut source = MemorySource::new(bytes);
    let loaded = store.read(&mut source).expect("read");
    assert_eq!(
        loaded.manifest.foreign_entries,
        vec![FOREIGN_PATH.to_string()]
    );
    let (bytes, report) = write_snapshot(&mut store, &loaded.snapshot);
    assert!(report.entries_copied >= 1, "{report:?}");
    let (entries, _) = explode(&bytes);
    assert!(entries.iter().any(|(name, _)| name == FOREIGN_PATH));
}
#[test]
pub(crate) fn a_newer_read_version_is_refused_before_anything_else_is_parsed() {
    let base = archive_bytes(&snapshot());
    // Break a modelled entry as well: if the gate ran late, this would surface as
    // INVALID_DOCUMENT instead of UNSUPPORTED_VERSION.
    let broken = tamper(&base, DOCUMENT_ENTRY, b"not json at all");
    let archive = patch_manifest(&broken, |manifest| {
        // `2` is this build's current read version; `3` is newer.
        manifest["format"]["read"] = Value::from(3);
    });
    let error = read_archive(&archive).expect_err("refused");
    assert_eq!(error.marker, markers::UNSUPPORTED_VERSION, "{error}");
}
#[test]
pub(crate) fn a_newer_minor_is_refused_before_anything_else_is_parsed() {
    let base = archive_bytes(&snapshot());
    let broken = tamper(&base, DOCUMENT_ENTRY, b"not json at all");
    let archive = patch_manifest(&broken, |manifest| {
        manifest["format"]["minor"] = Value::from(cad_domain::ymodel::FORMAT_MINOR + 1);
    });
    let error = read_archive(&archive).expect_err("refused");
    assert_eq!(error.marker, markers::UNSUPPORTED_MINOR, "{error}");

    // At the ceiling the archive is still opened.
    let same_minor = tamper(&base, DOCUMENT_ENTRY, b"not json at all");
    let error = read_archive(&same_minor).expect_err("refused");
    assert_eq!(error.marker, markers::INVALID_DOCUMENT, "{error}");
}
#[test]
pub(crate) fn a_tampered_entry_is_an_invalid_document() {
    let base = archive_bytes(&snapshot());

    // Same length, different content: only the hash can catch this.
    let (entries, manifest) = explode(&base);
    let layers = entries
        .iter()
        .find(|(name, _)| name == table_entry(TableKind::Layers))
        .expect("layers");
    let mut bytes = layers.1.clone();
    let last = bytes.len() - 1;
    bytes[last] ^= 0x20;
    assert_eq!(bytes.len(), layers.1.len());
    let tampered_entries: Vec<(String, Vec<u8>)> = entries
        .into_iter()
        .map(|(name, body)| {
            if name == table_entry(TableKind::Layers) {
                (name, bytes.clone())
            } else {
                (name, body)
            }
        })
        .collect();
    let flipped = assemble(&tampered_entries, &manifest);
    let error = read_archive(&flipped).expect_err("hash mismatch");
    assert_eq!(error.marker, markers::INVALID_DOCUMENT, "{error}");

    // Truncation is caught by the length check (a prefix would still decompress).
    let truncated = tamper(&base, table_entry(TableKind::Layers), b"[]");
    let error = read_archive(&truncated).expect_err("length mismatch");
    assert_eq!(error.marker, markers::INVALID_DOCUMENT, "{error}");

    // A missing entry is refused, not skipped.
    let missing = tamper(&base, table_entry(TableKind::Layers), b"");
    let error = read_archive(&missing).expect_err("missing entry");
    assert_eq!(error.marker, markers::INVALID_DOCUMENT, "{error}");
}
#[test]
pub(crate) fn the_manifest_never_lists_itself() {
    let bytes = archive_bytes(&snapshot());
    let (entries, manifest) = explode(&bytes);
    let paths: Vec<&str> = manifest["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .map(|record| record["path"].as_str().expect("path"))
        .collect();
    assert!(!paths.contains(&MANIFEST_ENTRY), "{paths:?}");
    // Manifest last, so a streaming writer never has to seek back to it.
    let mut archive = ZipArchive::new(Cursor::new(bytes.clone())).expect("zip");
    let names: Vec<String> = (0..archive.len())
        .map(|index| {
            let file = archive.by_index(index).expect("entry");
            file.name().expect("name").to_string()
        })
        .collect();
    assert_eq!(names.last().map(String::as_str), Some(MANIFEST_ENTRY));
    assert_eq!(names.len(), entries.len() + 1);

    // A forged manifest that lists itself is refused on read.
    let forged = patch_manifest(&bytes, |manifest| {
        let record = manifest["entries"]
            .as_array()
            .expect("entries")
            .first()
            .expect("one entry")
            .clone();
        let mut record = record;
        record["path"] = Value::String(MANIFEST_ENTRY.to_string());
        manifest["entries"]
            .as_array_mut()
            .expect("entries")
            .push(record);
    });
    let error = read_archive(&forged).expect_err("self-listing");
    assert_eq!(error.marker, markers::INVALID_DOCUMENT, "{error}");
}
