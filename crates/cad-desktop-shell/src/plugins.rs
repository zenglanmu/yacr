//! Plugin manager commands for every **native** Tauri carrier.
//!
//! The carrier-neutral wire model and validation live in
//! [`cad_ui_core::session::plugins`]; the durable bytes live behind
//! [`cad_platform::plugins::PluginStore`]. This module owns only the
//! `#[tauri::command]` wrappers, the startup gating and the composed registration
//! list.
//!
//! # Phase 1 semantics
//!
//! * One active decoder (radio). `tch` is active when no policy file exists.
//! * Every mutation persists immediately; the running session is never mutated,
//!   so `restartRequired` is the honest "takes effect on next launch" signal.
//! * `dom-canvas` has no native plugin registry. Its status is
//!   `supported:false` with `plugin.unsupported_carrier: dom-canvas` in
//!   `diagnostics`, mutations answer `accepted:false` with the same reason, and
//!   the bundled `tch` stays always-on (the wasm session keeps decoding).
//! * A refusal is a real `PluginMutationResult` with `accepted:false` and the
//!   current registry snapshot, not an empty success and not an exception the
//!   frontend cannot render.
//!
//! Only `app-linux` (`native-below`), `app-windows`, `app-macos` and
//! `app-android` register these commands. Web refuses them by name in the
//! browser adapter.

use std::sync::{Arc, Mutex};

use cad_platform::plugins::{PluginStore, PLUGIN_STORE_UNAVAILABLE_REASON};
use cad_ui_core::session::plugins::{
    decode_plugin_payload, default_decoder_id, format_installed_at, is_bundled_decoder,
    is_bundled_plugin, is_reserved_plugin_id, is_valid_plugin_id, plugin_id_for_filename,
    PluginEntryFrame, PluginManifest, PluginMutationResult, PluginPolicy, PluginStatusFrame,
    PLUGIN_INVALID_ID_REASON, PLUGIN_MANIFEST_MISSING_REASON, PLUGIN_NOT_INSTALLED_REASON,
    PLUGIN_POLICY_INVALID_REASON, PLUGIN_POLICY_VERSION, PLUGIN_READ_ENTRY_BUILTIN_REASON,
    PLUGIN_RESERVED_ID_REASON, PLUGIN_UNINSTALL_BUILTIN_REASON, PLUGIN_UNSUPPORTED_CARRIER_REASON,
};
use serde::Deserialize;
use tauri::ipc::Invoke;

use crate::state::{lock, ProbeShared, Shared};

mod status;
use status::status_from_state;

/// Read the registry snapshot.
pub const CAD_PLUGIN_STATUS_COMMAND: &str = "cad_plugin_status";
/// Install one base64 `.js`/`.mjs` bundle.
pub const CAD_PLUGIN_INSTALL_COMMAND: &str = "cad_plugin_install";
/// Persist the active decoder / disable it.
pub const CAD_PLUGIN_ENABLE_COMMAND: &str = "cad_plugin_enable";
/// Remove one user plugin.
pub const CAD_PLUGIN_UNINSTALL_COMMAND: &str = "cad_plugin_uninstall";
/// Read one installed entry bundle (base64).
pub const CAD_PLUGIN_READ_ENTRY_COMMAND: &str = "cad_plugin_read_entry";
/// Read one plugin's durable config file (`plugins/<id>/config.json`).
pub const CAD_PLUGIN_CONFIG_READ_COMMAND: &str = "cad_plugin_config_read";
/// Write one plugin's durable config file (`plugins/<id>/config.json`).
pub const CAD_PLUGIN_CONFIG_WRITE_COMMAND: &str = "cad_plugin_config_write";

/// Optional manifest fields the frontend sends after validating the ES module.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginMetaArgs {
    /// The module's declared id. Accepted but ignored: the directory id is
    /// derived from the filename so two uploads cannot alias the same directory.
    pub id: Option<String>,
    pub name: Option<String>,
    pub version: Option<String>,
}

/// Whether `name` is one of this module's seven commands.
pub fn is_plugin_command(name: &str) -> bool {
    matches!(
        name,
        CAD_PLUGIN_STATUS_COMMAND
            | CAD_PLUGIN_INSTALL_COMMAND
            | CAD_PLUGIN_ENABLE_COMMAND
            | CAD_PLUGIN_UNINSTALL_COMMAND
            | CAD_PLUGIN_READ_ENTRY_COMMAND
            | CAD_PLUGIN_CONFIG_READ_COMMAND
            | CAD_PLUGIN_CONFIG_WRITE_COMMAND
    )
}

/// Configure plugin startup on this host: store, carrier support, the decoder
/// actually enabled in this process, and the vendor pass gate.
///
/// `supported` is the **carrier** answer (`native-below` only). A host with no
/// durable store still keeps the bundled `tch` working; it only cannot manage
/// external plugins.
pub fn configure_startup(
    shared: &Arc<Mutex<Shared>>,
    store: Option<Arc<dyn PluginStore>>,
    supported: bool,
) {
    let mut state = lock(shared);
    state.plugin_store = if supported { store } else { None };
    state.plugins_supported = supported;
    let session_active = if supported {
        enabled_at_launch(state.plugin_store.as_deref())
    } else {
        // `dom-canvas` keeps the bundled decoder on; the wasm session owns the
        // actual pass, so the native vendor store stays disabled.
        default_decoder_id().map(str::to_string)
    };
    state.plugins_session_active = session_active.clone();
    if supported && session_active.is_some() {
        state.vendor.enable();
    }
}

/// The decoder this launch enables, validated against the installed set.
fn enabled_at_launch(store: Option<&dyn PluginStore>) -> Option<String> {
    let Some(store) = store else {
        // Bundled plugins ship with the application; no store is needed to run them.
        return default_decoder_id().map(str::to_string);
    };
    let policy = match store.load_policy() {
        Ok(None) | Err(_) => PluginPolicy::builtin_default(),
        Ok(Some(text)) => PluginPolicy::parse(&text).unwrap_or_default(),
    };
    let active = policy.active_decoder?;
    if is_bundled_decoder(&active) {
        return Some(active);
    }
    let installed = store.scan().plugins.into_iter().any(|record| {
        record.id == active
            && record
                .manifest
                .as_deref()
                .and_then(|text| PluginManifest::parse(text).ok())
                .is_some_and(|manifest| manifest.id == active)
    });
    installed.then_some(active)
}

/// Unix epoch seconds (0 when the system clock is before the epoch).
fn unix_seconds_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

/// Load the policy for a mutation. A malformed policy refuses instead of being
/// overwritten with a guess.
fn mutation_policy(store: &dyn PluginStore) -> Result<PluginPolicy, String> {
    match store.load_policy() {
        Ok(None) => Ok(PluginPolicy::builtin_default()),
        Ok(Some(text)) => PluginPolicy::parse(&text),
        Err(error) => Err(format!("{PLUGIN_POLICY_INVALID_REASON}: {error}")),
    }
}

fn require_supported(state: &Shared) -> Result<(), String> {
    if state.plugins_supported {
        Ok(())
    } else {
        Err(PLUGIN_UNSUPPORTED_CARRIER_REASON.to_string())
    }
}

fn require_store(state: &Shared) -> Result<Arc<dyn PluginStore>, String> {
    state
        .plugin_store
        .clone()
        .ok_or_else(|| PLUGIN_STORE_UNAVAILABLE_REASON.to_string())
}

/// The current registry snapshot as a Tauri response body.
pub fn cad_plugin_status_impl(shared: &Arc<Mutex<Shared>>) -> PluginStatusFrame {
    status_from_state(&lock(shared))
}

/// `cad_plugin_status`: read the registry snapshot.
#[tauri::command]
pub fn cad_plugin_status(shared: tauri::State<'_, ProbeShared>) -> PluginStatusFrame {
    cad_plugin_status_impl(&shared.0)
}

/// `cad_plugin_install`: write one bundle atomically and make it the active
/// decoder for the next launch.
pub fn cad_plugin_install_impl(
    shared: &Arc<Mutex<Shared>>,
    filename: String,
    payload: String,
    meta: Option<PluginMetaArgs>,
) -> PluginMutationResult {
    let state = lock(shared);
    let outcome = (|| -> Result<(), String> {
        require_supported(&state)?;
        let store = require_store(&state)?;
        let meta = meta.unwrap_or_default();
        // The module's own id is authoritative when it exports one; a missing
        // id falls back to the file stem. A reserved or malformed id refuses
        // rather than silently installing under a different name.
        let id = match meta
            .id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
        {
            Some(raw) => {
                if !is_valid_plugin_id(raw) {
                    return Err(format!("{PLUGIN_INVALID_ID_REASON}: {raw}"));
                }
                if is_reserved_plugin_id(raw) {
                    return Err(format!("{PLUGIN_RESERVED_ID_REASON}: {raw}"));
                }
                raw.to_string()
            }
            None => plugin_id_for_filename(&filename)?,
        };
        let bytes = decode_plugin_payload(&payload)?;
        let name = meta
            .name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .unwrap_or(&id)
            .to_string();
        let version = meta
            .version
            .as_deref()
            .map(str::trim)
            .filter(|version| !version.is_empty())
            .unwrap_or("0.0.0")
            .to_string();
        let manifest = PluginManifest::synthesize(
            &id,
            &name,
            &version,
            &filename,
            format_installed_at(unix_seconds_now()),
        );
        store.write_plugin(&id, &manifest.to_json()?, &bytes)?;
        let policy = PluginPolicy {
            version: PLUGIN_POLICY_VERSION,
            active_decoder: Some(id.clone()),
        };
        if let Err(error) = store.save_policy(&policy.to_json()?) {
            // Keep the registry consistent: an installed bundle that could not
            // be activated would be a half-written install.
            let _ = store.remove_plugin(&id);
            return Err(error);
        }
        Ok(())
    })();
    let status = status_from_state(&state);
    match outcome {
        Ok(()) => PluginMutationResult::persisted(status),
        Err(reason) => PluginMutationResult::refused(reason, status),
    }
}

/// `cad_plugin_install`: install a base64 bundle.
#[tauri::command]
pub fn cad_plugin_install(
    shared: tauri::State<'_, ProbeShared>,
    filename: String,
    payload: String,
    meta: Option<PluginMetaArgs>,
) -> PluginMutationResult {
    cad_plugin_install_impl(&shared.0, filename, payload, meta)
}

/// `cad_plugin_enable`: select (`enabled:true`) or clear (`enabled:false`) the
/// active decoder.
pub fn cad_plugin_enable_impl(
    shared: &Arc<Mutex<Shared>>,
    id: String,
    enabled: bool,
) -> PluginMutationResult {
    let state = lock(shared);
    let outcome = (|| -> Result<(), String> {
        require_supported(&state)?;
        let store = require_store(&state)?;
        if !is_bundled_decoder(&id) {
            let record = store
                .scan()
                .plugins
                .into_iter()
                .find(|record| record.id == id)
                .ok_or_else(|| format!("{PLUGIN_NOT_INSTALLED_REASON}: {id}"))?;
            let text = record
                .manifest
                .ok_or_else(|| format!("{PLUGIN_MANIFEST_MISSING_REASON}: {id}"))?;
            let manifest = PluginManifest::parse(&text)?;
            if manifest.id != id {
                return Err(format!(
                    "plugin.manifest_invalid: {id}: id {} does not match the directory",
                    manifest.id
                ));
            }
        }
        let mut policy = mutation_policy(store.as_ref())?;
        policy.version = PLUGIN_POLICY_VERSION;
        if enabled {
            policy.active_decoder = Some(id);
        } else if policy.active_decoder.as_deref() == Some(id.as_str()) {
            policy.active_decoder = None;
        }
        store.save_policy(&policy.to_json()?)
    })();
    let status = status_from_state(&state);
    match outcome {
        Ok(()) => PluginMutationResult::persisted(status),
        Err(reason) => PluginMutationResult::refused(reason, status),
    }
}

/// `cad_plugin_enable`: persist the active decoder choice.
#[tauri::command]
pub fn cad_plugin_enable(
    shared: tauri::State<'_, ProbeShared>,
    id: String,
    enabled: bool,
) -> PluginMutationResult {
    cad_plugin_enable_impl(&shared.0, id, enabled)
}

/// `cad_plugin_uninstall`: remove a user plugin and clear it if it was active.
pub fn cad_plugin_uninstall_impl(shared: &Arc<Mutex<Shared>>, id: String) -> PluginMutationResult {
    let state = lock(shared);
    let outcome = (|| -> Result<(), String> {
        require_supported(&state)?;
        let store = require_store(&state)?;
        if is_bundled_plugin(&id) {
            return Err(PLUGIN_UNINSTALL_BUILTIN_REASON.to_string());
        }
        // Load first: a malformed policy must not be silently rewritten after
        // the directory is already gone.
        let mut policy = mutation_policy(store.as_ref())?;
        store.remove_plugin(&id)?;
        if policy.active_decoder.as_deref() == Some(id.as_str()) {
            policy.active_decoder = None;
            store.save_policy(&policy.to_json()?)?;
        }
        Ok(())
    })();
    let status = status_from_state(&state);
    match outcome {
        Ok(()) => PluginMutationResult::persisted(status),
        Err(reason) => PluginMutationResult::refused(reason, status),
    }
}

/// `cad_plugin_uninstall`: remove one installed plugin.
#[tauri::command]
pub fn cad_plugin_uninstall(
    shared: tauri::State<'_, ProbeShared>,
    id: String,
) -> PluginMutationResult {
    cad_plugin_uninstall_impl(&shared.0, id)
}

/// `cad_plugin_read_entry`: return the installed `plugin.js` as base64.
///
/// The built-in refuses because its bundle is served from the application's own
/// bundled URL; the frontend never needs the host to read it.
pub fn cad_plugin_read_entry_impl(
    shared: &Arc<Mutex<Shared>>,
    id: String,
) -> Result<PluginEntryFrame, String> {
    let state = lock(shared);
    require_supported(&state)?;
    if is_bundled_plugin(&id) {
        return Err(PLUGIN_READ_ENTRY_BUILTIN_REASON.to_string());
    }
    let store = require_store(&state)?;
    let bytes = store.read_entry(&id)?;
    Ok(PluginEntryFrame::new(&bytes))
}

/// `cad_plugin_read_entry`: read one installed entry.
#[tauri::command]
pub fn cad_plugin_read_entry(
    shared: tauri::State<'_, ProbeShared>,
    id: String,
) -> Result<PluginEntryFrame, String> {
    cad_plugin_read_entry_impl(&shared.0, id)
}

/// One plugin's config file as returned by `cad_plugin_config_read`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginConfigFrame {
    pub id: String,
    /// Raw config text, or `null` when the file does not exist yet.
    pub content: Option<String>,
}

/// Result of `cad_plugin_config_write`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginConfigSaved {
    pub id: String,
    pub bytes: usize,
}

/// Validate the plugin id before any config path is derived from it.
fn plugin_config_id(id: &str) -> Result<(), String> {
    if is_valid_plugin_id(id) {
        Ok(())
    } else {
        Err(format!("{PLUGIN_INVALID_ID_REASON}: {id}"))
    }
}

/// `cad_plugin_config_read`: read `<config-dir>/plugins/<id>/config.json`.
pub fn cad_plugin_config_read_impl(
    shared: &Arc<Mutex<Shared>>,
    id: String,
) -> Result<PluginConfigFrame, String> {
    let state = lock(shared);
    require_supported(&state)?;
    plugin_config_id(&id)?;
    let store = require_store(&state)?;
    let content = store.read_config(&id)?;
    Ok(PluginConfigFrame { id, content })
}

/// `cad_plugin_config_read`: read one plugin config file.
#[tauri::command]
pub fn cad_plugin_config_read(
    shared: tauri::State<'_, ProbeShared>,
    id: String,
) -> Result<PluginConfigFrame, String> {
    cad_plugin_config_read_impl(&shared.0, id)
}

/// `cad_plugin_config_write`: persist `<config-dir>/plugins/<id>/config.json`.
pub fn cad_plugin_config_write_impl(
    shared: &Arc<Mutex<Shared>>,
    id: String,
    content: String,
) -> Result<PluginConfigSaved, String> {
    let state = lock(shared);
    require_supported(&state)?;
    plugin_config_id(&id)?;
    let store = require_store(&state)?;
    store.write_config(&id, &content)?;
    Ok(PluginConfigSaved {
        id,
        bytes: content.len(),
    })
}

/// `cad_plugin_config_write`: write one plugin config file.
#[tauri::command]
pub fn cad_plugin_config_write(
    shared: tauri::State<'_, ProbeShared>,
    id: String,
    content: String,
) -> Result<PluginConfigSaved, String> {
    cad_plugin_config_write_impl(&shared.0, id, content)
}

/// The seven plugin commands as one typed handler.
pub fn register_plugin_commands<R: tauri::Runtime>(
) -> impl Fn(Invoke<R>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        cad_plugin_status,
        cad_plugin_install,
        cad_plugin_enable,
        cad_plugin_uninstall,
        cad_plugin_read_entry,
        cad_plugin_config_read,
        cad_plugin_config_write
    ]
}

#[cfg(test)]
mod tests;
