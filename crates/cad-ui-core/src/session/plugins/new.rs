#![allow(unused_imports, unused_macros)]
use super::*;

impl PluginStatusFrame {
    /// Assemble a status frame, computing `restartRequired` from the two decoder
    /// ids (the one persisted now vs the one enabled at launch).
    pub fn new(
        supported: bool,
        carrier: &str,
        active_decoder: Option<String>,
        session_active_decoder: Option<String>,
        plugins: Vec<PluginRow>,
        diagnostics: Vec<String>,
    ) -> Self {
        let restart_required = active_decoder != session_active_decoder;
        Self {
            supported,
            carrier: carrier.to_string(),
            plugins,
            ui_plugins: if supported {
                super::bundled::bundled_ui_plugins()
                    .map(|plugin| plugin.ui_row())
                    .collect()
            } else {
                Vec::new()
            },
            active_decoder,
            session_active_decoder,
            restart_required,
            diagnostics,
        }
    }

    /// The honest `dom-canvas` answer: unsupported, with the bundled decoder
    /// still listed as the always-on one.
    pub fn unsupported() -> Self {
        let default_decoder = super::bundled::default_decoder_id().map(str::to_string);
        Self::new(
            false,
            "dom-canvas",
            default_decoder.clone(),
            default_decoder,
            super::bundled::bundled_decoders()
                .map(|plugin| plugin.row(true, true))
                .collect(),
            vec![PLUGIN_UNSUPPORTED_CARRIER_REASON.to_string()],
        )
    }
}
/// Result of one plugin mutation (`accepted` + the registry after it).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginMutationResult {
    pub accepted: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    pub restart_required: bool,
    pub status: PluginStatusFrame,
}
impl PluginMutationResult {
    /// Build the result of a persisted mutation.
    pub fn persisted(status: PluginStatusFrame) -> Self {
        Self {
            accepted: true,
            reason: None,
            restart_required: status.restart_required,
            status,
        }
    }

    /// Build a refusal that still carries the real current registry snapshot.
    pub fn refused(reason: impl Into<String>, status: PluginStatusFrame) -> Self {
        Self {
            accepted: false,
            reason: Some(reason.into()),
            restart_required: status.restart_required,
            status,
        }
    }
}
/// The base64 bundle returned by `cad_plugin_read_entry`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginEntryFrame {
    /// Standard base64 of `plugin.js`.
    pub payload: String,
    /// The entry file name (`plugin.js`).
    pub entry: String,
}
impl PluginEntryFrame {
    /// Encode one installed entry.
    pub fn new(bytes: &[u8]) -> Self {
        Self {
            payload: encode_plugin_entry(bytes),
            entry: PLUGIN_ENTRY_FILE.to_string(),
        }
    }
}
