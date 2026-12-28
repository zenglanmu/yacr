#![allow(unused_imports, unused_macros)]
use super::*;

/// The largest logical or stored entry this build will decode: 1 GiB.
///
/// The archive is untrusted input, so a manifest-declared length is refused before
/// a buffer of that size is allocated. A modelled entry larger than this is not a
/// document this build can represent; the limit is well above any real shard (the
/// web budget is 256 MB for the whole archive, ADR-0037 D16).
pub(crate) const MAX_ENTRY_BYTES: u64 = 1 << 30;
/// The element shards plus the raw-model → paths map they imply.
pub(crate) type ShardEntries = (Vec<ShardSnapshot>, BTreeMap<i64, Vec<String>>);
/// The three resource views one decode fills, kept together so they cannot drift.
pub(crate) type ResourceEntries = (
    BTreeMap<(BundledKind, String), Arc<[u8]>>,
    BTreeMap<(BundledKind, String), String>,
    BTreeMap<(BundledKind, String), Option<String>>,
);
/// One successfully parsed archive.
pub(crate) struct Parsed {
    pub loaded: LoadedDocument,
    /// `manifest.saved_at`, kept so a load → save cycle does not rewrite it.
    pub saved_at: Option<String>,
}
/// The parse failures the format does not attribute to one entry.
pub(crate) const ARCHIVE: &str = "archive";
pub(crate) use max_entry_bytes_gate::{gate, open, parse};
pub(crate) use max_entry_bytes_table::TABLE_ENTRIES;

/// Every entry name, refused if the archive repeats one.
pub(crate) fn entry_names(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
) -> Result<Vec<String>, StoreError> {
    let mut names = Vec::with_capacity(archive.len());
    let mut seen = BTreeSet::new();
    for name in archive.file_names() {
        let name = name
            .map_err(|error| malformed(ARCHIVE, error))?
            .into_owned();
        if !seen.insert(name.clone()) {
            return Err(malformed(
                ARCHIVE,
                format!("{name:?} appears more than once in the archive"),
            ));
        }
        names.push(name);
    }
    Ok(names)
}
/// Every listed entry exists and matches what the manifest records about its
/// stored and logical bytes.
pub(crate) fn check_listed_entries(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    manifest: &Manifest,
) -> Result<(), StoreError> {
    for record in &manifest.entries {
        // The declared lengths are the allocation bounds a decode would use, so
        // they are capped before anything is read.
        if record.len > MAX_ENTRY_BYTES || record.len_c > MAX_ENTRY_BYTES {
            return Err(malformed(
                &record.path,
                format!(
                    "manifest.json declares {} logical / {} stored bytes, over the \
                     {MAX_ENTRY_BYTES}-byte entry limit",
                    record.len, record.len_c
                ),
            ));
        }
        let file = archive
            .by_name(&record.path)
            .map_err(|error| malformed(&record.path, error))?;
        if file.crc32() != record.crc {
            return Err(malformed(
                &record.path,
                "the archive's zip CRC does not match manifest.json",
            ));
        }
        if file.compressed_size() != record.len_c {
            return Err(malformed(
                &record.path,
                format!(
                    "the archive stores {} bytes, manifest.json records {}",
                    file.compressed_size(),
                    record.len_c
                ),
            ));
        }
        match record.codec {
            // A modelled payload is Stored, so the zip entry's bytes are exactly
            // the payload `sha256_c`/`len_c` describe and `len_c == size`.
            Codec::Zstd | Codec::Raw => {
                if file.compression() != CompressionMethod::Stored {
                    return Err(malformed(
                        &record.path,
                        format!(
                            "a {} entry must be zip Stored, the archive has {:?}",
                            record.codec.as_str(),
                            file.compression()
                        ),
                    ));
                }
                if file.size() != record.len_c {
                    return Err(malformed(
                        &record.path,
                        format!(
                            "the stored entry is {} bytes, manifest.json records {}",
                            file.size(),
                            record.len_c
                        ),
                    ));
                }
            }
            // A foreign entry may be deflated by another writer and is never
            // decoded here, but its logical length is still a recorded claim.
            Codec::Opaque => {
                if file.size() != record.len {
                    return Err(malformed(
                        &record.path,
                        format!(
                            "the archive holds {} logical bytes, manifest.json records {}",
                            file.size(),
                            record.len
                        ),
                    ));
                }
            }
        }
    }
    Ok(())
}
/// Entries this build must carry over untouched, sorted.
pub(crate) fn foreign_entries(names: &[String], manifest: &Manifest) -> Vec<String> {
    let mut foreign = BTreeSet::new();
    for name in names {
        if name == MANIFEST_ENTRY {
            continue;
        }
        match manifest.entry(name) {
            Some(record) if !record.foreign => {}
            _ => {
                foreign.insert(name.clone());
            }
        }
    }
    foreign.into_iter().collect()
}
pub(crate) fn parse_header(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    manifest: &Manifest,
) -> Result<DocumentHeader, StoreError> {
    let record = required_entry(manifest, DOCUMENT_ENTRY)?;
    let value = read_json(archive, record)?;
    DocumentHeader::from_json_value(&value).map_err(|error| malformed(DOCUMENT_ENTRY, error))
}
/// `schema/classes.json` must be present and structurally a class registry.
///
/// It is not compared field by field with this build's registry on purpose: the
/// version gate already guarantees the same `minor`, and a byte-for-byte
/// comparison would reject a re-serialization that is semantically identical. The
/// shape check catches the failures that matter — a truncated registry, or one
/// whose classes have no `type_key` — so a caller can trust the entry to describe
/// the payloads it reads.
pub(crate) fn parse_classes(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    manifest: &Manifest,
) -> Result<(), StoreError> {
    let record = required_entry(manifest, CLASSES_ENTRY)?;
    let value = read_json(archive, record)?;
    let mut reader = Reader::new(&value, CLASSES_ENTRY)?;
    let classes = reader.array("classes")?;
    reader.finish()?;
    if classes.is_empty() {
        return Err(malformed(CLASSES_ENTRY, "the class registry is empty"));
    }
    for class in &classes {
        let mut class_reader = Reader::new(class, CLASSES_ENTRY)?;
        let _ = class_reader.object("id")?;
        let type_key = class_reader.string("type_key")?;
        if type_key.is_empty() {
            return Err(malformed(CLASSES_ENTRY, "a class has an empty type_key"));
        }
        let fields = class_reader.array("fields")?;
        class_reader.finish()?;
        for field in &fields {
            let mut field_reader = Reader::new(field, CLASSES_ENTRY)?;
            let _ = field_reader.string("name")?;
            let _ = field_reader.string("kind")?;
            field_reader.finish()?;
        }
    }
    Ok(())
}
pub(crate) fn parse_models(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    manifest: &Manifest,
) -> Result<Vec<ModelRecord>, StoreError> {
    let record = required_entry(manifest, MODELS_ENTRY)?;
    let value = read_json(archive, record)?;
    let models = models_from_value(&value)?;
    let mut seen = BTreeSet::new();
    for model in &models {
        if !seen.insert(model.key.persistent().raw()) {
            return Err(malformed(
                MODELS_ENTRY,
                format!("model {} is listed twice", model.key.persistent().raw()),
            ));
        }
    }
    Ok(models)
}
pub(crate) fn parse_tables(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    manifest: &Manifest,
) -> Result<TableSnapshot, StoreError> {
    let mut tables = TableSnapshot::default();
    for record in listed_live(manifest) {
        let Some(kind) = table_kind_for_entry(&record.path) else {
            continue;
        };
        let value = read_json(archive, record)?;
        let Value::Array(rows) = value else {
            return Err(malformed(
                &record.path,
                "a table entry must be a JSON array",
            ));
        };
        tables.set(kind, rows);
    }
    Ok(tables)
}
