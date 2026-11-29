#![allow(unused_imports, unused_macros)]
use super::*;

#[allow(clippy::too_many_arguments)]
pub(crate) fn write_entries(
    sink: &mut dyn ByteSink,
    metrics: &RefCell<WriteMetrics>,
    max_bytes: Option<u64>,
    planned: &[Planned<'_>],
    copy_records: &BTreeMap<String, EntryRecord>,
    previous_bytes: Option<&[u8]>,
    snapshot: &DocumentSnapshot,
    open_revision: Option<u64>,
    document_uuid: Option<&str>,
    saved_at: Option<&str>,
    shard_map: ShardMap,
) -> Result<(u64, usize, usize), StoreError> {
    let writer = SinkWriter {
        sink,
        metrics,
        budget: max_bytes,
        poisoned: false,
    };
    let mut zip = ZipWriter::new_stream(writer);
    // One compression context for the whole save: the match-finder tables are
    // built once, and every frame is still independent (each pledges its own
    // content size and is verified on its own).
    let mut encoder = FrameEncoder::new();

    let mut records: Vec<EntryRecord> = Vec::with_capacity(planned.len() + 1);
    let mut entries_written = 0usize;
    let mut entries_copied = 0usize;
    let mut previous_archive: Option<ZipArchive<Cursor<&[u8]>>> = None;

    for entry in planned {
        match &entry.body {
            // Binary payloads are measured and streamed, never buffered
            // (ADR-0040 D15). A resource key is asserted against the measured
            // digest before the entry is started, so a wrong key cannot leave a
            // partial entry behind.
            Some(Body::Binary(bytes)) => {
                let record = write_binary(&mut zip, metrics, &entry.path, bytes, None)?;
                records.push(record);
                entries_written += 1;
            }
            Some(Body::Resource { kind, key, bytes }) => {
                let record =
                    write_binary(&mut zip, metrics, &entry.path, bytes, Some((*kind, key)))?;
                records.push(record);
                entries_written += 1;
            }
            Some(body) => {
                // The JSON is already a buffer (`Body::encode`), so the frame is
                // compressed from memory and can pledge its exact logical size.
                let json = body.encode()?;
                let frame = encoder.frame(&json)?;
                let record = EntryRecord {
                    path: entry.path.clone(),
                    codec: Codec::Zstd,
                    sha256: sha256_hex(&json),
                    sha256_c: Some(sha256_hex(&frame)),
                    len: json.len() as u64,
                    len_c: frame.len() as u64,
                    // The CRC is of the STORED payload, matching what the zip
                    // central directory records for this entry.
                    crc: crc32(&frame),
                    foreign: false,
                };
                // Drop the uncompressed JSON before the frame reaches the sink:
                // the peak is one entry's `json + frame`, not the whole archive's.
                drop(json);
                start_entry(&mut zip, metrics, &entry.path)?;
                // Chunked so `SinkWriter`'s per-chunk budget check still aborts
                // mid-entry instead of after the whole frame is handed over.
                for chunk in frame.chunks(resources::BINARY_CHUNK) {
                    zip.write_all(chunk)
                        .map_err(|error| io_error(metrics, error, &entry.path))?;
                }
                records.push(record);
                entries_written += 1;
            }
            None => {
                let record = copy_records.get(&entry.path).ok_or_else(|| {
                    malformed(
                        "copied entry",
                        format!(
                            "{:?} was planned as a copied entry without a record",
                            entry.path
                        ),
                    )
                })?;
                let bytes = previous_bytes.ok_or_else(|| {
                    previous::unreadable(format!("{:?} needs a previous archive", entry.path))
                })?;
                if previous_archive.is_none() {
                    previous_archive = Some(previous::open(bytes)?);
                }
                let archive = previous_archive.as_mut().expect("opened just above");
                let file = archive
                    .by_name(&entry.path)
                    .map_err(|error| zip_error(metrics, error, &entry.path))?;
                zip.raw_copy_file(file)
                    .map_err(|error| zip_error(metrics, error, &entry.path))?;
                records.push(record.clone());
                entries_copied += 1;
            }
        }
    }

    let manifest = Manifest {
        format: cad_db::FormatVersion {
            read: cad_domain::ymodel::FORMAT_READ,
            write: cad_domain::ymodel::FORMAT_WRITE,
            minor: crate::minor::document_minor(snapshot),
        },
        generator: crate::GENERATOR.to_string(),
        document_uuid: document_uuid
            .map(str::to_string)
            .unwrap_or_else(|| derive_document_uuid(&snapshot.header)),
        open_revision: open_revision.unwrap_or(NO_IMPORT_BASELINE),
        saved_revision: snapshot.revision.0,
        saved_at: saved_at.map(str::to_string),
        shard_map,
        entries: records,
    };
    let bytes = serde_json::to_vec(&manifest.to_json_value()).map_err(encode_error)?;
    start_entry(&mut zip, metrics, MANIFEST_ENTRY)?;
    zip.write_all(&bytes)
        .map_err(|error| io_error(metrics, error, MANIFEST_ENTRY))?;
    zip.finish()
        .map_err(|error| zip_error(metrics, error, "archive"))?;

    let written = metrics.borrow().written;
    Ok((written, entries_written, entries_copied))
}
/// Stream one opaque entry straight into the zip, measuring it on the way.
///
/// No buffer is built: a 64 MiB resource is hashed, CRC'd and written in the
/// chunk sequence it already lives in (ADR-0040 D15). `expected_key` is the
/// resource key the entry must name; it is checked **before** the entry is
/// started so a mismatched key cannot leave a partial entry in the archive.
pub(crate) fn write_binary(
    zip: &mut ZipSink<'_>,
    metrics: &RefCell<WriteMetrics>,
    path: &str,
    bytes: &[u8],
    expected_key: Option<(BundledKind, &str)>,
) -> Result<EntryRecord, StoreError> {
    let (sha256, len, crc) = resources::measure(bytes);
    if let Some((kind, key)) = expected_key {
        check_write_key_matches_digest(kind, key, &sha256, path)?;
    }
    start_entry(zip, metrics, path)?;
    for chunk in bytes.chunks(resources::BINARY_CHUNK) {
        zip.write_all(chunk)
            .map_err(|error| io_error(metrics, error, path))?;
    }
    Ok(EntryRecord {
        path: path.to_string(),
        codec: Codec::Raw,
        // The stored payload is the logical payload, so both digests are the
        // same value and both lengths are the same number.
        sha256_c: Some(sha256.clone()),
        sha256,
        len,
        len_c: len,
        crc,
        foreign: false,
    })
}
/// The options every entry is written with.
///
/// `Stored`, never deflated: the payload of a JSON entry is already a zstd frame
/// (the format's own codec, see [`crate::codec`]) and a binary payload is already
/// compressed. Deflating either again would spend CPU to produce a different
/// compressed byte string for the same logical bytes — and `Stored` is what makes
/// the manifest's `len_c`/`sha256_c` describe exactly the bytes the zip holds.
/// The timestamp is fixed so two saves stay byte-deterministic.
pub(crate) fn entry_options() -> SimpleFileOptions {
    SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .last_modified_time(DateTime::default())
}
pub(crate) fn start_entry(
    zip: &mut ZipSink<'_>,
    metrics: &RefCell<WriteMetrics>,
    path: &str,
) -> Result<(), StoreError> {
    zip.start_file(path, entry_options())
        .map_err(|error| zip_error(metrics, error, path))
}
/// A UUID-shaped, deterministic document identifier derived from the header's
/// identity (ADR-0037 D5: one identity per document, stable across saves).
///
/// The version nibble is `8` (RFC 4122 "custom"), not `4`: this is not a random
/// UUID and must not pretend to be one. Save-As mints a new identity anyway, and
/// a carrier can pin the value with
/// [`crate::ZipDocumentStore::with_document_uuid`].
pub(crate) fn derive_document_uuid(header: &DocumentHeader) -> String {
    let mut hasher = Sha256Sum::new();
    hasher.update(b"yacr.ymodel.document_uuid.v1\0");
    match &header.identity {
        DocumentIdentity::Temporary(serial) => {
            hasher.update(b"temporary:");
            hasher.update(serial.to_string().as_bytes());
        }
        DocumentIdentity::Sha256(hash) => {
            hasher.update(b"sha256:");
            hasher.update(hex_lower(hash).as_bytes());
        }
    }
    let hex = hasher.hex();
    format!(
        "{}-{}-8{}-a{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[13..16],
        &hex[17..20],
        &hex[20..32]
    )
}
