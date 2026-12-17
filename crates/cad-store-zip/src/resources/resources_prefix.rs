#![allow(unused_imports, unused_macros)]
use super::*;

/// The prefix every bundled-resource entry carries.
pub(crate) const RESOURCES_PREFIX: &str = "resources/";
/// The `tables/resources.json` context used in every refusal from this module.
pub(crate) const TABLE: &str = "tables/resources.json";
/// The logical name and collection-time source of each bundled resource, keyed by
/// `(kind, key)` exactly like [`cad_db::DocumentSnapshot::resources`].
///
/// `sources` holds an entry **only when a path was recorded**: "no path" has one
/// spelling (the absent key), matching `cad-db`'s builder and the snapshot field.
/// A `null` or absent `source` row therefore does not invent a `None` entry, which
/// is what keeps a load → snapshot cycle a fixed point.
pub(crate) type ResourceTables = (
    BTreeMap<(BundledKind, String), String>,
    BTreeMap<(BundledKind, String), Option<String>>,
);
/// The kind and key of a `resources/<kind>/<32 lowercase hex>.<ext>` entry.
///
/// `None` for anything else — a different prefix, an unknown kind, a key with a
/// path component, an uppercase extension, an extension the kind does not allow.
/// There is no repair and no case folding (ADR-0040 D1).
pub(crate) fn resource_entry(path: &str) -> Option<(BundledKind, &str)> {
    let rest = path.strip_prefix(RESOURCES_PREFIX)?;
    let (token, key) = rest.split_once('/')?;
    let kind = BundledKind::parse(token)?;
    is_valid_bundled_key(kind, key).then_some((kind, key))
}
/// The archive path of one snapshot resource, validated first.
///
/// It is defined in terms of [`resource_entry`] rather than re-checking the key
/// form: the planner and the reader must agree on what a resource entry is, or
/// this build would write an archive it then refuses to open. The wrapper exists
/// only to turn "not a valid key" into a marker-bearing error.
pub(crate) fn resource_path(kind: BundledKind, key: &str) -> Result<String, StoreError> {
    let path = format!("{RESOURCES_PREFIX}{kind}/{key}");
    match resource_entry(&path) {
        Some((found_kind, found_key)) if found_kind == kind && found_key == key => Ok(path),
        _ => Err(StoreError::new(
            markers::RESOURCE_UNSUPPORTED_KIND,
            format!("{key:?} is not a valid {kind} resource key"),
        )),
    }
}
/// Refuse a key whose hex prefix is not the payload's SHA-256 prefix, on **read**.
///
/// `sha256` is the digest the manifest records, already verified against the
/// decompressed bytes by [`crate::read`]: a key that does not name them describes
/// an archive that lies about its own content, i.e. `ymodel.invalid_document`.
pub(crate) fn check_read_key_matches_digest(
    kind: BundledKind,
    key: &str,
    sha256: &str,
    path: &str,
) -> Result<(), StoreError> {
    key_matches_digest(key, sha256)
        .then_some(())
        .ok_or_else(|| malformed(path, key_mismatch(kind, key, sha256)))
}
/// Refuse a key whose hex prefix is not the payload's SHA-256 prefix, on **write**.
///
/// The bytes are the caller's, and the manifest will be generated from them, so a
/// mismatch is not a corrupt file: it is a collector that computed the wrong key
/// (`resource.invalid_key`, ADR-0040 D1/D12). Reporting it as
/// `ymodel.invalid_document` would blame the document for a caller bug.
pub(crate) fn check_write_key_matches_digest(
    kind: BundledKind,
    key: &str,
    sha256: &str,
    path: &str,
) -> Result<(), StoreError> {
    key_matches_digest(key, sha256)
        .then_some(())
        .ok_or_else(|| {
            StoreError::new(
                markers::RESOURCE_INVALID_KEY,
                format!("{path}: {}", key_mismatch(kind, key, sha256)),
            )
        })
}
/// Whether `sha256` starts with the key's 32-hex prefix.
pub(crate) fn key_matches_digest(key: &str, sha256: &str) -> bool {
    let hex = key.split_once('.').map_or(key, |(hex, _)| hex);
    sha256.len() == 64 && sha256.starts_with(hex)
}
pub(crate) fn key_mismatch(kind: BundledKind, key: &str, sha256: &str) -> String {
    let hex = key.split_once('.').map_or(key, |(hex, _)| hex);
    format!(
        "the {kind} resource key {key:?} does not name its own payload: \
         expected the sha256 to start with {hex:?}, got {sha256:?}"
    )
}
/// The per-entry read budget for one bundled resource (ADR-0040 D10).
///
/// The same 32 MiB the collector enforces: the archive is untrusted input, so a
/// manifest-declared length above it is refused before the entry is decompressed
/// instead of being allocated.
///
/// `cad-host`'s collector states the same number for the way in
/// (`save_resources::RESOURCE_BUDGET_ENTRY_BYTES`); the store cannot share that
/// constant without depending on a crate above it, so this is the one place the
/// read side states the limit.
pub(crate) const MAX_RESOURCE_BYTES: u64 = 32 * 1024 * 1024;
/// Refuse one resource entry whose declared length is over the read budget.
pub(crate) fn check_budget(path: &str, len: u64) -> Result<(), StoreError> {
    if len > MAX_RESOURCE_BYTES {
        return Err(StoreError::new(
            markers::RESOURCE_BUDGET_ENTRY,
            format!(
                "{path}: {len} bytes exceeds the {MAX_RESOURCE_BYTES}-byte \
                 per-entry resource budget"
            ),
        ));
    }
    Ok(())
}
/// A previous archive holds **different** bytes at a modelled resource path.
pub(crate) fn conflict(path: &str) -> StoreError {
    StoreError::new(
        markers::RESOURCE_CONFLICT,
        format!("{path:?} already holds different bytes in the previous archive"),
    )
}
/// The chunk size binary payloads are measured in.
pub(crate) const BINARY_CHUNK: usize = 64 * 1024;
/// `(sha256, len, crc32)` of `bytes` in **one** pass over them (ADR-0040 D15).
///
/// `len` is `bytes.len()` rather than an accumulator, so the pass really is one:
/// hash and CRC share the same chunk sequence and nothing is copied.
pub(crate) fn measure(bytes: &[u8]) -> (String, u64, u32) {
    let mut hasher = Sha256Sum::new();
    let mut crc = Crc32::new();
    for chunk in bytes.chunks(BINARY_CHUNK) {
        hasher.update(chunk);
        crc.update(chunk);
    }
    (hasher.hex(), bytes.len() as u64, crc.finish())
}
/// One resource the save must write, derived from the snapshot.
pub(crate) struct PlannedResource<'a> {
    pub(crate) path: String,
    pub(crate) kind: BundledKind,
    pub(crate) key: &'a str,
    pub(crate) bytes: &'a [u8],
}
/// The `resources/<kind>/<key>` entries a snapshot implies, in `(kind, key)` order.
///
/// The snapshot is the authority (D5): a key it does not hold is never planned, so
/// a dropped resource leaves no orphan entry.
///
/// # The mapping exists in two forms, and they must agree
///
/// The rows actually written are `snapshot.tables[Resources]`, while
/// `resource_names`/`resource_sources` are the snapshot's own view. Decoding the
/// rows and requiring them to equal those maps means a name or source edited in
/// one representation only refuses the save instead of being silently reverted on
/// load (ADR-0040 D4). "No source path" has one spelling: an absent key on both
/// sides.
pub(crate) fn plan(snapshot: &DocumentSnapshot) -> Result<Vec<PlannedResource<'_>>, StoreError> {
    // 1. Every payload must have a name and a canonical path. This runs first so a
    //    caller that computed a wrong key is refused as `resource.unsupported_kind`,
    //    not as a mapping disagreement caused by the same bug.
    let mut planned = Vec::with_capacity(snapshot.resources.len());
    for (id, bytes) in &snapshot.resources {
        let (kind, key) = (id.0, id.1.as_str());
        if !snapshot.resource_names.contains_key(id) {
            return Err(malformed(
                RESOURCES_PREFIX,
                format!("{RESOURCES_PREFIX}{kind}/{key}: a bundled resource has no logical name"),
            ));
        }
        planned.push(PlannedResource {
            path: resource_path(kind, key)?,
            kind,
            key,
            bytes: &bytes[..],
        });
    }

    // 2. The rows written are `tables[Resources]`; they must say the same thing as
    //    the snapshot's own maps (names **and** sources).
    let decoded = decode_rows(snapshot.tables.get(TableKind::Resources).unwrap_or(&[]))?;
    let declared: ResourceTables = (
        snapshot.resource_names.clone(),
        snapshot
            .resource_sources
            .iter()
            // `None` and an absent key are one state (`cad-db`'s builder removes
            // the entry), so a stray `None` is not a disagreement.
            .filter(|(_, source)| source.is_some())
            .map(|(id, source)| (id.clone(), source.clone()))
            .collect(),
    );
    if decoded != declared {
        return Err(malformed(
            TABLE,
            "the resource rows and the snapshot's name/source maps disagree; \
             one representation was edited without the other",
        ));
    }

    // 3. A name without a payload would be written and then refused on read.
    for (id, name) in &snapshot.resource_names {
        if !snapshot.resources.contains_key(id) {
            let (kind, key) = (id.0, id.1.as_str());
            return Err(malformed(
                TABLE,
                format!(
                    "{kind} {name:?} has no {RESOURCES_PREFIX}{kind}/{key} payload in the snapshot"
                ),
            ));
        }
    }
    Ok(planned)
}
/// Whether the previous archive's foreign bytes at `path` are `new_bytes`.
///
/// Only meaningful for a content-addressed `resources/<kind>/<key>` path (D8): the
/// same key is the same asset, so identical bytes let the modelled entry take over
/// the foreign record instead of refusing the save. `false` means the collision is
/// real and the caller must refuse with [`conflict`].
///
/// The comparison is derived from the **blob**, not from the source manifest: a
/// `foreign: true` record's `sha256` is never verified at load (foreign entries are
/// only CRC-checked), so trusting it would both refuse byte-identical blobs and
/// let a lying record win a takeover.
pub(crate) fn foreign_has_same_content(
    previous_bytes: &[u8],
    path: &str,
    new_bytes: &[u8],
) -> Result<bool, StoreError> {
    let measured = crate::previous::measure(previous_bytes, path)?.sha256;
    Ok(measured == sha256_hex(new_bytes))
}
/// Decode `tables/resources.json` into the two maps the snapshot carries.
///
/// Strict in the same way every table codec is: unknown fields, wrong types, an
/// unknown `kind`, a key that is not in canonical form, an empty `name`, one
/// `(kind, name)` bound to two keys, and one key listed twice are all refused —
/// the writer re-serializes whole rows, so it cannot preserve a field it does not
/// model, and a name that resolves to two payloads is not a mapping.
///
/// `source` may be a string, `null` or absent; all three mean "no recorded path"
/// (D4). An absent table is an empty mapping.
pub(crate) fn decode_rows(rows: &[Value]) -> Result<ResourceTables, StoreError> {
    let mut names: BTreeMap<(BundledKind, String), String> = BTreeMap::new();
    let mut sources: BTreeMap<(BundledKind, String), Option<String>> = BTreeMap::new();
    let mut by_name: BTreeMap<(BundledKind, String), String> = BTreeMap::new();

    for row in rows {
        let mut reader = Reader::new(row, TABLE)?;
        let key = reader.string("key")?;
        let token = reader.string("kind")?;
        let kind = BundledKind::parse(&token).ok_or_else(|| {
            malformed(
                TABLE,
                format!(
                    "kind: unknown resource kind {token:?} (expected font, xref, image or pointcloud)"
                ),
            )
        })?;
        if !is_valid_bundled_key(kind, &key) {
            return Err(malformed(
                TABLE,
                format!("key: {kind} {key:?} is not a valid bundled-resource key"),
            ));
        }
        let name = reader.string("name")?;
        if name.trim().is_empty() {
            return Err(malformed(
                TABLE,
                format!("name: {kind} {key:?} has an empty logical name"),
            ));
        }
        let source = reader.string_if_present("source")?;
        reader.finish()?;

        // `(kind, name)` is the uniqueness key (D4): a second key for one name
        // would make the name resolve to two payloads.
        match by_name.entry((kind, name.clone())) {
            Entry::Occupied(existing) if *existing.get() == key => {
                return Err(malformed(
                    TABLE,
                    format!("{kind} {name:?} is listed twice for key {key:?}"),
                ));
            }
            Entry::Occupied(existing) => {
                return Err(StoreError::new(
                    markers::RESOURCE_NAME_CONFLICT,
                    format!(
                        "{TABLE}: {kind} {name:?} is bound to both {:?} and {key:?}",
                        existing.get()
                    ),
                ));
            }
            Entry::Vacant(slot) => {
                slot.insert(key.clone());
            }
        }
        if names.insert((kind, key.clone()), name).is_some() {
            return Err(malformed(TABLE, format!("duplicate resource key {key:?}")));
        }
        // One spelling for "no path": the map holds an entry only when a path was
        // recorded (`cad-db`'s builder removes it otherwise), so a `null` row does
        // not resurrect a `None` entry and a load → snapshot stays a fixed point.
        if let Some(source) = source {
            sources.insert((kind, key), Some(source));
        }
    }
    Ok((names, sources))
}
/// Refuse a payload no row names, or a row with no payload (D4/D5).
///
/// The two are one set: the row is the logical name of exactly one entry, and the
/// entry exists because the snapshot holds it. A mismatch would make the loaded
/// snapshot describe a resource the archive does not carry (or the reverse), which
/// `cad-db` refuses later with a weaker message.
pub(crate) fn check_mapping(
    payloads: &BTreeMap<(BundledKind, String), Arc<[u8]>>,
    tables: &ResourceTables,
) -> Result<(), StoreError> {
    let (names, _) = tables;
    for (kind, key) in payloads.keys() {
        if !names.contains_key(&(*kind, key.clone())) {
            return Err(malformed(
                &format!("{RESOURCES_PREFIX}{kind}/{key}"),
                format!("the payload is not listed in {TABLE}"),
            ));
        }
    }
    for ((kind, key), name) in names {
        if !payloads.contains_key(&(*kind, key.clone())) {
            return Err(malformed(
                TABLE,
                format!("{kind} {name:?} has no {RESOURCES_PREFIX}{kind}/{key} payload entry"),
            ));
        }
    }
    Ok(())
}
