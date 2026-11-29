#![allow(unused_imports, unused_macros)]
use super::*;

/// The `open_revision` written when the store was never told the import baseline.
///
/// `u64::MAX` never equals a real revision, so the L0 passthrough predicate
/// (`revision == manifest.open_revision`, ADR-0037 D2) stays false. That is the
/// safe direction: the alternative — defaulting to the snapshot's own revision —
/// would make an edited document claim to still be its source file.
pub(crate) const NO_IMPORT_BASELINE: u64 = u64::MAX;
/// Raw model id (decimal) → the shard entries of that model, sorted.
pub(crate) type ShardMap = BTreeMap<String, Vec<String>>;
/// What one archive entry is encoded from.
pub(crate) enum Body<'a> {
    Header(&'a DocumentHeader),
    Classes,
    Models(&'a [ModelRecord]),
    Table(&'a [Value]),
    Shard(&'a ShardSnapshot),
    /// A document texture's raw bytes (ADR-0038 D4).
    ///
    /// Written verbatim: PNG/JPEG are already compressed, so a second deflate pass
    /// only costs CPU and blocks, and the format's `len`/`sha256` describe exactly
    /// the image the importer registered. Streamed, never buffered, and never
    /// raw-copied (ADR-0040 D14).
    Binary(&'a [u8]),
    /// A bundled external resource's raw bytes (`resources/<kind>/<key>`,
    /// ADR-0040 D1).
    ///
    /// The key travels with the bytes because the write path asserts that the key
    /// names this payload (`sha256(bytes)[..32]`). Streamed like a texture, but
    /// eligible for the raw copy when the previous archive holds it unchanged.
    Resource {
        kind: BundledKind,
        key: &'a str,
        bytes: &'a [u8],
    },
}
impl Body<'_> {
    /// The entry's uncompressed JSON bytes.
    ///
    /// Binary bodies are *streamed* by the writer (ADR-0040 D15), so they have no
    /// buffer to return; reaching here with one is an internal invariant failure,
    /// not a document error.
    pub(crate) fn encode(&self) -> Result<Vec<u8>, StoreError> {
        // `serde_json::to_vec` per arm rather than a generic helper: the crate has
        // no direct `serde` dependency (the workspace's `serde_json` is enough),
        // so a `T: Serialize` bound cannot be written without adding one.
        match self {
            Body::Header(header) => {
                serde_json::to_vec(&header.to_json_value()).map_err(encode_error)
            }
            Body::Classes => serde_json::to_vec(&classes_value()).map_err(encode_error),
            Body::Models(models) => serde_json::to_vec(&models_value(models)).map_err(encode_error),
            Body::Table(rows) => serde_json::to_vec(rows).map_err(encode_error),
            Body::Shard(shard) => {
                // Sorted by id: the format contract for
                // `elements/<model>-<shard>.json`, independent of the order the
                // database collected the rows in.
                let mut rows: Vec<&cad_db::ElementSnapshot> = shard.elements.iter().collect();
                rows.sort_by_key(|element| element.id.0);
                let payloads: Vec<&Value> = rows.iter().map(|element| &element.payload).collect();
                serde_json::to_vec(&payloads).map_err(encode_error)
            }
            Body::Binary(_) | Body::Resource { .. } => Err(malformed(
                "entry",
                "a binary entry is streamed to the zip, not buffered",
            )),
        }
    }
}
pub(crate) fn encode_error(error: serde_json::Error) -> StoreError {
    malformed("entry", error)
}
/// Where a planned entry's bytes come from when the previous archive holds them.
///
/// A `Shard` is copyable only when the commit left it untouched (`dirty`); a
/// `Resource` is content-addressed, so "the key did not change" already means "the
/// bytes did not change" and no dirty scope is needed (ADR-0040 D7/D8).
pub(crate) enum CopySource {
    Shard(ModelKey, Shard),
    Resource(BundledKind, String),
}
/// One entry the save will write: re-encoded, or copied from the previous
/// archive.
pub(crate) struct Planned<'a> {
    pub(crate) path: String,
    pub(crate) body: Option<Body<'a>>,
    /// The previous-archive entry a raw copy may take from, when one is eligible.
    ///
    /// `None` means "always re-encoded". A texture is deliberately `None`: its
    /// bytes are already in memory and ADR-0040 D14 keeps `textures/<key>` out of
    /// the raw copy.
    pub(crate) copy: Option<CopySource>,
}
pub(crate) type ZipSink<'a> = ZipWriter<zip::write::StreamWriter<SinkWriter<'a>>>;
/// Encode `snapshot` and hand the bytes to `sink`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn encode(
    max_bytes: Option<u64>,
    previous_bytes: Option<&[u8]>,
    dirty: &ChangeScope,
    open_revision: Option<u64>,
    document_uuid: Option<&str>,
    saved_at: Option<&str>,
    snapshot: &DocumentSnapshot,
    sink: &mut dyn ByteSink,
) -> Result<SaveReport, StoreError> {
    let (mut planned, shard_map) = plan_entries(snapshot)?;

    let previous = match previous_bytes {
        Some(bytes) => Some(PreviousArchive::scan(bytes)?),
        None => None,
    };

    // One map for every raw copy, whether it is a shard this commit did not touch
    // or a foreign entry. A copied entry's `body` is `None`; the record is what the
    // next manifest lists.
    let mut copy_records = BTreeMap::new();

    // Shards the commit did not touch, and resources the previous archive already
    // holds, keep their compressed bytes. The source manifest must describe the
    // entry as modelled (`!foreign`); otherwise it is re-encoded rather than
    // trusted.
    if let Some(previous) = previous.as_ref() {
        for entry in &mut planned {
            let Some(source) = entry.copy.as_ref() else {
                continue;
            };
            match source {
                CopySource::Shard(model, shard) => {
                    if !copyable_shard(previous, dirty, &entry.path, *model, *shard) {
                        continue;
                    }
                }
                // D8: a resource is copyable exactly when the previous manifest
                // recorded this path as a modelled entry. The planned path, the
                // copy source and the body must all name the same `(kind, key)`;
                // a planner that split them would copy a blob under a name that
                // does not describe it.
                CopySource::Resource(kind, key) => {
                    let same_resource = previous.record(&entry.path).is_some()
                        && matches!(
                            &entry.body,
                            Some(Body::Resource { kind: body_kind, key: body_key, .. })
                                if body_kind == kind && *body_key == key.as_str()
                        );
                    if !same_resource {
                        continue;
                    }
                }
            }
            let source = previous
                .record(&entry.path)
                .expect("a copyable entry has a source record");
            // Inherited verbatim: the source record already describes the very
            // bytes `raw_copy_file` carries over (including a true `sha256_c` for
            // a stored payload this build wrote). Re-deriving it would either
            // recompute the same values or — for a field the source measured
            // differently — make the copy unverifiable.
            copy_records.insert(entry.path.clone(), source.clone());
            entry.body = None;
        }
    }

    // Foreign entries join the plan at the compressed-byte level. A collision with
    // a live entry is an explicit failure, never an overwrite (D11). The one
    // exception is a content-addressed resource path: identical bytes are the same
    // asset, so the modelled entry takes over (ADR-0040 D8).
    let mut foreign_paths = Vec::new();
    if let (Some(previous), Some(bytes)) = (previous.as_ref(), previous_bytes) {
        let live: BTreeSet<&str> = planned.iter().map(|entry| entry.path.as_str()).collect();
        for path in previous.foreign() {
            if path == MANIFEST_ENTRY {
                continue;
            }
            if live.contains(path.as_str()) {
                // A content-addressed resource path can legitimately reappear
                // (ADR-0040 D8): identical bytes are the same asset, so the
                // modelled entry takes over; different bytes are a real conflict,
                // never an overwrite. Everything else is a plain collision.
                let new_bytes = planned
                    .iter()
                    .find(|entry| entry.path == path.as_str())
                    .and_then(|entry| match entry.body {
                        Some(Body::Resource {
                            bytes: planned_bytes,
                            ..
                        }) => Some(planned_bytes),
                        _ => None,
                    });
                if let Some(new_bytes) = new_bytes {
                    if resources::foreign_has_same_content(bytes, path, new_bytes)? {
                        continue;
                    }
                    return Err(resources::conflict(path));
                }
                return Err(previous::conflict(path));
            }
            let record = match previous.record_for_copy(path) {
                // Copied verbatim: an unmodelled entry's record already describes
                // the bytes raw-copied below, and it was `foreign: true` in the
                // source manifest (that is why it is in `foreign()` at all).
                Some(record) => record.clone(),
                // Not described by the source manifest: measure it from the bytes.
                None => previous::measure(bytes, path)?,
            };
            copy_records.insert(path.clone(), record);
            foreign_paths.push(path.clone());
        }
    }
    for path in foreign_paths {
        planned.push(Planned {
            path,
            body: None,
            copy: None,
        });
    }
    planned.sort_by(|left, right| left.path.cmp(&right.path));

    sink.begin(None)?;
    let metrics = RefCell::new(WriteMetrics {
        written: 0,
        failure: None,
    });
    let outcome = write_entries(
        sink,
        &metrics,
        max_bytes,
        &planned,
        &copy_records,
        previous_bytes,
        snapshot,
        open_revision,
        document_uuid,
        saved_at,
        shard_map,
    );
    match outcome {
        Ok((bytes_written, entries_written, entries_copied)) => {
            if let Err(error) = sink.commit() {
                sink.abort();
                return Err(error);
            }
            Ok(SaveReport {
                saved_revision: snapshot.revision,
                bytes_written,
                entries_written,
                entries_copied,
                // The sink does not expose the committed bytes, so the archive hash
                // is not knowable here; a carrier that needs it hashes the file.
                sha256: None,
            })
        }
        Err(error) => {
            sink.abort();
            Err(error)
        }
    }
}
/// The live entry set, in sorted path order, plus the shard map it implies.
pub(crate) fn plan_entries(
    snapshot: &DocumentSnapshot,
) -> Result<(Vec<Planned<'_>>, ShardMap), StoreError> {
    let mut planned = Vec::new();
    planned.push(Planned {
        path: DOCUMENT_ENTRY.to_string(),
        body: Some(Body::Header(&snapshot.header)),
        copy: None,
    });
    planned.push(Planned {
        path: CLASSES_ENTRY.to_string(),
        body: Some(Body::Classes),
        copy: None,
    });
    // A model key the format cannot represent is refused before anything is
    // written. This is defense in depth for the sequence-0 reservation
    // (`ModelKey::from_persistent`): the allocators never issue it, so only a
    // malformed snapshot reaches here, and it must fail the save rather than
    // produce a `tables/models.json` row no reader can decode.
    for model in &snapshot.models {
        if storable_model_id(model.key).is_none() {
            return Err(unrepresentable_model(MODELS_ENTRY, model.key));
        }
    }
    planned.push(Planned {
        path: MODELS_ENTRY.to_string(),
        body: Some(Body::Models(&snapshot.models)),
        copy: None,
    });
    for (kind, rows) in &snapshot.tables.rows {
        planned.push(Planned {
            path: table_entry(*kind).to_string(),
            body: Some(Body::Table(rows)),
            copy: None,
        });
    }
    // Document textures (ADR-0038 D4/D5). The snapshot is the authority: exactly
    // one entry per texture it holds, and never one it does not — an orphan image
    // must not appear in the archive. Texture entries are never raw-copied (their
    // bytes are already in memory), so `copy: None` also means "always re-encoded".
    for (key, bytes) in &snapshot.textures {
        planned.push(Planned {
            path: texture_entry(key)?,
            body: Some(Body::Binary(&bytes[..])),
            copy: None,
        });
    }
    // Bundled resources (ADR-0040 D1/D4/D5). Content-addressed, one entry per
    // snapshot resource, and again the snapshot is the authority: a key it does
    // not hold is never written, so a dropped resource leaves no orphan entry.
    for resource in resources::plan(snapshot)? {
        planned.push(Planned {
            path: resource.path,
            body: Some(Body::Resource {
                kind: resource.kind,
                key: resource.key,
                bytes: resource.bytes,
            }),
            copy: Some(CopySource::Resource(
                resource.kind,
                resource.key.to_string(),
            )),
        });
    }

    let mut shard_map = ShardMap::new();
    let mut seen = BTreeSet::new();
    for shard in &snapshot.shards {
        // Same reservation check as the model list above, applied where the
        // entry path is built: `elements/<model>-<shard>.json` is only readable
        // if the model id round-trips back to this key.
        let Some(id) = storable_model_id(shard.model) else {
            return Err(unrepresentable_model(
                &format!("elements/{:?}-{}.json", shard.model, shard.shard.0),
                shard.model,
            ));
        };
        let path = shard_entry(id.raw(), shard.shard);
        if !seen.insert(path.clone()) {
            return Err(malformed(
                "elements",
                format!("two shards encode to the same entry {path:?}"),
            ));
        }
        shard_map
            .entry(id.raw().to_string())
            .or_default()
            .push(path.clone());
        planned.push(Planned {
            path,
            body: Some(Body::Shard(shard)),
            copy: Some(CopySource::Shard(shard.model, shard.shard)),
        });
    }
    for paths in shard_map.values_mut() {
        paths.sort();
    }
    Ok((planned, shard_map))
}
/// A refused [`ModelKey`]: the entry it would have named, and the key itself.
///
/// Stable marker [`markers::UNREPRESENTABLE_MODEL`] — never `invalid_document`,
/// which describes a malformed *archive*; here the snapshot is malformed and the
/// save is refused before an unreadable archive can be produced.
pub(crate) fn unrepresentable_model(path: &str, model: ModelKey) -> StoreError {
    StoreError::new(
        markers::UNREPRESENTABLE_MODEL,
        format!("{path} names {model:?}, which has no model id this format can read back"),
    )
}
/// Whether a shard entry may be copied from the previous archive instead of
/// re-encoded.
///
/// Every condition is required: the source manifest must list the path as a shard,
/// describe it as a modelled entry, and the commit must not have touched either
/// side of the row (a move dirties the old shard through `prev_shards`).
pub(crate) fn copyable_shard(
    previous: &PreviousArchive,
    dirty: &ChangeScope,
    path: &str,
    model: ModelKey,
    shard: Shard,
) -> bool {
    previous.lists_shard(path)
        && previous.record(path).is_some_and(|record| !record.foreign)
        && !dirty.shards.contains(&(model, shard))
        && !dirty.prev_shards.contains(&(model, shard))
}
/// `elements/<model raw>-<shard>.json`.
pub(crate) fn shard_entry(model_raw: i64, shard: cad_domain::ymodel::Shard) -> String {
    format!("elements/{model_raw}-{}.json", shard.0)
}
/// The archive path of one document texture: `textures/<key>` (ADR-0038 D4).
///
/// The key is re-validated here rather than trusted: it becomes a path inside an
/// untrusted container, so a `/`, a `..` or an uppercase spelling would either
/// escape `textures/` or name an entry no reader could resolve. Refusing it at
/// write time means no archive this build produces can carry such a name.
pub(crate) fn texture_entry(key: &str) -> Result<String, StoreError> {
    if !cad_domain::is_valid_texture_key(key) {
        return Err(malformed(
            "textures",
            format!("{key:?} is not a valid texture key (expected <32 lowercase hex>.png|.jpg)"),
        ));
    }
    Ok(format!("textures/{key}"))
}
