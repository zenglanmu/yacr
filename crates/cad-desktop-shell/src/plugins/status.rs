//! The one plugin-registry status projection.
//!
//! The status command and every mutation result call [`status_from_state`], so a
//! mutation can never report a registry shape the status command would not.
//! Split out of [`super`] to keep each file inside the size gate; the projection
//! is pure over the shared state and names no Tauri type.

use cad_platform::plugins::{PluginStore, PLUGIN_STORE_UNAVAILABLE_REASON};
use cad_ui_core::session::plugins::{
    PluginManifest, PluginPolicy, PluginRow, PluginRowStatus, PluginStatusFrame, BUILTIN_PLUGIN,
    BUILTIN_PLUGIN_ID,
};

use crate::state::Shared;

/// The carrier wire name.
fn carrier_name(supported: bool) -> &'static str {
    if supported {
        "native-below"
    } else {
        "dom-canvas"
    }
}

/// Load the policy for a status projection.
fn status_policy(store: &dyn PluginStore, diagnostics: &mut Vec<String>) -> PluginPolicy {
    match store.load_policy() {
        Ok(None) => PluginPolicy::builtin_default(),
        Ok(Some(text)) => match PluginPolicy::parse(&text) {
            Ok(policy) => policy,
            Err(error) => {
                diagnostics.push(error);
                PluginPolicy::builtin_default()
            }
        },
        Err(error) => {
            diagnostics.push(error);
            PluginPolicy::builtin_default()
        }
    }
}

/// Build the full status from the current shared state.
pub(super) fn status_from_state(state: &Shared) -> PluginStatusFrame {
    if !state.plugins_supported {
        return PluginStatusFrame::unsupported();
    }
    let session = state.plugins_session_active.clone();
    let Some(store) = state.plugin_store.as_deref() else {
        return PluginStatusFrame::new(
            true,
            carrier_name(true),
            Some(BUILTIN_PLUGIN_ID.to_string()),
            session,
            vec![BUILTIN_PLUGIN.row(
                true,
                state.plugins_session_active.as_deref() == Some(BUILTIN_PLUGIN_ID),
            )],
            vec![PLUGIN_STORE_UNAVAILABLE_REASON.to_string()],
        );
    };
    let mut diagnostics = Vec::new();
    let policy = status_policy(store, &mut diagnostics);
    let scan = store.scan();
    diagnostics.extend(scan.diagnostics);

    enum Parsed {
        Healthy(PluginManifest),
        Missing(String),
        Invalid(String),
    }
    let mut parsed: Vec<Parsed> = Vec::with_capacity(scan.plugins.len());
    for record in scan.plugins {
        match record.manifest {
            None => parsed.push(Parsed::Missing(record.id)),
            Some(text) => match PluginManifest::parse(&text) {
                Ok(manifest) if manifest.id == record.id => parsed.push(Parsed::Healthy(manifest)),
                Ok(manifest) => {
                    diagnostics.push(format!(
                        "plugin.manifest_invalid: {}: id {} does not match the directory",
                        record.id, manifest.id
                    ));
                    parsed.push(Parsed::Invalid(record.id));
                }
                Err(error) => {
                    diagnostics.push(error);
                    parsed.push(Parsed::Invalid(record.id));
                }
            },
        }
    }

    // A configured decoder must exist. A missing target is reported, and the
    // effective answer is "none" rather than pointing at bytes we did not find.
    let active = match policy.active_decoder.clone() {
        None => None,
        Some(id) if id == BUILTIN_PLUGIN_ID => Some(id),
        Some(id)
            if parsed.iter().any(|entry| match entry {
                Parsed::Healthy(manifest) => manifest.id == id,
                Parsed::Missing(record_id) | Parsed::Invalid(record_id) => record_id == &id,
            }) =>
        {
            Some(id)
        }
        Some(id) => {
            diagnostics.push(format!("plugin.active_missing: {id}"));
            None
        }
    };

    let mut plugins = Vec::with_capacity(parsed.len() + 1);
    plugins.push(BUILTIN_PLUGIN.row(
        active.as_deref() == Some(BUILTIN_PLUGIN_ID),
        session.as_deref() == Some(BUILTIN_PLUGIN_ID),
    ));
    for entry in parsed {
        match entry {
            Parsed::Healthy(manifest) => {
                let id = manifest.id.clone();
                plugins.push(PluginRow::from_manifest(
                    &manifest,
                    active.as_deref() == Some(id.as_str()),
                    session.as_deref() == Some(id.as_str()),
                ));
            }
            Parsed::Missing(id) => plugins.push(PluginRow::invalid(
                &id,
                PluginRowStatus::ManifestMissing,
                active.as_deref() == Some(id.as_str()),
                session.as_deref() == Some(id.as_str()),
            )),
            Parsed::Invalid(id) => plugins.push(PluginRow::invalid(
                &id,
                PluginRowStatus::ManifestInvalid,
                active.as_deref() == Some(id.as_str()),
                session.as_deref() == Some(id.as_str()),
            )),
        }
    }

    // The policy and the scan can report the same unavailable store; a stable
    // deduplicated list is easier for the chrome to show than a repeated line.
    let mut seen = std::collections::HashSet::new();
    diagnostics.retain(|diagnostic| seen.insert(diagnostic.clone()));

    PluginStatusFrame::new(
        true,
        carrier_name(true),
        active,
        session,
        plugins,
        diagnostics,
    )
}
