#![allow(unused_imports, unused_macros)]
use super::*;

/// Context string for every error raised while decoding this entry.
pub(crate) const CONTEXT: &str = "manifest.json";
/// How one entry's stored payload is interpreted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Codec {
    /// One RFC 8878 zstd frame holding the entry's JSON bytes.
    Zstd,
    /// The payload is the entry's bytes verbatim.
    Raw,
    /// A foreign/unmodelled entry: never decoded, only copied.
    Opaque,
}
impl Codec {
    /// The manifest spelling of this codec.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Codec::Zstd => "zstd",
            Codec::Raw => "raw",
            Codec::Opaque => "opaque",
        }
    }

    /// Parse the manifest spelling; anything else is malformed.
    fn parse(token: &str) -> Option<Codec> {
        match token {
            "zstd" => Some(Codec::Zstd),
            "raw" => Some(Codec::Raw),
            "opaque" => Some(Codec::Opaque),
            _ => None,
        }
    }
}
/// One row of `manifest.entries`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EntryRecord {
    pub path: String,
    /// How the stored payload is interpreted.
    pub codec: Codec,
    /// Lowercase hex SHA-256 of the **logical** bytes (after decoding).
    pub sha256: String,
    /// Lowercase hex SHA-256 of the **stored** payload, when this build modelled
    /// it; `None` exactly for [`Codec::Opaque`].
    pub sha256_c: Option<String>,
    /// Logical (decompressed) length.
    pub len: u64,
    /// Stored payload length, i.e. the zip entry's `compressed_size`.
    pub len_c: u64,
    /// The zip CRC-32 the central directory records for this entry. For a
    /// `Stored` entry (everything this build encodes) that is the stored payload's
    /// CRC; a copied foreign entry keeps its writer's value.
    pub crc: u32,
    /// An entry this build does not model and only copies through.
    pub foreign: bool,
}
/// The decoded `manifest.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Manifest {
    pub format: FormatVersion,
    pub generator: String,
    pub document_uuid: String,
    pub open_revision: u64,
    pub saved_revision: u64,
    pub saved_at: Option<String>,
    /// Raw model id (decimal) → this model's shard entries, sorted.
    pub shard_map: BTreeMap<String, Vec<String>>,
    /// Every entry of the archive except `manifest.json`, sorted by path.
    pub entries: Vec<EntryRecord>,
}
impl Manifest {
    /// The record of one entry, if the manifest describes it.
    pub fn entry(&self, path: &str) -> Option<&EntryRecord> {
        self.entries.iter().find(|entry| entry.path == path)
    }

    /// The subset a caller outside this crate is allowed to see.
    pub fn summary(&self, foreign_entries: Vec<String>) -> ManifestSummary {
        ManifestSummary {
            format: self.format,
            document_uuid: self.document_uuid.clone(),
            open_revision: Revision(self.open_revision),
            saved_revision: Revision(self.saved_revision),
            foreign_entries,
        }
    }

    /// The `manifest.json` object, with `entries` sorted by path.
    pub fn to_json_value(&self) -> Value {
        let mut sorted: Vec<&EntryRecord> = self.entries.iter().collect();
        sorted.sort_by(|left, right| left.path.cmp(&right.path));
        let entries: Vec<Value> = sorted.iter().map(|entry| entry.to_json_value()).collect();

        let mut shard_map = Map::new();
        for (model, paths) in &self.shard_map {
            shard_map.insert(
                model.clone(),
                Value::Array(
                    paths
                        .iter()
                        .map(|path| Value::String(path.clone()))
                        .collect(),
                ),
            );
        }

        let mut format = Map::new();
        format.insert("read".to_string(), Value::from(self.format.read));
        format.insert("write".to_string(), Value::from(self.format.write));
        format.insert("minor".to_string(), Value::from(self.format.minor));

        let mut map = Map::new();
        map.insert("format".to_string(), Value::Object(format));
        map.insert(
            "generator".to_string(),
            Value::String(self.generator.clone()),
        );
        map.insert(
            "document_uuid".to_string(),
            Value::String(self.document_uuid.clone()),
        );
        map.insert("open_revision".to_string(), Value::from(self.open_revision));
        map.insert(
            "saved_revision".to_string(),
            Value::from(self.saved_revision),
        );
        map.insert(
            "saved_at".to_string(),
            match &self.saved_at {
                Some(text) => Value::String(text.clone()),
                None => Value::Null,
            },
        );
        map.insert("shard_map".to_string(), Value::Object(shard_map));
        map.insert("entries".to_string(), Value::Array(entries));
        Value::Object(map)
    }

    /// Read a `manifest.json` object.
    ///
    /// Every rule this module documents is checked here; nothing is repaired and
    /// no default is invented.
    pub fn from_json_value(value: &Value) -> Result<Manifest, StoreError> {
        let mut reader = Reader::new(value, CONTEXT)?;

        let mut format_reader = Reader::new(&reader.object("format")?, "manifest.format")?;
        let read = u32_field(&mut format_reader, "read")?;
        let write = u32_field(&mut format_reader, "write")?;
        let minor = u32_field(&mut format_reader, "minor")?;
        format_reader.finish()?;

        let generator = reader.string("generator")?;
        let document_uuid = reader.string("document_uuid")?;
        let open_revision = reader.u64("open_revision")?;
        let saved_revision = reader.u64("saved_revision")?;
        let saved_at = reader.opt_string("saved_at")?;

        let shard_map_value = reader.object("shard_map")?;
        let mut shard_map = BTreeMap::new();
        let shard_map_object = shard_map_value
            .as_object()
            .expect("Reader::object returns an object");
        for (model, paths) in shard_map_object {
            if model.parse::<i64>().is_err() {
                return Err(malformed(
                    CONTEXT,
                    format!("shard_map key {model:?} is not a decimal model id"),
                ));
            }
            let Value::Array(items) = paths else {
                return Err(malformed(
                    CONTEXT,
                    format!("shard_map[{model:?}] must be an array of entry paths"),
                ));
            };
            let mut list = Vec::with_capacity(items.len());
            for item in items {
                match item {
                    Value::String(path) => list.push(path.clone()),
                    _ => {
                        return Err(malformed(
                            CONTEXT,
                            format!("shard_map[{model:?}] must hold strings"),
                        ))
                    }
                }
            }
            list.sort();
            shard_map.insert(model.clone(), list);
        }

        let mut entries = Vec::new();
        for item in reader.array("entries")? {
            entries.push(EntryRecord::from_json_value(&item)?);
        }
        reader.finish()?;

        entries.sort_by(|left, right| left.path.cmp(&right.path));
        for pair in entries.windows(2) {
            if pair[0].path == pair[1].path {
                return Err(malformed(
                    CONTEXT,
                    format!("entry {:?} is listed twice", pair[0].path),
                ));
            }
        }
        if let Some(entry) = entries.iter().find(|entry| entry.path == MANIFEST_ENTRY) {
            return Err(malformed(
                CONTEXT,
                format!("{} must not list itself", entry.path),
            ));
        }
        if entries.iter().any(|entry| entry.path.is_empty()) {
            return Err(malformed(CONTEXT, "an entry path must not be empty"));
        }

        Ok(Manifest {
            format: FormatVersion { read, write, minor },
            generator,
            document_uuid,
            open_revision,
            saved_revision,
            saved_at,
            shard_map,
            entries,
        })
    }
}
/// Read only `format.{read,write,minor}` from a decoded `manifest.json`.
///
/// The read path runs the version gate **before** the full manifest is parsed:
/// an archive written by a build with a different entry codec must be refused
/// with `unsupported_version`/`unsupported_minor`, not with a confusing
/// `invalid_document` about a field it does not carry. `format` itself is strict
/// (unknown keys inside it are refused, like the full parse); every other
/// top-level field is ignored here and validated later by
/// [`Manifest::from_json_value`].
pub(crate) fn probe_format(value: &Value) -> Result<FormatVersion, StoreError> {
    let mut reader = Reader::new(value, CONTEXT)?;
    let mut format = Reader::new(&reader.object("format")?, "manifest.format")?;
    let read = u32_field(&mut format, "read")?;
    let write = u32_field(&mut format, "write")?;
    let minor = u32_field(&mut format, "minor")?;
    format.finish()?;
    Ok(FormatVersion { read, write, minor })
}
impl EntryRecord {
    fn to_json_value(&self) -> Value {
        let mut map = Map::new();
        map.insert(
            "codec".to_string(),
            Value::String(self.codec.as_str().to_string()),
        );
        map.insert("path".to_string(), Value::String(self.path.clone()));
        map.insert("sha256".to_string(), Value::String(self.sha256.clone()));
        map.insert(
            "sha256_c".to_string(),
            match &self.sha256_c {
                Some(hash) => Value::String(hash.clone()),
                None => Value::Null,
            },
        );
        map.insert("len".to_string(), Value::from(self.len));
        map.insert("len_c".to_string(), Value::from(self.len_c));
        map.insert("crc".to_string(), Value::from(self.crc));
        map.insert("foreign".to_string(), Value::Bool(self.foreign));
        Value::Object(map)
    }

    fn from_json_value(value: &Value) -> Result<EntryRecord, StoreError> {
        let mut reader = Reader::new(value, CONTEXT)?;
        let token = reader.string("codec")?;
        let codec = Codec::parse(&token).ok_or_else(|| {
            malformed(
                CONTEXT,
                format!("codec: {token:?} is not zstd, raw or opaque"),
            )
        })?;
        let path = reader.string("path")?;
        let sha256 = reader.string("sha256")?;
        check_hash(&path, "sha256", &sha256)?;
        let sha256_c = match reader.opt_string("sha256_c")? {
            Some(hash) => {
                check_hash(&path, "sha256_c", &hash)?;
                Some(hash)
            }
            None => None,
        };
        let len = reader.u64("len")?;
        let len_c = reader.u64("len_c")?;
        let crc = reader.u64("crc")?;
        let crc = u32::try_from(crc)
            .map_err(|_| malformed(CONTEXT, format!("{path:?}: crc does not fit in 32 bits")))?;
        let foreign = reader.bool("foreign")?;
        reader.finish()?;

        // The codec decides which fields can be true. `opaque` is the one codec
        // this build does not hash, so its stored-payload digest must be absent;
        // every modelled entry records one. `raw` stores its logical bytes, so
        // the two digests and the two lengths must agree.
        match codec {
            Codec::Opaque => {
                if sha256_c.is_some() {
                    return Err(malformed(
                        CONTEXT,
                        format!("{path:?}: an opaque entry must not record sha256_c"),
                    ));
                }
            }
            Codec::Zstd | Codec::Raw => {
                if sha256_c.is_none() {
                    return Err(malformed(
                        CONTEXT,
                        format!("{path:?}: a {token} entry must record sha256_c"),
                    ));
                }
            }
        }
        if codec == Codec::Raw {
            if len != len_c {
                return Err(malformed(
                    CONTEXT,
                    format!("{path:?}: a raw entry must have len == len_c"),
                ));
            }
            if sha256_c.as_deref() != Some(sha256.as_str()) {
                return Err(malformed(
                    CONTEXT,
                    format!("{path:?}: a raw entry's sha256 and sha256_c must agree"),
                ));
            }
        }

        Ok(EntryRecord {
            path,
            codec,
            sha256,
            sha256_c,
            len,
            len_c,
            crc,
            foreign,
        })
    }
}
pub(crate) fn u32_field(reader: &mut Reader, field: &'static str) -> Result<u32, StoreError> {
    let raw = reader.u64(field)?;
    u32::try_from(raw).map_err(|_| {
        malformed(
            CONTEXT,
            format!("format.{field} {raw} does not fit in 32 bits"),
        )
    })
}
/// Every hash is exactly 64 lowercase hex digits.
pub(crate) fn check_hash(path: &str, field: &str, hash: &str) -> Result<(), StoreError> {
    let valid = hash.len() == 64
        && hash
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    if valid {
        Ok(())
    } else {
        Err(malformed(
            CONTEXT,
            format!("{path:?}: {field} is not 64 lowercase hex digits"),
        ))
    }
}
