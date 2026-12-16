//! Bundled plugin metadata, generated from `plugins/*/plugin.json`.
//!
//! The plugin manager list must reflect the plugins that actually exist in the
//! repository. `scripts/sync-bundled-plugins.py` scans each plugin package's
//! `plugin.json` and writes `bundled.json`, embedded here at compile time; this
//! module is the single reader for reserved ids, the default decoder and the
//! built-in rows. No plugin name/id is hardcoded in the Rust or TypeScript UI.

#![allow(unused_imports, unused_macros)]
use std::sync::LazyLock;

use serde::Deserialize;

use super::plugin_policy_version::{PluginRow, PluginRowStatus, PluginSource};

/// What a bundled plugin contributes to the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BundledPluginKind {
    /// A single-active vendor/vendor decoder (`activeDecoder` radio).
    Decoder,
    /// A bundled UI extension (not part of decoder selection).
    Ui,
}

/// Metadata declared by one bundled plugin's `plugin.json`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct BundledPlugin {
    pub id: String,
    pub name: String,
    pub version: String,
    pub abi: u32,
    pub kind: BundledPluginKind,
    pub entry: String,
    #[serde(default)]
    pub style: Option<String>,
}

impl BundledPlugin {
    /// Project this plugin into the manager's built-in row shape.
    pub fn row(&self, enabled: bool, session_active: bool) -> PluginRow {
        PluginRow {
            id: self.id.clone(),
            name: self.name.clone(),
            version: self.version.clone(),
            abi: self.abi,
            source: PluginSource::Builtin,
            enabled,
            session_active,
            status: PluginRowStatus::Ok,
            installed_at: None,
        }
    }

    /// A bundled UI plugin is shipped active with the application.
    pub fn ui_row(&self) -> PluginRow {
        self.row(true, true)
    }
}

#[derive(Deserialize)]
struct BundledManifest {
    version: u32,
    plugins: Vec<BundledPlugin>,
}

static MANIFEST: LazyLock<BundledManifest> = LazyLock::new(|| {
    let parsed: BundledManifest = serde_json::from_str(include_str!("bundled.json"))
        .expect("bundled plugin manifest must be valid JSON");
    assert_eq!(
        parsed.version, 1,
        "unsupported bundled plugin manifest version"
    );
    parsed
});

/// Every bundled plugin declared by `plugins/*/plugin.json`, sorted by id.
pub fn bundled_plugins() -> &'static [BundledPlugin] {
    &MANIFEST.plugins
}

/// One bundled plugin by id.
pub fn bundled_plugin(id: &str) -> Option<&'static BundledPlugin> {
    bundled_plugins().iter().find(|plugin| plugin.id == id)
}

/// Bundled decoder plugins in manifest order.
pub fn bundled_decoders() -> impl Iterator<Item = &'static BundledPlugin> {
    bundled_plugins()
        .iter()
        .filter(|plugin| plugin.kind == BundledPluginKind::Decoder)
}

/// Bundled UI plugins in manifest order.
pub fn bundled_ui_plugins() -> impl Iterator<Item = &'static BundledPlugin> {
    bundled_plugins()
        .iter()
        .filter(|plugin| plugin.kind == BundledPluginKind::Ui)
}

/// The decoder selected by a first-run policy: the first bundled decoder.
pub fn default_decoder_id() -> Option<&'static str> {
    bundled_decoders().next().map(|plugin| plugin.id.as_str())
}

/// Whether `id` names a bundled decoder plugin.
pub fn is_bundled_decoder(id: &str) -> bool {
    bundled_plugins()
        .iter()
        .any(|plugin| plugin.id == id && plugin.kind == BundledPluginKind::Decoder)
}

/// Whether `id` names any bundled plugin (decoder or UI).
pub fn is_bundled_plugin(id: &str) -> bool {
    bundled_plugin(id).is_some()
}

/// Whether `id` is reserved for a bundled plugin (decoder or UI). Bundled
/// plugins ship with the application and keep their config under the same
/// `<config-dir>/plugins/<id>/` root, so none can be replaced by a user file.
pub fn is_reserved_plugin_id(id: &str) -> bool {
    is_bundled_plugin(id)
}
