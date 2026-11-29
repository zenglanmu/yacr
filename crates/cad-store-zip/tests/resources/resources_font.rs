#![allow(unused_imports, unused_macros)]
use super::*;

/// A `.shx` font payload: small, opaque, not JSON.
pub(crate) const FONT: &[u8] = b"\x01\x00shx font bytes\xff";

// ---------------------------------------------------------------- fixtures ---
/// The content-addressed key of `bytes`: `<sha256 prefix as 32 hex>.<ext>`.
pub(crate) fn key_for(bytes: &[u8], ext: &str) -> String {
    format!("{}.{ext}", &sha256_hex(bytes)[..32])
}
pub(crate) fn header(embed_resources: bool) -> DocumentHeader {
    DocumentHeader {
        database: DatabaseId(11),
        units: UnitContext::drawing_units(),
        identity: DocumentIdentity::Temporary(2),
        resource_keys: Vec::new(),
        embed_resources,
        application_domain: None,
        variables: serde_json::json!({}),
        next: IdCounters::default(),
    }
}
/// A document with no elements and no resources.
pub(crate) fn snapshot() -> DocumentSnapshot {
    DocumentSnapshot {
        header: header(false),
        revision: Revision(3),
        models: Vec::new(),
        shards: Vec::new(),
        tables: Default::default(),
        textures: Default::default(),
        resources: Default::default(),
        resource_names: Default::default(),
        resource_sources: Default::default(),
    }
}
/// Append the `tables/resources.json` row for one resource.
pub(crate) fn add_row(
    snapshot: &mut DocumentSnapshot,
    kind: BundledKind,
    key: &str,
    name: &str,
    source: Option<&str>,
) {
    let mut row = serde_json::Map::new();
    row.insert("key".to_string(), Value::from(key));
    row.insert("kind".to_string(), Value::from(kind.as_str()));
    row.insert("name".to_string(), Value::from(name));
    row.insert(
        "source".to_string(),
        source.map(Value::from).unwrap_or(Value::Null),
    );
    snapshot
        .tables
        .rows
        .entry(TableKind::Resources)
        .or_default()
        .push(Value::Object(row));
}
/// Add one resource to `snapshot` (bytes, name, source **and** the table row) and
/// return its key.
///
/// `resource_sources` only gains an entry when a path was recorded: `cad-db`'s
/// builder removes the key for "no path", and one spelling for that state is what
/// keeps a load → snapshot a fixed point.
pub(crate) fn add_resource(
    snapshot: &mut DocumentSnapshot,
    kind: BundledKind,
    name: &str,
    ext: &str,
    bytes: &[u8],
    source: Option<&str>,
) -> String {
    let key = key_for(bytes, ext);
    let id = (kind, key.clone());
    snapshot.resources.insert(id.clone(), Arc::from(bytes));
    snapshot.resource_names.insert(id.clone(), name.to_string());
    if let Some(source) = source {
        snapshot
            .resource_sources
            .insert(id, Some(source.to_string()));
    }
    add_row(snapshot, kind, &key, name, source);
    key
}
pub(crate) fn write_snapshot(
    store: &mut ZipDocumentStore,
    snapshot: &DocumentSnapshot,
) -> (Vec<u8>, SaveReport) {
    let mut sink = MemorySink::new();
    let report = store
        .write(snapshot, &ChangeScope::default(), &mut sink)
        .expect("write");
    let bytes = sink.committed_bytes().expect("committed").to_vec();
    (bytes, report)
}
pub(crate) fn read_archive(bytes: &[u8]) -> Result<cad_db::LoadedDocument, StoreError> {
    let mut source = MemorySource::new(bytes.to_vec());
    ZipDocumentStore::new().read(&mut source)
}

// --------------------------------------------------------- archive helpers ---
pub(crate) fn manifest_entry<'a>(manifest: &'a Value, path: &str) -> &'a Value {
    manifest["entries"]
        .as_array()
        .expect("entries array")
        .iter()
        .find(|entry| entry["path"] == path)
        .unwrap_or_else(|| panic!("manifest has no entry {path:?}"))
}
/// Remove one entry's manifest record, leaving the blob: the shape an archive
/// written by another tool has (an entry nobody describes).
pub(crate) fn unlist(base: &[u8], path: &str) -> Vec<u8> {
    let (entries, mut manifest) = explode(base);
    manifest["entries"]
        .as_array_mut()
        .expect("entries")
        .retain(|record| record["path"].as_str() != Some(path));
    assemble(&entries, &manifest)
}
/// Replace one entry's bytes and keep it unlisted.
pub(crate) fn replace_unlisted(base: &[u8], path: &str, body: &[u8]) -> Vec<u8> {
    let (mut entries, mut manifest) = explode(base);
    manifest["entries"]
        .as_array_mut()
        .expect("entries")
        .retain(|record| record["path"].as_str() != Some(path));
    for (name, old) in entries.iter_mut() {
        if name == path {
            *old = body.to_vec();
        }
    }
    assemble(&entries, &manifest)
}
/// Move one entry **and** its manifest record to a new path, leaving the body and
/// the hashes untouched: the shape of a writer that computed the wrong key.
pub(crate) fn rename_entry(base: &[u8], from: &str, to: &str) -> Vec<u8> {
    let (mut entries, mut manifest) = explode(base);
    for (name, _) in entries.iter_mut() {
        if name == from {
            *name = to.to_string();
        }
    }
    for record in manifest["entries"].as_array_mut().expect("entries") {
        if record["path"].as_str() == Some(from) {
            record["path"] = Value::from(to);
        }
    }
    assemble(&entries, &manifest)
}
/// Add a **listed, modelled** entry this build may not accept, with a correct
/// record so the version gate (not a hash check) is what refuses the archive.
pub(crate) fn with_listed_entry(base: &[u8], path: &str, body: &[u8]) -> Vec<u8> {
    let (mut entries, mut manifest) = explode(base);
    entries.push((path.to_string(), body.to_vec()));
    // A `raw` record is a complete `Stored` v2 entry; it still names a path this
    // build does not model, so the read gate refuses it as a newer writer's data.
    manifest["entries"]
        .as_array_mut()
        .expect("entries")
        .push(v2_record(path, "raw", body, Some(body)));
    assemble(&entries, &manifest)
}

// ------------------------------------------------------------- round trip ---
#[test]
pub(crate) fn three_resources_round_trip_with_their_names_sources_and_table_body() {
    let jpeg: Vec<u8> = {
        let mut bytes = vec![0xff, 0xd8, 0xff, 0xe0];
        bytes.extend((0..48).map(|index| (index * 5) as u8));
        bytes
    };
    let dxf = b"0\nSECTION\n2\nENTITIES\n0\nENDSEC\n0\nEOF\n".to_vec();

    let mut snapshot = snapshot();
    let font = add_resource(
        &mut snapshot,
        BundledKind::Font,
        "arial.shx",
        "shx",
        FONT,
        Some("C:/proj/fonts/arial.shx"),
    );
    let xref = add_resource(
        &mut snapshot,
        BundledKind::Xref,
        "STRUCT",
        "dxf",
        &dxf,
        None,
    );
    let image = add_resource(
        &mut snapshot,
        BundledKind::Image,
        "logo.jpg",
        "jpg",
        &jpeg,
        Some("C:/proj/images/logo.jpg"),
    );

    let (bytes, report) = write_snapshot(&mut ZipDocumentStore::new(), &snapshot);
    assert!(report.entries_written >= 6, "{report:?}");

    // Each payload is one `raw` entry at its content-addressed path; `explode`
    // returns it verbatim (a raw payload is its own logical form).
    let (entries, manifest) = explode(&bytes);
    for (kind, key, payload) in [
        (BundledKind::Font, &font, FONT),
        (BundledKind::Xref, &xref, &dxf[..]),
        (BundledKind::Image, &image, &jpeg[..]),
    ] {
        let path = format!("resources/{kind}/{key}");
        let body = entries
            .iter()
            .find(|(name, _)| name == &path)
            .unwrap_or_else(|| panic!("no {path:?} entry"))
            .1
            .clone();
        assert_eq!(body, payload, "{path} bytes are written verbatim");
        let record = manifest_entry(&manifest, &path);
        assert_eq!(record["codec"], Value::String("raw".to_string()));
        assert_eq!(record["foreign"], Value::Bool(false));
        assert_eq!(record["sha256"], Value::String(sha256_hex(payload)));
        assert_eq!(
            record["sha256_c"], record["sha256"],
            "a raw entry stores its logical bytes, so both digests agree"
        );
        assert_eq!(record["len"], Value::from(payload.len() as u64));
        assert_eq!(record["len_c"], record["len"]);
        assert_eq!(record["crc"], Value::from(u64::from(crc32(payload))));
    }

    // The table body is the row array the snapshot held, byte for byte.
    let table_body = entries
        .iter()
        .find(|(name, _)| name == "tables/resources.json")
        .expect("the mapping table is written")
        .1
        .clone();
    let decoded: Value = serde_json::from_slice(&table_body).expect("array");
    assert_eq!(
        decoded,
        Value::Array(
            snapshot
                .tables
                .get(TableKind::Resources)
                .expect("rows")
                .to_vec()
        ),
        "tables/resources.json must stay a plain array of the same rows"
    );

    // Read back: payloads, names, sources and the table are identical.
    let loaded = read_archive(&bytes).expect("read");
    assert!(loaded.snapshot.bytes_equal(&snapshot), "payloads survive");
    assert_eq!(loaded.snapshot, snapshot, "the snapshot is a fixed point");
    assert_eq!(
        &loaded.snapshot.resources[&(BundledKind::Font, font.clone())][..],
        FONT
    );
    assert_eq!(
        &loaded.snapshot.resources[&(BundledKind::Xref, xref.clone())][..],
        &dxf[..]
    );
    assert_eq!(
        loaded.snapshot.resource_names[&(BundledKind::Font, font)],
        "arial.shx"
    );
    assert_eq!(
        loaded.snapshot.resource_sources[&(BundledKind::Image, image)],
        Some("C:/proj/images/logo.jpg".to_string())
    );
    // A sourceless row decodes to *no* entry, not to an entry holding `None`.
    assert!(!loaded
        .snapshot
        .resource_sources
        .contains_key(&(BundledKind::Xref, xref)));
    assert_eq!(
        loaded.snapshot.tables.get(TableKind::Resources),
        snapshot.tables.get(TableKind::Resources)
    );
}

// ------------------------------------------------------------------ minor ---
#[test]
pub(crate) fn the_minor_is_per_document_so_a_plain_document_stays_minor_four() {
    let plain = snapshot();
    let (bytes, _) = write_snapshot(&mut ZipDocumentStore::new(), &plain);
    assert_eq!(
        explode(&bytes).1["format"]["minor"],
        Value::from(4),
        "no resources and no flag: an older build must still open it"
    );

    let mut packed = snapshot();
    add_resource(
        &mut packed,
        BundledKind::Font,
        "arial.ttf",
        "ttf",
        FONT,
        None,
    );
    let (bytes, _) = write_snapshot(&mut ZipDocumentStore::new(), &packed);
    assert_eq!(
        explode(&bytes).1["format"]["minor"],
        Value::from(5),
        "a resource payload needs the resource level"
    );

    // The flag alone is enough: it is written into document.json, which a
    // minor-4 reader would refuse as an unknown field.
    let mut flagged = snapshot();
    flagged.header.embed_resources = true;
    let (bytes, _) = write_snapshot(&mut ZipDocumentStore::new(), &flagged);
    assert_eq!(explode(&bytes).1["format"]["minor"], Value::from(5));

    // So is the mapping table on its own, even empty: a pre-0040 reader would
    // refuse the `tables/resources.json` path it does not model.
    let mut mapped = snapshot();
    mapped.tables.set(TableKind::Resources, Vec::new());
    let (bytes, _) = write_snapshot(&mut ZipDocumentStore::new(), &mapped);
    assert_eq!(explode(&bytes).1["format"]["minor"], Value::from(5));
    assert!(explode(&bytes)
        .0
        .iter()
        .any(|(name, _)| name == "tables/resources.json"));
}

// --------------------------------------------------------------- raw copy ---
#[test]
pub(crate) fn an_unchanged_resource_is_raw_copied_and_the_archive_stays_stable() {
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

    let (first, first_report) = write_snapshot(&mut ZipDocumentStore::new(), &snapshot);
    assert_eq!(first_report.entries_copied, 0, "no previous archive");

    let mut store = ZipDocumentStore::new().with_previous(Some(first.clone()));
    let (second, report) = write_snapshot(&mut store, &snapshot);
    assert_eq!(
        report.entries_copied, 1,
        "only the resource is copyable: {report:?}"
    );
    assert_eq!(
        report.entries_written,
        first_report.entries_written - 1,
        "the copied resource must not be re-encoded"
    );

    // The copy carries the source record's measurements over unchanged.
    let before = explode(&first).1;
    let after = explode(&second).1;
    let (old, new) = (
        manifest_entry(&before, &path),
        manifest_entry(&after, &path),
    );
    for field in ["sha256", "sha256_c", "len", "len_c", "crc"] {
        assert_eq!(old[field], new[field], "{field} must survive the copy");
    }
    let body = explode(&second)
        .0
        .into_iter()
        .find(|(name, _)| name == &path)
        .expect("the resource entry is still there")
        .1;
    assert_eq!(body, FONT, "the copied bytes are identical");

    // A third save from the second archive is byte-identical.
    let mut store = ZipDocumentStore::new().with_previous(Some(second.clone()));
    let (third, _) = write_snapshot(&mut store, &snapshot);
    assert_eq!(third, second, "the archive is a fixed point");
}

// ------------------------------------------------------------- refusals ----
