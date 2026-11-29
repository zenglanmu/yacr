#![allow(unused_imports, unused_macros)]
use super::*;

/// The table kind one entry path holds, if this build models it.
pub(crate) fn table_kind_for_entry(path: &str) -> Option<TableKind> {
    TABLE_ENTRIES
        .iter()
        .find(|(kind, entry)| {
            // `table_entry` is the authority; the literal above is only a fast path.
            *entry == path && table_entry(*kind) == path
        })
        .map(|(kind, _)| *kind)
}
pub(crate) fn parse_shards(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    manifest: &Manifest,
    models: &[ModelRecord],
) -> Result<ShardEntries, StoreError> {
    let model_keys: BTreeMap<i64, ModelKey> = models
        .iter()
        .map(|model| (model.key.persistent().raw(), model.key))
        .collect();
    let mut shards = Vec::new();
    let mut shard_paths: BTreeMap<i64, Vec<String>> = BTreeMap::new();
    for record in listed_live(manifest) {
        if !record.path.starts_with("elements/") {
            continue;
        }
        let (model_raw, shard) = parse_shard_path(&record.path)?;
        let model = *model_keys.get(&model_raw).ok_or_else(|| {
            malformed(
                &record.path,
                format!("model {model_raw} is not listed in {MODELS_ENTRY}"),
            )
        })?;
        let value = read_json(archive, record)?;
        let Value::Array(items) = value else {
            return Err(malformed(
                &record.path,
                "a shard entry must be a JSON array of element payloads",
            ));
        };
        let mut elements = Vec::with_capacity(items.len());
        for item in items {
            elements.push(element_snapshot(&record.path, item)?);
        }
        elements.sort_by_key(|element| element.id.0);
        for pair in elements.windows(2) {
            if pair[0].id == pair[1].id {
                return Err(malformed(
                    &record.path,
                    format!("element id {} appears twice in one shard", pair[0].id.0),
                ));
            }
        }
        shards.push(ShardSnapshot {
            model,
            shard,
            elements,
        });
        shard_paths
            .entry(model_raw)
            .or_default()
            .push(record.path.clone());
    }
    Ok((shards, shard_paths))
}
/// The prefix every document texture entry carries (ADR-0038 D4).
pub(crate) const TEXTURES_PREFIX: &str = "textures/";
/// The document texture key one entry path names, when the path really is a
/// `textures/<valid key>` entry.
///
/// One helper for both the "do we model this entry?" check and the decode, so the
/// two can never disagree about what a texture entry is.
pub(crate) fn texture_key(path: &str) -> Option<&str> {
    path.strip_prefix(TEXTURES_PREFIX)
        .filter(|key| cad_domain::is_valid_texture_key(key))
}
/// Every listed `textures/<key>` entry, verified and decoded into the snapshot's
/// texture table (ADR-0038 D3/D4).
///
/// Verification is the existing entry path — [`check_listed_entries`] already
/// compared the zip CRC and `len_c`, and [`read_entry`] checks the stored payload's
/// `sha256_c` and the SHA-256/length of the bytes it yields — so a corrupted or
/// truncated image refuses the open instead of entering the document. An
/// **unlisted** `textures/...` entry never reaches
/// here: [`foreign_entries`] keeps it as a preserved foreign entry, exactly like
/// any other unmodelled blob.
pub(crate) fn parse_textures(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    manifest: &Manifest,
) -> Result<BTreeMap<String, Arc<[u8]>>, StoreError> {
    let mut textures = BTreeMap::new();
    for record in listed_live(manifest) {
        let Some(key) = texture_key(&record.path) else {
            continue;
        };
        let bytes = read_entry(archive, record)?;
        if bytes.is_empty() {
            return Err(malformed(
                &record.path,
                "a texture entry must not be empty (an empty image cannot decode)",
            ));
        }
        textures.insert(key.to_string(), Arc::from(bytes));
    }
    Ok(textures)
}
/// Every listed `resources/<kind>/<key>` entry, decoded into the snapshot
/// (ADR-0040 D1/D4/D5/D6).
///
/// The key is content-addressed, so the manifest's `sha256` — already verified
/// against the payload by [`read_entry`] — must start with the key's hex prefix.
/// Without that check an archive whose key disagrees with its bytes would be
/// re-saved under the wrong name and then raw-copied forever (D1).
///
/// The mapping comes from `tables/resources.json`, which is a plain row array
/// (D4): its rows name the payloads, and the two sets must be equal. An entry
/// whose name is not in the canonical `resources/<kind>/<32 hex>.<ext>` form never
/// reaches here — [`is_modelled`] refuses it as [`markers::UNSUPPORTED_MINOR`].
pub(crate) fn parse_resources(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    manifest: &Manifest,
    tables: &TableSnapshot,
) -> Result<ResourceEntries, StoreError> {
    let mapping = resources::decode_rows(tables.get(TableKind::Resources).unwrap_or(&[]))?;
    let mut payloads: BTreeMap<(BundledKind, String), Arc<[u8]>> = BTreeMap::new();
    for record in listed_live(manifest) {
        let Some((kind, key)) = resource_entry(&record.path) else {
            continue;
        };
        // D10: the archive is untrusted input, so the declared length is capped
        // before the entry is decompressed, not after it is in memory.
        resources::check_budget(&record.path, record.len)?;
        resources::check_read_key_matches_digest(kind, key, &record.sha256, &record.path)?;
        let bytes = read_entry(archive, record)?;
        payloads.insert((kind, key.to_string()), Arc::from(bytes));
    }
    resources::check_mapping(&payloads, &mapping)?;
    let (names, sources) = mapping;
    Ok((payloads, names, sources))
}
/// Every element row: the payload plus the identity the payload carries.
pub(crate) fn element_snapshot(path: &str, value: Value) -> Result<ElementSnapshot, StoreError> {
    let Some(raw) = value.get("id").and_then(Value::as_i64) else {
        return Err(malformed(
            path,
            "an element payload must carry a top-level \"id\" integer",
        ));
    };
    let id = PersistentId::from_raw(raw)
        .ok_or_else(|| malformed(path, format!("element id {raw} is not storable")))?;
    if id.kind() != IdKind::Entity {
        return Err(malformed(
            path,
            format!("element id {raw} is not an Entity identifier"),
        ));
    }
    Ok(ElementSnapshot {
        id: EntityId::from_seq(id.seq()),
        payload: value,
    })
}
/// `elements/<model raw>-<shard>.json`.
pub(crate) fn parse_shard_path(path: &str) -> Result<(i64, Shard), StoreError> {
    let bad = || malformed(path, "not of the form elements/<model>-<shard>.json");
    let rest = path.strip_prefix("elements/").ok_or_else(bad)?;
    let stem = rest.strip_suffix(".json").ok_or_else(bad)?;
    let (model, shard) = stem.split_once('-').ok_or_else(bad)?;
    let model: i64 = model.parse().map_err(|_| bad())?;
    let shard: u64 = shard.parse().map_err(|_| bad())?;
    let id = PersistentId::from_raw(model)
        .ok_or_else(|| malformed(path, format!("model id {model} is not storable")))?;
    if ModelKey::from_persistent(id).is_none() {
        return Err(malformed(
            path,
            format!("model id {model} is not a Model identifier"),
        ));
    }
    Ok((model, Shard(shard)))
}
/// `shard_map` must describe exactly the shard entries the archive holds.
pub(crate) fn check_shard_map(
    manifest: &Manifest,
    shard_paths: &BTreeMap<i64, Vec<String>>,
) -> Result<(), StoreError> {
    let mut declared: BTreeMap<i64, Vec<String>> = BTreeMap::new();
    for (model, paths) in &manifest.shard_map {
        let raw: i64 = model
            .parse()
            .map_err(|_| malformed(MANIFEST_ENTRY, format!("bad shard_map key {model:?}")))?;
        declared.insert(raw, paths.clone());
    }
    if &declared != shard_paths {
        return Err(malformed(
            MANIFEST_ENTRY,
            "shard_map does not match the elements/ entries in the archive",
        ));
    }
    Ok(())
}
/// The listed entries this build re-encodes.
pub(crate) fn listed_live(manifest: &Manifest) -> impl Iterator<Item = &EntryRecord> {
    manifest.entries.iter().filter(|record| !record.foreign)
}
/// A required entry that must be listed, present and non-foreign.
pub(crate) fn required_entry<'a>(
    manifest: &'a Manifest,
    path: &'static str,
) -> Result<&'a EntryRecord, StoreError> {
    match manifest.entry(path) {
        Some(record) if !record.foreign => Ok(record),
        _ => Err(malformed(
            MANIFEST_ENTRY,
            format!("{path} must be a listed, non-foreign entry"),
        )),
    }
}
/// The stored payload of one entry, bounded by `len_c` and verified against
/// `sha256_c` when the manifest records one.
///
/// The read is capped at `len_c + 1` so a truncated or padded entry fails the
/// length comparison instead of growing the buffer; for a modelled entry the
/// digest then matches the bytes the manifest describes.
pub(crate) fn read_payload(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    record: &EntryRecord,
) -> Result<Vec<u8>, StoreError> {
    let file = archive
        .by_name(&record.path)
        .map_err(|error| malformed(&record.path, error))?;
    let mut bytes = Vec::new();
    let read = file
        .take(record.len_c.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|error| malformed(&record.path, error))?;
    if read as u64 != record.len_c {
        return Err(malformed(
            &record.path,
            format!(
                "read {read} stored bytes, manifest.json records {}",
                record.len_c
            ),
        ));
    }
    if let Some(expected) = &record.sha256_c {
        if sha256_hex(&bytes) != *expected {
            return Err(malformed(
                &record.path,
                "SHA-256 of the stored payload does not match manifest.json",
            ));
        }
    }
    Ok(bytes)
}
/// Read one entry's logical bytes, by codec, and verify them.
///
/// The order is integrity first: the **stored** payload is hashed before it is
/// decoded, so a corrupt frame is refused without spending decode work on it; the
/// decoded bytes are then hashed again (a decode to a different byte string must
/// fail even if the stored bytes were intact).
pub(crate) fn read_entry(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    record: &EntryRecord,
) -> Result<Vec<u8>, StoreError> {
    let bytes = match record.codec {
        Codec::Zstd => {
            codec::decode_frame(&read_payload(archive, record)?, record.len, &record.path)?
        }
        Codec::Raw => read_payload(archive, record)?,
        // Every caller is a listed, non-foreign entry; an opaque record there is a
        // manifest that describes bytes no codec can produce.
        Codec::Opaque => {
            return Err(malformed(
                &record.path,
                "an opaque entry is copied, never decoded as a modelled entry",
            ))
        }
    };
    let digest = sha256_hex(&bytes);
    if digest != record.sha256 {
        return Err(malformed(
            &record.path,
            "SHA-256 of the logical bytes does not match manifest.json",
        ));
    }
    if bytes.len() as u64 != record.len {
        return Err(malformed(
            &record.path,
            format!(
                "decoded {} bytes, manifest.json records {}",
                bytes.len(),
                record.len
            ),
        ));
    }
    Ok(bytes)
}
pub(crate) fn read_json(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    record: &EntryRecord,
) -> Result<Value, StoreError> {
    let bytes = read_entry(archive, record)?;
    serde_json::from_slice(&bytes).map_err(|error| malformed(&record.path, error))
}
/// Raw bytes of one entry, unverified — only `manifest.json` itself is read this
/// way, because its hash is not listed anywhere by design.
pub(crate) fn read_all(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    path: &str,
) -> Result<Vec<u8>, StoreError> {
    let mut file = archive
        .by_name(path)
        .map_err(|error| malformed(path, error))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|error| malformed(path, error))?;
    Ok(bytes)
}
/// Every listed, non-foreign entry must be one this build can re-encode.
pub(crate) fn check_known_entries(manifest: &Manifest) -> Result<(), StoreError> {
    for record in listed_live(manifest) {
        if is_modelled(&record.path) {
            continue;
        }
        return Err(unknown_live_entry(&record.path));
    }
    Ok(())
}
pub(crate) fn is_modelled(path: &str) -> bool {
    path == DOCUMENT_ENTRY
        || path == CLASSES_ENTRY
        || path == MODELS_ENTRY
        || table_kind_for_entry(path).is_some()
        || texture_key(path).is_some()
        || resource_entry(path).is_some()
        || parse_shard_path(path).is_ok()
}
/// Refuse a listed entry this build does not model (a newer writer's data): the
/// next save would drop it, which D11 forbids.
pub(crate) fn unknown_live_entry(path: &str) -> StoreError {
    StoreError::new(
        markers::UNSUPPORTED_MINOR,
        format!(
            "{path} is a listed entry this build does not model; refusing to open \
             rather than dropping it on the next save"
        ),
    )
}
