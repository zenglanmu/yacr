#![allow(unused_imports, unused_macros)]
use super::*;

/// Ceiling on one snapshot, in bytes (512 MiB).
///
/// The snapshot is a full re-encode of the drawing, so its size tracks the
/// document, not the edit. 512 MiB is an order of magnitude above any fixture or
/// realistic drawing this build can encode, and it exists to stop one runaway
/// document from filling the app's private storage with recovery copies: a
/// snapshot that would exceed it is refused with an explicit error (the host then
/// reports that recovery is unavailable for that document) instead of silently
/// writing gigabytes.
pub const RECOVERY_MAX_BYTES: usize = 512 * 1024 * 1024;
/// The stable marker every refusal from this store starts with.
///
/// Stable code, not prose: the host turns it into a status line, and a test can
/// assert the reason without matching a sentence.
pub const RECOVERY_STORE_PREFIX: &str = "recovery.store";
/// Filesystem-backed [`Persistence`] over one private directory.
#[derive(Debug, Clone)]
pub struct FsRecoveryStore {
    dir: PathBuf,
}
impl FsRecoveryStore {
    /// A store rooted at `dir` (the directory itself, e.g. `filesDir/recovery`).
    ///
    /// Nothing is created here: a carrier that never writes a snapshot must not
    /// leave an empty directory behind, so the directory is created on the first
    /// [`Persistence::save_recovery`].
    pub fn new(dir: PathBuf) -> Arc<FsRecoveryStore> {
        Arc::new(FsRecoveryStore { dir })
    }

    /// The directory this store owns.
    pub fn directory(&self) -> &Path {
        &self.dir
    }

    /// The archive path for `key`. `key` is hex-only ([`RecoveryKey`]), so this
    /// can never name anything outside [`Self::directory`].
    fn bytes_path(&self, key: &RecoveryKey) -> PathBuf {
        self.dir.join(format!("{}.ymodel", key.as_str()))
    }

    /// The record path for `key`.
    fn record_path(&self, key: &RecoveryKey) -> PathBuf {
        self.dir.join(format!("{}.json", key.as_str()))
    }
}
impl Persistence for FsRecoveryStore {
    fn save_recovery(&self, record: &RecoveryRecord, bytes: &[u8]) -> CadResult<()> {
        // The record's own key is what names the files, and it is re-validated
        // here: a record built elsewhere must not be able to steer this store at
        // a path (`../`, `a/b`, a drive prefix) even though the host's own keys
        // are already hex.
        let key = RecoveryKey::from_hex(&record.key).ok_or_else(|| {
            CadError::InvalidInput(format!(
                "{RECOVERY_STORE_PREFIX}.invalid_key: {:?} is not a hex key",
                record.key
            ))
        })?;
        if bytes.len() > RECOVERY_MAX_BYTES {
            return Err(CadError::Unsupported(format!(
                "{RECOVERY_STORE_PREFIX}.too_large: {} bytes exceeds the {RECOVERY_MAX_BYTES}-byte limit",
                bytes.len()
            )));
        }
        std::fs::create_dir_all(&self.dir).map_err(|error| {
            CadError::Unsupported(format!(
                "{RECOVERY_STORE_PREFIX}.mkdir: {}: {error}",
                self.dir.display()
            ))
        })?;
        // Bytes first, record second (see the module doc): the pair can then only
        // under-claim, never over-claim, the revision it holds.
        crate::platform::atomic_replace(&self.bytes_path(&key), bytes)?;
        let text = encode_record(record);
        crate::platform::atomic_replace(&self.record_path(&key), text.as_bytes())
    }

    fn load_recovery(&self, key: &RecoveryKey) -> CadResult<Option<RecoverySnapshot>> {
        let record_path = self.record_path(key);
        let text = match std::fs::read_to_string(&record_path) {
            Ok(text) => text,
            // No record at all: there is nothing to recover (the record is the
            // index; orphan bytes without one are not a snapshot).
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => {
                return Err(CadError::Unsupported(format!(
                    "{RECOVERY_STORE_PREFIX}.record_unreadable: {}: {error}",
                    record_path.display()
                )))
            }
        };
        let record = decode_record(&text).map_err(|reason| {
            CadError::CorruptData(format!(
                "{RECOVERY_STORE_PREFIX}.record_invalid: {}: {reason}",
                record_path.display()
            ))
        })?;
        // A record whose key is not the key it was found under cannot describe
        // this document; refuse it rather than reading a neighbour's bytes.
        if record.key != key.as_str() {
            return Err(CadError::CorruptData(format!(
                "{RECOVERY_STORE_PREFIX}.record_key_mismatch: {:?} found under {:?}",
                record.key,
                key.as_str()
            )));
        }
        // A record *is* a claim that bytes exist: a missing/unreadable archive is
        // an error, not "nothing to recover" (the trait's contract).
        let bytes_path = self.bytes_path(key);
        let metadata = std::fs::metadata(&bytes_path).map_err(|error| {
            CadError::CorruptData(format!(
                "{RECOVERY_STORE_PREFIX}.bytes_missing: {}: {error}",
                bytes_path.display()
            ))
        })?;
        if metadata.len() > RECOVERY_MAX_BYTES as u64 {
            return Err(CadError::CorruptData(format!(
                "{RECOVERY_STORE_PREFIX}.bytes_too_large: {} is {} bytes",
                bytes_path.display(),
                metadata.len()
            )));
        }
        let bytes = std::fs::read(&bytes_path).map_err(|error| {
            CadError::CorruptData(format!(
                "{RECOVERY_STORE_PREFIX}.bytes_unreadable: {}: {error}",
                bytes_path.display()
            ))
        })?;
        Ok(Some(RecoverySnapshot { record, bytes }))
    }

    fn recovery_hint(&self, key: &RecoveryKey) -> Option<String> {
        // A `file://` URI, because this carrier's open funnel reaches the OS
        // through `ContentResolver`, which needs a scheme (`content:`,
        // `file:`, ...). A bare path would be parsed as an invalid URI and the
        // restore would fail. The file is app-private and the process reads it
        // with its own permission; the SAF picker cannot browse it, which is
        // exactly why restore goes through `HostCore::open_recovery` instead.
        let path = self.bytes_path(key);
        Some(format!("file://{}", path.display()))
    }

    fn discard_recovery(&self, key: &RecoveryKey) -> CadResult<()> {
        // Absent is success: the caller discards after a save and after an
        // explicit stale decision, and neither has written a snapshot every time.
        for path in [self.bytes_path(key), self.record_path(key)] {
            match std::fs::remove_file(&path) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(CadError::Unsupported(format!(
                        "{RECOVERY_STORE_PREFIX}.discard_failed: {}: {error}",
                        path.display()
                    )))
                }
            }
        }
        Ok(())
    }

    fn list_recovery(&self) -> CadResult<Vec<RecoveryRecord>> {
        let entries = match std::fs::read_dir(&self.dir) {
            Ok(entries) => entries,
            // Nothing was ever written here: there is nothing to list. (The
            // directory is created lazily by the first `save_recovery`.)
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            // A directory that exists but cannot be read is an error, never an
            // empty list: "there may be work that cannot be seen" is a different
            // fact from "nothing to recover".
            Err(error) => {
                return Err(CadError::Unsupported(format!(
                    "{RECOVERY_STORE_PREFIX}.list_unreadable: {}: {error}",
                    self.dir.display()
                )))
            }
        };
        let mut records = Vec::new();
        for entry in entries {
            let path = entry
                .map_err(|error| {
                    CadError::Unsupported(format!(
                        "{RECOVERY_STORE_PREFIX}.list_unreadable: {}: {error}",
                        self.dir.display()
                    ))
                })?
                .path();
            if path.extension().and_then(std::ffi::OsStr::to_str) != Some("json") {
                continue;
            }
            // One malformed/unreadable record file is skipped, not fatal: a
            // hostile or torn neighbour must not hide the *other* snapshots. It
            // is also not listed, because only a record this build can decode
            // names something openable.
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let Ok(record) = decode_record(&text) else {
                continue;
            };
            // The body must be the key the file is named under (the same rule
            // `load_recovery` enforces); a mismatched record describes another
            // document and is not offered.
            let Some(key) = RecoveryKey::from_hex(&record.key) else {
                continue;
            };
            if path.file_stem().and_then(std::ffi::OsStr::to_str) != Some(key.as_str()) {
                continue;
            }
            // A record without its archive is a click that cannot succeed, so it
            // is not an entry. (`load_recovery` treats the same pair as an error;
            // the list simply has nothing to offer.)
            if !self.bytes_path(&key).is_file() {
                continue;
            }
            records.push(record);
        }
        // Newest first, then by key so equal/absent timestamps are stable and the
        // order does not depend on the directory's iteration order.
        records.sort_by(|left, right| {
            right
                .saved_at_ms
                .cmp(&left.saved_at_ms)
                .then_with(|| left.key.cmp(&right.key))
        });
        Ok(records)
    }
}
/// Serialize a record as a strict JSON object.
///
/// Hand-mapped on purpose: `RecoveryRecord` is a trait type and carries no serde
/// derive, so the wire shape is written and read here, next to the store that
/// owns it.
pub(crate) fn encode_record(record: &RecoveryRecord) -> String {
    serde_json::json!({
        "key": record.key,
        "document_uuid": record.document_uuid,
        "revision": record.revision.0,
        "display_name": record.display_name,
        "saved_at_ms": record.saved_at_ms,
    })
    .to_string()
}
/// Parse [`encode_record`]'s output, refusing anything unexpected.
pub(crate) fn decode_record(text: &str) -> Result<RecoveryRecord, String> {
    let value: serde_json::Value = serde_json::from_str(text).map_err(|error| error.to_string())?;
    let object = value
        .as_object()
        .ok_or_else(|| "the record is not a JSON object".to_string())?;
    let key = object
        .get("key")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "the record has no string key".to_string())?
        .to_string();
    let revision = object
        .get("revision")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| "the record has no unsigned revision".to_string())?;
    let saved_at_ms = object
        .get("saved_at_ms")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(0);
    Ok(RecoveryRecord {
        key,
        document_uuid: optional_string(object.get("document_uuid"))?,
        revision: Revision(revision),
        display_name: optional_string(object.get("display_name"))?,
        saved_at_ms,
    })
}
/// A JSON field that is a string or null; any other type is malformed.
pub(crate) fn optional_string(value: Option<&serde_json::Value>) -> Result<Option<String>, String> {
    match value {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(serde_json::Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err("an optional text field is neither a string nor null".to_string()),
    }
}
