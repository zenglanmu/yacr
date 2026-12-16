//! Plugin storage contract and the filesystem implementation.
//!
//! Phase 1 has **no hot reload and no live unload**: a plugin is installed,
//! enabled/disabled or removed on disk, and the change takes effect on the next
//! application launch. This module only owns the durable bytes:
//!
//! * `<config-dir>/plugins/<id>/plugin.js` — the decoder bundle;
//! * `<config-dir>/plugins/<id>/manifest.json` — the synthesized manifest;
//! * `<config-dir>/plugins.json` — the one active decoder (`activeDecoder`).
//!
//! The wire model (policy/manifest types, validation, status frames) lives in
//! `cad_ui_core::session::plugins`, which sits above this crate. To avoid a
//! dependency cycle this trait deliberately transports **raw JSON text** and
//! **raw entry bytes**: parsing/validation belongs to the shared UI layer, while
//! path safety stays here because it is the layer that touches the filesystem.
//!
//! Every refusal is a stable reason. A missing directory is not an error
//! ([`PluginStore::scan`] reports it as an empty list); an unreadable one is a
//! diagnostic, never a silent empty success. Symlinked plugin directories or
//! entry files are refused instead of followed.

#![allow(unused_imports, unused_macros)]
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(test)]
mod tests {
    use super::*;

    struct TempTree {
        root: PathBuf,
    }

    impl TempTree {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!(
                "yacr-plugin-store-{}-{}-{name}",
                std::process::id(),
                TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed)
            ));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root).expect("create temp root");
            Self { root }
        }
    }

    impl Drop for TempTree {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    fn store(tree: &TempTree) -> FsPluginStore {
        FsPluginStore::new(tree.root.join(PLUGIN_DIRECTORY))
    }

    #[test]
    fn safe_id_grammar_is_exact() {
        assert!(is_safe_plugin_id("tch"));
        assert!(is_safe_plugin_id("a"));
        assert!(is_safe_plugin_id("plugin_1-x"));
        assert!(!is_safe_plugin_id(""));
        assert!(!is_safe_plugin_id("_plugin"));
        assert!(!is_safe_plugin_id("-plugin"));
        assert!(!is_safe_plugin_id("Plugin"));
        assert!(!is_safe_plugin_id("plugin/evil"));
        assert!(!is_safe_plugin_id(".."));
        assert!(!is_safe_plugin_id(&"a".repeat(MAX_PLUGIN_ID_BYTES + 1)));
    }

    #[test]
    fn write_scan_read_remove_round_trip_is_atomic() {
        let tree = TempTree::new("roundtrip");
        let store = store(&tree);
        store
            .write_plugin("demo", r#"{"id":"demo"}"#, b"export const x = 1;")
            .expect("writes plugin");
        // The temp directory never survives a successful rename.
        let names: Vec<String> = fs::read_dir(tree.root.join(PLUGIN_DIRECTORY))
            .expect("root")
            .map(|entry| {
                entry
                    .expect("entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        assert_eq!(names, vec!["demo".to_string()]);

        let scan = store.scan();
        assert_eq!(scan.plugins.len(), 1);
        assert_eq!(scan.plugins[0].id, "demo");
        assert_eq!(
            scan.plugins[0].manifest.as_deref(),
            Some(r#"{"id":"demo"}"#)
        );
        assert!(scan.diagnostics.is_empty(), "{:?}", scan.diagnostics);
        assert_eq!(
            store.read_entry("demo").expect("entry"),
            b"export const x = 1;"
        );

        // A second write cannot replace an existing install.
        let duplicate = store
            .write_plugin("demo", "{}", b"x")
            .expect_err("duplicate must refuse");
        assert!(duplicate.starts_with(PLUGIN_ALREADY_INSTALLED_REASON));

        store.remove_plugin("demo").expect("removes");
        assert!(store.scan().plugins.is_empty());
        assert!(store
            .remove_plugin("demo")
            .expect_err("second remove refuses")
            .starts_with(PLUGIN_NOT_INSTALLED_REASON));
    }

    #[test]
    fn ids_are_contained_and_traversal_is_refused() {
        let tree = TempTree::new("containment");
        let store = store(&tree);
        for id in ["../escape", "a/b", "..", "", "TCH"] {
            let error = store.write_plugin(id, "{}", b"x").expect_err("refuses");
            assert!(
                error.starts_with(PLUGIN_INVALID_ID_REASON) || error.starts_with(PLUGIN_IO_REASON),
                "{id}: {error}"
            );
            assert!(!tree.root.join("escape").exists());
        }
        assert!(store
            .read_entry("../escape")
            .expect_err("refuses")
            .starts_with(PLUGIN_INVALID_ID_REASON));
        assert!(store
            .remove_plugin("../escape")
            .expect_err("refuses")
            .starts_with(PLUGIN_INVALID_ID_REASON));
    }

    #[test]
    fn policy_round_trips_and_absent_is_not_an_error() {
        let tree = TempTree::new("policy");
        let store = store(&tree);
        assert_eq!(store.load_policy().expect("absent"), None);
        store
            .save_policy(r#"{"version":1,"activeDecoder":"tch"}"#)
            .expect("persists");
        assert_eq!(
            store.load_policy().expect("reads"),
            Some(r#"{"version":1,"activeDecoder":"tch"}"#.to_string())
        );
        assert!(store.policy_path().ends_with(PLUGIN_POLICY_FILE));
    }

    #[test]
    fn oversized_entry_is_refused_on_read_and_write() {
        let tree = TempTree::new("oversized");
        let store = store(&tree);
        let oversized = vec![0u8; MAX_PLUGIN_BYTES + 1];
        assert!(store
            .write_plugin("big", "{}", &oversized)
            .expect_err("write refuses")
            .starts_with(PLUGIN_PAYLOAD_TOO_LARGE_REASON));

        store.write_plugin("small", "{}", b"tiny").expect("writes");
        let path = tree
            .root
            .join(PLUGIN_DIRECTORY)
            .join("small")
            .join(PLUGIN_ENTRY_FILE);
        fs::write(&path, &oversized).expect("replace entry");
        assert!(store
            .read_entry("small")
            .expect_err("read refuses")
            .starts_with(PLUGIN_PAYLOAD_TOO_LARGE_REASON));
    }

    #[test]
    fn plugin_config_round_trips_and_config_only_dirs_are_not_plugins() {
        let tree = TempTree::new("config");
        let store = store(&tree);
        assert_eq!(store.read_config("ai-agent").expect("absent"), None);
        let content = r#"{"version":1,"model":{"providerId":"p"}}"#;
        store
            .write_config("ai-agent", content)
            .expect("writes config");
        assert_eq!(
            store.read_config("ai-agent").expect("reads").as_deref(),
            Some(content)
        );
        let config = tree
            .root
            .join(PLUGIN_DIRECTORY)
            .join("ai-agent")
            .join(PLUGIN_CONFIG_FILE);
        assert_eq!(
            fs::read_to_string(&config).expect("config"),
            content.to_string()
        );
        assert!(
            store.scan().plugins.is_empty(),
            "config-only directory must not be listed as an installed plugin"
        );
        assert!(store.scan().diagnostics.is_empty());

        store
            .write_config("ai-agent", &"x".repeat(MAX_PLUGIN_CONFIG_BYTES + 1))
            .expect_err("oversized config refuses");
        store
            .write_config("../escape", "{}")
            .expect_err("invalid id refuses");
    }

    #[test]
    fn non_persistent_store_refuses_without_pretending() {
        let store = NonPersistentPluginStore;
        assert!(store
            .save_policy("{}")
            .expect_err("refuses")
            .starts_with("unsupported-runtime:"));
        assert!(store
            .write_plugin("demo", "{}", b"x")
            .expect_err("refuses")
            .starts_with("unsupported-runtime:"));
        let scan = store.scan();
        assert!(scan.plugins.is_empty());
        assert_eq!(scan.diagnostics, vec![PLUGIN_STORE_UNAVAILABLE_REASON]);
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_plugin_entries_and_directories_are_refused() {
        use std::os::unix::fs::symlink;

        let tree = TempTree::new("symlink");
        let store = store(&tree);
        let root = tree.root.join(PLUGIN_DIRECTORY);
        fs::create_dir_all(&root).expect("root");

        // A symlinked plugin directory pointing outside the root is reported and
        // never followed.
        let outside = tree.root.join("outside");
        fs::create_dir_all(&outside).expect("outside");
        fs::write(outside.join(PLUGIN_ENTRY_FILE), b"outside").expect("outside entry");
        fs::write(outside.join(PLUGIN_MANIFEST_FILE), "{}").expect("outside manifest");
        symlink(&outside, root.join("linked")).expect("symlink dir");

        let scan = store.scan();
        assert!(scan.plugins.is_empty());
        assert!(
            scan.diagnostics
                .iter()
                .any(|line| line.starts_with(PLUGIN_UNSAFE_PATH_REASON)),
            "{:?}",
            scan.diagnostics
        );
        assert!(store
            .read_entry("linked")
            .expect_err("refuses symlink dir")
            .starts_with(PLUGIN_UNSAFE_PATH_REASON));
        assert!(store
            .remove_plugin("linked")
            .expect_err("refuses symlink dir")
            .starts_with(PLUGIN_UNSAFE_PATH_REASON));
        assert!(outside.exists(), "the symlink target must survive");

        // A real directory with a symlinked `plugin.js` is refused too.
        store.write_plugin("real", "{}", b"real").expect("writes");
        let entry = root.join("real").join(PLUGIN_ENTRY_FILE);
        fs::remove_file(&entry).expect("remove entry");
        symlink(outside.join(PLUGIN_ENTRY_FILE), &entry).expect("symlink entry");
        assert!(store
            .read_entry("real")
            .expect_err("refuses symlink entry")
            .starts_with(PLUGIN_UNSAFE_PATH_REASON));
    }
}
mod atomic_write;
mod max_plugin_bytes;
pub(crate) use atomic_write::{atomic_write, atomic_write_private};
pub(crate) use max_plugin_bytes::{io_reason, TEMP_SEQUENCE};
pub use max_plugin_bytes::{
    is_safe_plugin_id, FsPluginStore, InstalledPluginRecord, NonPersistentPluginStore, PluginScan,
    PluginStore, MAX_PLUGIN_BYTES, MAX_PLUGIN_CONFIG_BYTES, MAX_PLUGIN_ID_BYTES,
    PLUGIN_ALREADY_INSTALLED_REASON, PLUGIN_CONFIG_FILE, PLUGIN_CONFIG_TOO_LARGE_REASON,
    PLUGIN_DIRECTORY, PLUGIN_ENTRY_FILE, PLUGIN_ENTRY_MISSING_REASON, PLUGIN_INVALID_BASE64_REASON,
    PLUGIN_INVALID_FILENAME_REASON, PLUGIN_INVALID_ID_REASON, PLUGIN_IO_REASON,
    PLUGIN_MANIFEST_FILE, PLUGIN_MANIFEST_INVALID_REASON, PLUGIN_MANIFEST_MISSING_REASON,
    PLUGIN_NOT_INSTALLED_REASON, PLUGIN_PAYLOAD_TOO_LARGE_REASON, PLUGIN_POLICY_FILE,
    PLUGIN_POLICY_INVALID_REASON, PLUGIN_READ_ENTRY_BUILTIN_REASON, PLUGIN_RESERVED_ID_REASON,
    PLUGIN_SCAN_FAILED_REASON, PLUGIN_STORE_UNAVAILABLE_REASON, PLUGIN_UNINSTALL_BUILTIN_REASON,
    PLUGIN_UNSAFE_PATH_REASON, PLUGIN_UNSUPPORTED_CARRIER_REASON,
};
