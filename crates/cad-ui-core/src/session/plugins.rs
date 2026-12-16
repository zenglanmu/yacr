//! Plugin-manager wire model: the carrier-neutral half of install/enable/
//! uninstall/read-entry.
//!
//! # Phase 1 contract
//!
//! * **One active decoder at a time** (radio semantics). `tch` is the bundled
//!   built-in and is active when no policy file exists.
//! * **Persist now, apply next launch.** Every mutation writes the policy
//!   immediately, but this module never mutates the running session; the status
//!   frame reports `restartRequired = activeDecoder != sessionActiveDecoder`.
//! * **Carrier honesty.** Only `native-below` supports the plugin manager. On
//!   `dom-canvas` the status says `supported: false` with the stable
//!   [`PLUGIN_UNSUPPORTED_CARRIER_REASON`] in `diagnostics`, mutations answer
//!   `accepted: false` with the same reason, and the bundled `tch` stays
//!   always-on (unchanged behaviour).
//!
//! This file is pure: it has no filesystem, Tauri or GPU access. The durable
//! bytes live behind `cad_platform::plugins::PluginStore`; the commands that
//! combine the two live in `cad_desktop_shell::plugins`. The one canonical id
//! grammar is re-exported from the platform store so both layers cannot drift.
//!
//! The wire shapes below are the frontend contract **exactly** (camelCase):
//! `{supported, carrier, plugins, activeDecoder, sessionActiveDecoder,
//! restartRequired, diagnostics}`; rows carry
//! `{id, name, version, abi, source, enabled, sessionActive, status}`; mutation
//! results carry `{accepted, reason?, restartRequired, status}`.

#![allow(unused_imports, unused_macros)]
use serde::{Deserialize, Serialize};

pub use cad_platform::plugins::{
    is_safe_plugin_id, InstalledPluginRecord, PluginScan, MAX_PLUGIN_BYTES, MAX_PLUGIN_ID_BYTES,
    PLUGIN_ALREADY_INSTALLED_REASON, PLUGIN_ENTRY_FILE, PLUGIN_ENTRY_MISSING_REASON,
    PLUGIN_INVALID_BASE64_REASON, PLUGIN_INVALID_FILENAME_REASON, PLUGIN_INVALID_ID_REASON,
    PLUGIN_IO_REASON, PLUGIN_MANIFEST_INVALID_REASON, PLUGIN_MANIFEST_MISSING_REASON,
    PLUGIN_NOT_INSTALLED_REASON, PLUGIN_PAYLOAD_TOO_LARGE_REASON, PLUGIN_POLICY_INVALID_REASON,
    PLUGIN_READ_ENTRY_BUILTIN_REASON, PLUGIN_RESERVED_ID_REASON, PLUGIN_SCAN_FAILED_REASON,
    PLUGIN_STORE_UNAVAILABLE_REASON, PLUGIN_UNINSTALL_BUILTIN_REASON, PLUGIN_UNSAFE_PATH_REASON,
    PLUGIN_UNSUPPORTED_CARRIER_REASON,
};

use super::vendor::{decode_base64, encode_base64};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_metadata_comes_from_the_generated_manifest() {
        assert!(!bundled_plugins().is_empty());
        let ids: Vec<&str> = bundled_plugins()
            .iter()
            .map(|plugin| plugin.id.as_str())
            .collect();
        let tch = bundled_plugin("tch").expect("tch decoder in manifest");
        assert_eq!(tch.name, "Tianzheng TCH");
        assert_eq!(tch.version, "0.1.0");
        assert_eq!(tch.abi, 1);
        assert_eq!(tch.kind, BundledPluginKind::Decoder);
        assert_eq!(default_decoder_id(), Some("tch"));
        let row = tch.row(true, true);
        assert_eq!(row.source, PluginSource::Builtin);
        assert!(row.enabled && row.session_active);
        assert_eq!(row.status, PluginRowStatus::Ok);
        let ai = bundled_plugin("ai-agent").expect("ai-agent UI plugin in manifest");
        assert_eq!(ai.kind, BundledPluginKind::Ui);
        assert_eq!(ai.style.as_deref(), Some("ai-agent.css"));
        assert!(bundled_ui_plugins().any(|plugin| plugin.id == "ai-agent"));
        assert!(!bundled_decoders().any(|plugin| plugin.id == "ai-agent"));
        assert_eq!(ids.len(), bundled_plugins().len());
    }

    #[test]
    fn slug_derivation_is_deterministic_and_bounded() {
        assert_eq!(plugin_slug("demo.js").as_deref(), Some("demo"));
        assert_eq!(plugin_slug("Demo Tools.mjs").as_deref(), Some("demo-tools"));
        assert_eq!(plugin_slug("my_plugin.JS").as_deref(), Some("my_plugin"));
        assert_eq!(plugin_slug("a.b.c.js").as_deref(), Some("a-b-c"));
        assert_eq!(plugin_slug("---.js"), None);
        assert_eq!(plugin_slug("demo.txt"), None);
        assert_eq!(plugin_slug("demo"), None);
        assert_eq!(plugin_slug(".js"), None);
        let long = format!("{}.js", "x".repeat(MAX_PLUGIN_ID_BYTES + 20));
        assert_eq!(
            plugin_slug(&long).as_deref().map(str::len),
            Some(MAX_PLUGIN_ID_BYTES)
        );
    }

    #[test]
    fn install_filenames_are_basenames_with_a_js_extension() {
        assert_eq!(
            plugin_id_for_filename("My Tools.js").as_deref(),
            Ok("my-tools")
        );
        for filename in ["tch.js", "TCH.mjs"] {
            let error = plugin_id_for_filename(filename).expect_err("reserved");
            assert!(error.starts_with(PLUGIN_RESERVED_ID_REASON), "{error}");
        }
        for filename in ["", "..", "a/b.js", "a\\b.js", "demo.txt", "demo"] {
            let error = plugin_id_for_filename(filename).expect_err("invalid");
            assert!(
                error.starts_with(PLUGIN_INVALID_FILENAME_REASON),
                "{filename}: {error}"
            );
        }
    }

    #[test]
    fn id_validation_and_reservation_are_exact() {
        for id in ["a", "tch", "plugin_1-x", "0abc"] {
            assert!(is_valid_plugin_id(id), "{id}");
        }
        for id in ["", "_a", "-a", "A", "a/b", "..", "a b"] {
            assert!(!is_valid_plugin_id(id), "{id}");
        }
        assert!(is_reserved_plugin_id("tch"));
        assert!(is_reserved_plugin_id("ai-agent"));
        assert!(!is_reserved_plugin_id("tch2"));
    }

    #[test]
    fn policy_round_trips_with_explicit_null_and_rejects_wrong_version() {
        let default = PluginPolicy::builtin_default();
        assert_eq!(default.active_decoder.as_deref(), Some("tch"));
        assert_eq!(
            PluginPolicy::parse(&default.to_json().expect("json")),
            Ok(default)
        );

        let disabled = PluginPolicy {
            version: 1,
            active_decoder: None,
        };
        let json = disabled.to_json().expect("json");
        assert!(json.contains("\"activeDecoder\":null"), "{json}");
        assert_eq!(PluginPolicy::parse(&json), Ok(disabled));

        let error = PluginPolicy::parse(r#"{"version":2,"activeDecoder":null}"#)
            .expect_err("version mismatch");
        assert!(error.starts_with(PLUGIN_POLICY_INVALID_REASON), "{error}");
        let error = PluginPolicy::parse(r#"{"version":1}"#).expect_err("missing field");
        assert!(error.starts_with(PLUGIN_POLICY_INVALID_REASON), "{error}");
    }

    #[test]
    fn manifest_round_trips_with_the_frozen_wire_names() {
        let manifest = PluginManifest::synthesize(
            "demo",
            "Demo",
            "1.2.3",
            "Demo.js",
            "2026-11-05T10:00:00Z".to_string(),
        );
        let value = serde_json::to_value(&manifest).expect("value");
        assert_eq!(value["manifestVersion"], 1);
        assert_eq!(value["sourceFilename"], "Demo.js");
        assert_eq!(value["installedAt"], "2026-11-05T10:00:00Z");
        assert_eq!(value["entry"], "plugin.js");
        let json = manifest.to_json().expect("json");
        assert_eq!(PluginManifest::parse(&json), Ok(manifest));

        let mut invalid = PluginManifest::synthesize(
            "demo",
            "Demo",
            "1.2.3",
            "Demo.js",
            "2026-11-05T10:00:00Z".to_string(),
        );
        invalid.entry = "index.js".to_string();
        assert!(invalid
            .validate()
            .expect_err("entry mismatch")
            .starts_with(PLUGIN_MANIFEST_INVALID_REASON));
        invalid.entry = "plugin.js".to_string();
        invalid.abi = 2;
        assert!(invalid
            .validate()
            .expect_err("abi mismatch")
            .starts_with(PLUGIN_MANIFEST_INVALID_REASON));
    }

    #[test]
    fn installed_timestamps_are_utc_rfc3339() {
        assert_eq!(format_installed_at(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_installed_at(1_760_000_000), "2025-10-09T08:53:20Z");
    }

    #[test]
    fn status_restart_required_tracks_actual_and_session_active() {
        let plugins = vec![bundled_plugin("tch").unwrap().row(true, true)];
        let current = PluginStatusFrame::new(
            true,
            "native-below",
            Some("tch".into()),
            Some("tch".into()),
            plugins.clone(),
            Vec::new(),
        );
        assert!(!current.restart_required);

        let pending = PluginStatusFrame::new(
            true,
            "native-below",
            Some("demo".into()),
            Some("tch".into()),
            plugins,
            vec!["plugin.manifest_invalid: demo".into()],
        );
        assert!(pending.restart_required);

        let value = serde_json::to_value(&pending).expect("value");
        assert_eq!(value["activeDecoder"], "demo");
        assert_eq!(value["sessionActiveDecoder"], "tch");
        assert_eq!(value["restartRequired"], true);
        assert_eq!(value["supported"], true);
        assert!(value.get("reason").is_none());
        assert!(value.get("rows").is_none());
        assert_eq!(value["plugins"][0]["source"], "builtin");
        assert_eq!(value["plugins"][0]["status"], "ok");
        assert!(value["plugins"][0].get("builtin").is_none());
        assert!(value["plugins"][0].get("active").is_none());
    }

    #[test]
    fn supported_frame_lists_the_bundled_ui_plugin_outside_the_decoder_list() {
        let frame = PluginStatusFrame::new(
            true,
            "native-below",
            Some(default_decoder_id().unwrap().into()),
            Some(default_decoder_id().unwrap().into()),
            vec![bundled_plugin("tch").unwrap().row(true, true)],
            Vec::new(),
        );
        assert_eq!(frame.plugins.len(), 1, "ui plugin is not a decoder row");
        assert_eq!(frame.ui_plugins.len(), 1);
        let ui = &frame.ui_plugins[0];
        assert_eq!(ui.id, "ai-agent");
        assert_eq!(ui.name, "AI Agent");
        assert_eq!(ui.source, PluginSource::Builtin);
        assert!(ui.enabled && ui.session_active);
        assert_eq!(ui.status, PluginRowStatus::Ok);
        let value = serde_json::to_value(&frame).expect("value");
        assert_eq!(value["uiPlugins"][0]["id"], "ai-agent");
        assert!(value.get("plugins").is_some());
        let unsupported = PluginStatusFrame::unsupported();
        assert!(unsupported.ui_plugins.is_empty());
        let unsupported_value = serde_json::to_value(&unsupported).expect("value");
        assert!(unsupported_value.get("uiPlugins").is_none());
    }

    #[test]
    fn unsupported_frame_keeps_the_builtin_always_on() {
        let frame = PluginStatusFrame::unsupported();
        assert!(!frame.supported);
        assert_eq!(frame.carrier, "dom-canvas");
        assert_eq!(frame.diagnostics, vec![PLUGIN_UNSUPPORTED_CARRIER_REASON]);
        assert_eq!(frame.active_decoder.as_deref(), Some("tch"));
        assert_eq!(frame.session_active_decoder.as_deref(), Some("tch"));
        assert!(!frame.restart_required);
        assert_eq!(frame.plugins.len(), 1);
        assert_eq!(frame.plugins[0].source, PluginSource::Builtin);
        assert!(frame.plugins[0].enabled && frame.plugins[0].session_active);
    }

    #[test]
    fn mutation_result_matches_the_frontend_shape() {
        let status = PluginStatusFrame::unsupported();
        let refused =
            PluginMutationResult::refused(PLUGIN_UNSUPPORTED_CARRIER_REASON, status.clone());
        let value = serde_json::to_value(&refused).expect("value");
        assert_eq!(value["accepted"], false);
        assert_eq!(value["reason"], PLUGIN_UNSUPPORTED_CARRIER_REASON);
        assert_eq!(value["restartRequired"], false);
        assert!(value["status"].is_object());
        assert!(value.get("ok").is_none());

        let persisted = PluginMutationResult::persisted(status);
        let value = serde_json::to_value(&persisted).expect("value");
        assert_eq!(value["accepted"], true);
        assert!(value.get("reason").is_none());
    }

    #[test]
    fn payload_decode_enforces_base64_and_the_size_limit() {
        let bytes = b"export function decode(buffer) { return buffer; }";
        assert_eq!(
            decode_plugin_payload(&encode_plugin_entry(bytes)).expect("decodes"),
            bytes
        );
        assert!(decode_plugin_payload("!!!!")
            .expect_err("invalid base64")
            .starts_with(PLUGIN_INVALID_BASE64_REASON));
        let oversized = "A".repeat(MAX_PLUGIN_BYTES.div_ceil(3) * 4 + 8);
        assert!(decode_plugin_payload(&oversized)
            .expect_err("too large")
            .starts_with(PLUGIN_PAYLOAD_TOO_LARGE_REASON));
        let frame = PluginEntryFrame::new(bytes);
        assert_eq!(frame.entry, PLUGIN_ENTRY_FILE);
        assert_eq!(decode_base64(&frame.payload).expect("round trip"), bytes);
    }
}
mod bundled;
pub(crate) mod new;
mod plugin_policy_version;
pub use bundled::{
    bundled_decoders, bundled_plugin, bundled_plugins, bundled_ui_plugins, default_decoder_id,
    is_bundled_decoder, is_bundled_plugin, is_reserved_plugin_id, BundledPlugin, BundledPluginKind,
};
pub use new::{PluginEntryFrame, PluginMutationResult};
pub(crate) use plugin_policy_version::civil_from_days;
pub use plugin_policy_version::{
    decode_plugin_payload, encode_plugin_entry, format_installed_at, is_valid_plugin_id,
    plugin_id_for_filename, plugin_slug, PluginManifest, PluginPolicy, PluginRow, PluginRowStatus,
    PluginSource, PluginStatusFrame, PLUGIN_ABI_VERSION, PLUGIN_ENTRY, PLUGIN_MANIFEST_VERSION,
    PLUGIN_POLICY_VERSION,
};
