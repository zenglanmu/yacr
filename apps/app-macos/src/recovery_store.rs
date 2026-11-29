//! The macOS carrier's recovery-snapshot store (ADR-0037 D12).
//!
//! A copy of `apps/app-android/src-tauri/src/recovery_store.rs` (itself a copy of
//! `apps/app-linux/src/recovery_store.rs`) with two substitutions: this carrier's
//! `platform::atomic_replace` (the same temp-file + `sync_all` + `.bak`-capable
//! primitive its document save uses) instead of Android's SAF-era copy, and the
//! bare filesystem path hint Linux uses instead of a `file://` URI (Android needs
//! a scheme because its open funnel goes through `ContentResolver`; the macOS
//! funnel takes an absolute path). The two apps are separate binary crates with
//! no shared crate between them, and the shared `cad-*` layers must not own a
//! filesystem directory policy, so this is duplicated rather than shared.
//!
//! A recovery snapshot is an **ordinary `.ymodel`** written to a carrier-private
//! directory (`~/Library/Application Support/yacr/recovery`), never to the
//! document's own target: a failed snapshot can never damage the document, and
//! restore is the session's ordinary `open_recovery` path (no new command, no new
//! dialog).
//!
//! Layout, one pair of files per document key (`<sha256 hex>` of the opened
//! target, else of the document uuid — see `cad_host::HostCore::recovery_key`):
//!
//! ```text
//! <config>/recovery/<key>.ymodel   the archive bytes  (`~/Library/Application Support/yacr`)
//! <config>/recovery/<key>.json     the RecoveryRecord
//! ```
//!
//! The record is written **after** the bytes, and both through the crate's one
//! atomic replace. A crash between the two can only leave a record describing an
//! *older* revision than the bytes — the safe direction: the host compares
//! `record.revision` against the file's saved revision, so a torn pair is read as
//! "nothing newer to recover", never as "here is newer work than there is".
//!
//! The record is hand-mapped field by field onto `cad_platform::RecoveryRecord`
//! (no `Serialize`/`Deserialize` on the trait type); `serde_json` only provides
//! the strict lexical layer and rejects anything that is not a JSON object with
//! the expected field types.

#![allow(unused_imports, unused_macros)]
use std::path::{Path, PathBuf};
use std::sync::Arc;

use cad_domain::{CadError, CadResult, Revision};
use cad_platform::{Persistence, RecoveryKey, RecoveryRecord, RecoverySnapshot};

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    /// A fresh directory under the system temp dir (no `tempfile` dependency in
    /// this crate); removed again when the test ends.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> TempDir {
            static SEQUENCE: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "yacr-macos-recovery-{label}-{}-{}",
                std::process::id(),
                SEQUENCE.fetch_add(1, Ordering::Relaxed)
            ));
            let _ = std::fs::remove_dir_all(&path);
            TempDir(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn key() -> RecoveryKey {
        RecoveryKey::from_hex("0123456789abcdef").expect("hex key")
    }

    fn record(key: &RecoveryKey, revision: u64) -> RecoveryRecord {
        RecoveryRecord {
            key: key.as_str().to_string(),
            document_uuid: Some("doc-uuid-1".to_string()),
            revision: Revision(revision),
            display_name: Some("plan.ymodel".to_string()),
            saved_at_ms: 7,
        }
    }

    #[test]
    fn a_saved_snapshot_loads_back_byte_for_byte() {
        let temp = TempDir::new("roundtrip");
        let store = FsRecoveryStore::new(temp.0.join("recovery"));
        let key = key();
        let bytes = b"PK\x03\x04a real archive body".to_vec();

        store
            .save_recovery(&record(&key, 9), &bytes)
            .expect("the snapshot is written");
        let loaded = store
            .load_recovery(&key)
            .expect("readable")
            .expect("the snapshot exists");

        assert_eq!(loaded.bytes, bytes);
        assert_eq!(loaded.record, record(&key, 9));
        let expected_hint = store
            .directory()
            .join("0123456789abcdef.ymodel")
            .to_string_lossy()
            .into_owned();
        assert_eq!(
            store.recovery_hint(&key).as_deref(),
            Some(expected_hint.as_str()),
            "the hint is the absolute path the macOS open funnel takes"
        );
        // Both halves of the pair are on disk, under the key's own name.
        assert!(store.directory().join("0123456789abcdef.ymodel").is_file());
        assert!(store.directory().join("0123456789abcdef.json").is_file());
    }

    #[test]
    fn an_absent_record_is_none_but_a_missing_archive_is_an_error() {
        let temp = TempDir::new("missing");
        let store = FsRecoveryStore::new(temp.0.join("recovery"));
        let key = key();
        assert_eq!(
            store.load_recovery(&key).expect("absent is not an error"),
            None,
            "nothing was ever written"
        );

        store
            .save_recovery(&record(&key, 4), b"bytes")
            .expect("written");
        std::fs::remove_file(store.directory().join("0123456789abcdef.ymodel"))
            .expect("remove the bytes, keep the record");
        let error = store
            .load_recovery(&key)
            .expect_err("a record without bytes may hide work: it is an error");
        assert!(
            error.to_string().contains("recovery.store.bytes_missing"),
            "{error}"
        );
    }

    #[test]
    fn discard_removes_both_halves_and_absent_is_success() {
        let temp = TempDir::new("discard");
        let store = FsRecoveryStore::new(temp.0.join("recovery"));
        let key = key();
        store
            .save_recovery(&record(&key, 2), b"bytes")
            .expect("written");

        store.discard_recovery(&key).expect("discarded");
        assert!(!store.directory().join("0123456789abcdef.ymodel").exists());
        assert!(!store.directory().join("0123456789abcdef.json").exists());
        assert_eq!(store.load_recovery(&key).expect("still readable"), None);
        // Never written again: a second discard is still success.
        store
            .discard_recovery(&key)
            .expect("absent is success, not an error");
    }

    #[test]
    fn a_key_can_never_escape_the_recovery_directory() {
        let temp = TempDir::new("escape");
        let directory = temp.0.join("recovery");
        let store = FsRecoveryStore::new(directory.clone());
        let key = key();

        // A hostile record key is refused before any path is built.
        for hostile in ["../escape", "/etc/passwd", "a/b", "AB12", ""] {
            let mut hostile_record = record(&key, 1);
            hostile_record.key = hostile.to_string();
            let error = store
                .save_recovery(&hostile_record, b"bytes")
                .expect_err("a non-hex key must be refused");
            assert!(
                error.to_string().contains("recovery.store.invalid_key"),
                "{hostile:?}: {error}"
            );
        }
        // The same rule holds for the key type itself.
        for hostile in ["../escape", "a/b", "c:", "é"] {
            assert!(RecoveryKey::from_hex(hostile).is_none(), "{hostile:?}");
        }

        // A record file whose body claims another key is refused by the store,
        // even though it sits at a legitimate name.
        std::fs::create_dir_all(&directory).expect("dir");
        std::fs::write(
            directory.join("0123456789abcdef.json"),
            r#"{"key":"../escape","revision":3,"saved_at_ms":0}"#,
        )
        .expect("hostile record");
        std::fs::write(directory.join("0123456789abcdef.ymodel"), b"bytes").expect("bytes");
        let error = store
            .load_recovery(&key)
            .expect_err("a mismatched record must be refused");
        assert!(
            error
                .to_string()
                .contains("recovery.store.record_key_mismatch"),
            "{error}"
        );
        // Nothing was written outside the directory by any of the above.
        assert!(!temp.0.join("escape.ymodel").exists());
    }

    #[test]
    fn snapshots_are_listed_newest_first() {
        let temp = TempDir::new("list-order");
        let store = FsRecoveryStore::new(temp.0.join("recovery"));
        let older = RecoveryKey::from_hex("aaaa000000000001").expect("hex key");
        let newer = RecoveryKey::from_hex("bbbb000000000002").expect("hex key");
        let mut older_record = record(&older, 3);
        older_record.saved_at_ms = 1_000;
        let mut newer_record = record(&newer, 4);
        newer_record.saved_at_ms = 2_000;

        store
            .save_recovery(&older_record, b"older bytes")
            .expect("written");
        store
            .save_recovery(&newer_record, b"newer bytes")
            .expect("written");

        let listed = store.list_recovery().expect("the directory is readable");
        assert_eq!(
            listed,
            vec![newer_record, older_record],
            "newest saved_at_ms first"
        );
    }

    #[test]
    fn a_record_without_its_archive_is_not_listed() {
        let temp = TempDir::new("list-missing-bytes");
        let store = FsRecoveryStore::new(temp.0.join("recovery"));
        let key = key();
        store
            .save_recovery(&record(&key, 5), b"bytes")
            .expect("written");
        std::fs::remove_file(store.directory().join("0123456789abcdef.ymodel"))
            .expect("remove the bytes, keep the record");

        assert_eq!(
            store.list_recovery().expect("readable"),
            Vec::new(),
            "a snapshot that cannot be opened is not offered as a row"
        );
    }

    #[test]
    fn a_malformed_record_is_skipped_without_failing_the_list() {
        let temp = TempDir::new("list-malformed");
        let directory = temp.0.join("recovery");
        let store = FsRecoveryStore::new(directory.clone());
        let key = key();
        store
            .save_recovery(&record(&key, 6), b"bytes")
            .expect("written");
        // A torn/foreign record beside a good one must not hide it.
        std::fs::write(directory.join("deadbeef.json"), b"{ not json").expect("malformed record");

        let listed = store.list_recovery().expect("one bad record is not fatal");
        assert_eq!(listed, vec![record(&key, 6)], "only the decodable record");
    }

    #[test]
    fn a_snapshot_over_the_byte_ceiling_is_refused_explicitly() {
        let temp = TempDir::new("bounded");
        let directory = temp.0.join("recovery");
        let store = FsRecoveryStore::new(directory.clone());
        let key = key();
        // The ceiling itself is not allocated: the refusal happens before the
        // write, so asserting the constant and an over-limit length is enough.
        assert_eq!(RECOVERY_MAX_BYTES, 512 * 1024 * 1024);
        let oversized = vec![0_u8; RECOVERY_MAX_BYTES + 1];
        let error = store
            .save_recovery(&record(&key, 1), &oversized)
            .expect_err("refused");
        assert!(
            error.to_string().contains("recovery.store.too_large"),
            "{error}"
        );
        assert!(
            !directory.exists(),
            "a refused snapshot must not even create the directory"
        );
    }
}
mod recovery_max_bytes;
pub(crate) use recovery_max_bytes::{decode_record, encode_record, optional_string};
pub use recovery_max_bytes::{FsRecoveryStore, RECOVERY_MAX_BYTES, RECOVERY_STORE_PREFIX};
