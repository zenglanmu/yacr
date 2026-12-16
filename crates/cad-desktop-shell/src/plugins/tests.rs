//! Contract tests for the plugin manager commands.
//!
//! They drive the same `*_impl` bodies the IPC path runs against a real
//! `FsPluginStore` in a temp tree, including the `dom-canvas` refusal shape.

use super::*;
use cad_platform::plugins::FsPluginStore;
use cad_ui_core::session::plugins::{PluginRowStatus, PluginSource};
use std::sync::atomic::{AtomicU64, Ordering};

struct TempTree {
    root: std::path::PathBuf,
}

impl TempTree {
    fn new(name: &str) -> Self {
        static SEQUENCE: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "yacr-plugin-cmd-{}-{}-{name}",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("create temp root");
        Self { root }
    }
}

impl Drop for TempTree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn shared_with_plugins(name: &str) -> (TempTree, Arc<Mutex<Shared>>, Arc<FsPluginStore>) {
    let tree = TempTree::new(name);
    let store = Arc::new(FsPluginStore::new(tree.root.join("plugins")));
    let shared = Arc::new(Mutex::new(Shared::new(
        cad_ui_core::launch::LaunchOptions::default(),
    )));
    configure_startup(&shared, Some(store.clone()), true);
    (tree, shared, store)
}

fn frame(shared: &Arc<Mutex<Shared>>) -> PluginStatusFrame {
    cad_plugin_status_impl(shared)
}

fn install(shared: &Arc<Mutex<Shared>>, filename: &str, source: &[u8]) -> PluginMutationResult {
    cad_plugin_install_impl(
        shared,
        filename.to_string(),
        cad_ui_core::session::plugins::encode_plugin_entry(source),
        Some(PluginMetaArgs {
            id: None,
            name: Some("Demo".to_string()),
            version: Some("1.2.3".to_string()),
        }),
    )
}

#[test]
fn install_status_read_uninstall_round_trip() {
    let (tree, shared, _store) = shared_with_plugins("roundtrip");
    let first = frame(&shared);
    assert!(first.supported);
    assert_eq!(first.carrier, "native-below");
    assert_eq!(first.active_decoder.as_deref(), Some("tch"));
    assert_eq!(first.session_active_decoder.as_deref(), Some("tch"));
    assert!(!first.restart_required);
    assert_eq!(first.plugins.len(), 1);
    assert_eq!(first.plugins[0].source, PluginSource::Builtin);

    let source = b"export const abiVersion = 1;";
    let installed = install(&shared, "Demo Tools.js", source);
    assert!(installed.accepted, "{:?}", installed.reason);
    assert_eq!(
        installed.status.active_decoder.as_deref(),
        Some("demo-tools")
    );
    assert_eq!(
        installed.status.session_active_decoder.as_deref(),
        Some("tch")
    );
    assert!(installed.restart_required);
    assert_eq!(installed.status.plugins.len(), 2);
    let row = &installed.status.plugins[1];
    assert_eq!(row.id, "demo-tools");
    assert_eq!(row.source, PluginSource::User);
    assert!(row.enabled);
    assert!(!row.session_active);
    assert_eq!(row.status, PluginRowStatus::Ok);
    assert_eq!(row.version, "1.2.3");

    // Persisted immediately, applied only next launch.
    assert!(tree.root.join("plugins.json").exists());
    let persisted = cad_plugin_status_impl(&shared);
    assert_eq!(persisted.active_decoder.as_deref(), Some("demo-tools"));
    assert!(persisted.restart_required);

    let entry = cad_plugin_read_entry_impl(&shared, "demo-tools".to_string()).expect("entry");
    assert_eq!(entry.entry, "plugin.js");
    assert_eq!(
        cad_ui_core::session::plugins::decode_plugin_payload(&entry.payload).expect("base64"),
        source
    );

    let removed = cad_plugin_uninstall_impl(&shared, "demo-tools".to_string());
    assert!(removed.accepted);
    assert_eq!(removed.status.active_decoder, None);
    assert_eq!(removed.status.plugins.len(), 1);
    assert!(!tree.root.join("plugins/demo-tools").exists());
}

#[test]
fn install_uses_the_module_id_and_refuses_reserved_or_taken_ids() {
    let (_tree, shared, _store) = shared_with_plugins("meta-id");
    let source = b"export const abiVersion = 1;";
    let payload = cad_ui_core::session::plugins::encode_plugin_entry(source);

    let installed = cad_plugin_install_impl(
        &shared,
        "index.js".to_string(),
        payload.clone(),
        Some(PluginMetaArgs {
            id: Some("demo".to_string()),
            name: None,
            version: None,
        }),
    );
    assert!(installed.accepted, "{:?}", installed.reason);
    assert_eq!(installed.status.active_decoder.as_deref(), Some("demo"));
    assert!(installed.status.plugins.iter().any(|row| row.id == "demo"));

    let again = cad_plugin_install_impl(
        &shared,
        "other.js".to_string(),
        payload.clone(),
        Some(PluginMetaArgs {
            id: Some("demo".to_string()),
            name: None,
            version: None,
        }),
    );
    assert!(!again.accepted);
    assert!(again
        .reason
        .as_deref()
        .unwrap_or("")
        .contains("plugin.already_installed"));

    let reserved = cad_plugin_install_impl(
        &shared,
        "tch.js".to_string(),
        payload,
        Some(PluginMetaArgs {
            id: Some("tch".to_string()),
            name: None,
            version: None,
        }),
    );
    assert!(!reserved.accepted);
    assert!(reserved
        .reason
        .as_deref()
        .unwrap_or("")
        .contains("plugin.reserved_id"));
}

#[test]
fn enable_and_disable_persist_radio_selection() {
    let (_tree, shared, _store) = shared_with_plugins("enable");
    assert!(install(&shared, "demo.js", b"demo").accepted);

    let disabled = cad_plugin_enable_impl(&shared, "demo".to_string(), false);
    assert!(disabled.accepted);
    assert_eq!(disabled.status.active_decoder, None);
    assert!(disabled.restart_required);

    let enabled = cad_plugin_enable_impl(&shared, "demo".to_string(), true);
    assert!(enabled.accepted);
    assert_eq!(enabled.status.active_decoder.as_deref(), Some("demo"));

    // Disabling a non-active decoder leaves the radio selection alone.
    assert!(install(&shared, "other.js", b"other").accepted);
    let noop = cad_plugin_enable_impl(&shared, "demo".to_string(), false);
    assert!(noop.accepted);
    assert_eq!(noop.status.active_decoder.as_deref(), Some("other"));

    let builtin = cad_plugin_enable_impl(&shared, "tch".to_string(), true);
    assert!(builtin.accepted);
    assert_eq!(builtin.status.active_decoder.as_deref(), Some("tch"));
    let all_off = cad_plugin_enable_impl(&shared, "tch".to_string(), false);
    assert!(all_off.accepted);
    assert_eq!(all_off.status.active_decoder, None);
}

#[test]
fn builtin_and_invalid_install_refusals_are_wire_results() {
    let (_tree, shared, _store) = shared_with_plugins("refusals");

    let reserved = install(&shared, "tch.js", b"x");
    assert!(!reserved.accepted);
    assert!(reserved
        .reason
        .as_deref()
        .unwrap_or_default()
        .starts_with(cad_platform::plugins::PLUGIN_RESERVED_ID_REASON));

    let wrong_extension = install(&shared, "demo.txt", b"x");
    assert!(!wrong_extension.accepted);
    assert!(wrong_extension.reason.is_some());

    let read_builtin =
        cad_plugin_read_entry_impl(&shared, "tch".to_string()).expect_err("builtin refuses");
    assert_eq!(read_builtin, PLUGIN_READ_ENTRY_BUILTIN_REASON);

    let uninstall_builtin = cad_plugin_uninstall_impl(&shared, "tch".to_string());
    assert!(!uninstall_builtin.accepted);
    assert_eq!(
        uninstall_builtin.reason.as_deref(),
        Some(PLUGIN_UNINSTALL_BUILTIN_REASON)
    );

    let unknown = cad_plugin_uninstall_impl(&shared, "missing".to_string());
    assert!(!unknown.accepted);
    assert!(unknown
        .reason
        .as_deref()
        .unwrap_or_default()
        .starts_with(PLUGIN_NOT_INSTALLED_REASON));
}

#[test]
fn dom_canvas_reports_unsupported_and_mutations_refuse() {
    let tree = TempTree::new("domcanvas");
    let store = Arc::new(FsPluginStore::new(tree.root.join("plugins")));
    let shared = Arc::new(Mutex::new(Shared::new(
        cad_ui_core::launch::LaunchOptions::default(),
    )));
    configure_startup(&shared, Some(store), false);

    let status = frame(&shared);
    assert!(!status.supported);
    assert_eq!(status.carrier, "dom-canvas");
    assert_eq!(
        status.diagnostics,
        vec![PLUGIN_UNSUPPORTED_CARRIER_REASON.to_string()]
    );
    assert_eq!(status.active_decoder.as_deref(), Some("tch"));
    assert_eq!(status.plugins.len(), 1);
    assert_eq!(status.plugins[0].source, PluginSource::Builtin);

    let install = install(&shared, "demo.js", b"x");
    assert!(!install.accepted);
    assert_eq!(
        install.reason.as_deref(),
        Some(PLUGIN_UNSUPPORTED_CARRIER_REASON)
    );
    assert!(!install.status.supported);
    let enable = cad_plugin_enable_impl(&shared, "tch".to_string(), false);
    assert!(!enable.accepted);
    assert_eq!(
        enable.reason.as_deref(),
        Some(PLUGIN_UNSUPPORTED_CARRIER_REASON)
    );
    let uninstall = cad_plugin_uninstall_impl(&shared, "demo".to_string());
    assert!(!uninstall.accepted);
    assert_eq!(
        uninstall.reason.as_deref(),
        Some(PLUGIN_UNSUPPORTED_CARRIER_REASON)
    );
    assert!(cad_plugin_read_entry_impl(&shared, "demo".to_string()).is_err());
}

#[test]
fn restart_required_clears_only_when_the_launch_matches_the_policy() {
    let (_tree, shared, _store) = shared_with_plugins("restart");
    assert!(install(&shared, "demo.js", b"demo").accepted);
    assert!(frame(&shared).restart_required);
    // A new launch reads the same policy: now the configured and session
    // decoders agree.
    let policy = _store.load_policy().expect("policy").expect("exists");
    assert!(policy.contains("\"activeDecoder\":\"demo\""));
    let mut state = lock(&shared);
    state.plugins_session_active = Some("demo".to_string());
    drop(state);
    assert!(!frame(&shared).restart_required);
}

#[test]
fn only_the_seven_names_are_plugin_commands() {
    for command in [
        CAD_PLUGIN_STATUS_COMMAND,
        CAD_PLUGIN_INSTALL_COMMAND,
        CAD_PLUGIN_ENABLE_COMMAND,
        CAD_PLUGIN_UNINSTALL_COMMAND,
        CAD_PLUGIN_READ_ENTRY_COMMAND,
        CAD_PLUGIN_CONFIG_READ_COMMAND,
        CAD_PLUGIN_CONFIG_WRITE_COMMAND,
    ] {
        assert!(is_plugin_command(command));
    }
    for command in ["cad_vendor_apply", "cad_status", "", "cad_plugin"] {
        assert!(!is_plugin_command(command));
    }
}

#[test]
fn plugin_config_round_trips_and_stays_out_of_the_plugin_scan() {
    let (tree, shared, _store) = shared_with_plugins("config");
    let id = "ai-agent".to_string();
    let missing = cad_plugin_config_read_impl(&shared, id.clone()).expect("absent config");
    assert_eq!(missing.content, None);

    let content = r#"{"version":1,"model":{"model":"demo"}}"#;
    let saved =
        cad_plugin_config_write_impl(&shared, id.clone(), content.to_string()).expect("writes");
    assert_eq!(saved.bytes, content.len());
    let path = tree.root.join("plugins/ai-agent/config.json");
    assert!(
        path.is_file(),
        "config file lives under the plugin directory"
    );
    assert_eq!(
        cad_plugin_config_read_impl(&shared, id.clone())
            .expect("reads")
            .content
            .as_deref(),
        Some(content)
    );
    // A config-only directory is not an installed decoder, so the plugin manager
    // list stays the builtin `tch` row rather than showing a broken `ai-agent`.
    let status = frame(&shared);
    assert_eq!(status.plugins.len(), 1);
    assert_eq!(status.plugins[0].id, "tch");

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path)
            .expect("metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "plugin config may hold credentials");
    }

    let invalid = cad_plugin_config_read_impl(&shared, "../escape".to_string())
        .expect_err("invalid id refuses");
    assert!(invalid.starts_with(PLUGIN_INVALID_ID_REASON), "{invalid}");
    let too_large = cad_plugin_config_write_impl(
        &shared,
        "ai-agent".to_string(),
        "x".repeat(cad_platform::plugins::MAX_PLUGIN_CONFIG_BYTES + 1),
    )
    .expect_err("oversized refuses");
    assert_eq!(
        too_large,
        cad_platform::plugins::PLUGIN_CONFIG_TOO_LARGE_REASON
    );
}

#[test]
fn plugin_config_refuses_on_dom_canvas_and_without_a_store() {
    let tree = TempTree::new("config-domcanvas");
    let store = Arc::new(FsPluginStore::new(tree.root.join("plugins")));
    let shared = Arc::new(Mutex::new(Shared::new(
        cad_ui_core::launch::LaunchOptions::default(),
    )));
    configure_startup(&shared, Some(store), false);
    assert_eq!(
        cad_plugin_config_read_impl(&shared, "ai-agent".to_string()).expect_err("refuses"),
        PLUGIN_UNSUPPORTED_CARRIER_REASON
    );
    assert_eq!(
        cad_plugin_config_write_impl(&shared, "ai-agent".to_string(), "{}".to_string())
            .expect_err("refuses"),
        PLUGIN_UNSUPPORTED_CARRIER_REASON
    );

    let no_store = Arc::new(Mutex::new(Shared::new(
        cad_ui_core::launch::LaunchOptions::default(),
    )));
    configure_startup(&no_store, None, true);
    assert_eq!(
        cad_plugin_config_read_impl(&no_store, "ai-agent".to_string()).expect_err("refuses"),
        PLUGIN_STORE_UNAVAILABLE_REASON
    );
}
