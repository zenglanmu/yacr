#![allow(unused_imports, unused_macros)]
use super::*;

/// Version of the on-disk policy file.
pub const PLUGIN_POLICY_VERSION: u32 = 1;
/// Version of the synthesized manifest file.
pub const PLUGIN_MANIFEST_VERSION: u32 = 1;
/// ABI version understood by the bundled/installed decoder bundles.
pub const PLUGIN_ABI_VERSION: u32 = 1;
/// Id of the bundled Tianzheng decoder.
pub const BUILTIN_PLUGIN_ID: &str = "tch";
/// Display name of the bundled decoder.
pub const BUILTIN_PLUGIN_NAME: &str = "Tianzheng TCH";
/// Version of the bundled decoder.
pub const BUILTIN_PLUGIN_VERSION: &str = "0.1.0";
/// ABI of the bundled decoder.
pub const BUILTIN_PLUGIN_ABI: u32 = 1;
/// Id of the bundled AI Agent UI plugin.
pub const AI_AGENT_PLUGIN_ID: &str = "ai-agent";
/// Display name of the bundled UI plugin.
pub const AI_AGENT_PLUGIN_NAME: &str = "AI Agent";
/// Version of the bundled UI plugin.
pub const AI_AGENT_PLUGIN_VERSION: &str = "0.1.0";
/// ABI of the bundled UI plugin (UI plugin ABI v1).
pub const AI_AGENT_PLUGIN_ABI: u32 = 1;
/// Entry file name inside every plugin directory.
pub const PLUGIN_ENTRY: &str = PLUGIN_ENTRY_FILE;
/// Metadata of the one bundled decoder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuiltinPlugin {
    pub id: &'static str,
    pub name: &'static str,
    pub version: &'static str,
    pub abi: u32,
}
/// The bundled decoder metadata.
pub const BUILTIN_PLUGIN: BuiltinPlugin = BuiltinPlugin {
    id: BUILTIN_PLUGIN_ID,
    name: BUILTIN_PLUGIN_NAME,
    version: BUILTIN_PLUGIN_VERSION,
    abi: BUILTIN_PLUGIN_ABI,
};
/// The bundled AI Agent UI plugin metadata (not a decoder).
pub const AI_AGENT_PLUGIN: BuiltinPlugin = BuiltinPlugin {
    id: AI_AGENT_PLUGIN_ID,
    name: AI_AGENT_PLUGIN_NAME,
    version: AI_AGENT_PLUGIN_VERSION,
    abi: AI_AGENT_PLUGIN_ABI,
};
/// Where one row came from (`source` on the wire).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PluginSource {
    Builtin,
    User,
}
/// The manifest verdict of one row (`status` on the wire).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginRowStatus {
    Ok,
    ManifestMissing,
    ManifestInvalid,
}
impl BuiltinPlugin {
    /// The row this built-in contributes to the status list.
    pub fn row(&self, enabled: bool, session_active: bool) -> PluginRow {
        PluginRow {
            id: self.id.to_string(),
            name: self.name.to_string(),
            version: self.version.to_string(),
            abi: self.abi,
            source: PluginSource::Builtin,
            enabled,
            session_active,
            status: PluginRowStatus::Ok,
            installed_at: None,
        }
    }
}
/// Whether `id` is a valid plugin id (`[a-z0-9][a-z0-9_-]{0,63}`).
pub fn is_valid_plugin_id(id: &str) -> bool {
    is_safe_plugin_id(id)
}
/// Whether `id` is reserved for a bundled plugin (`tch` decoder, `ai-agent` UI
/// plugin). Both ship with the application and keep their config under the same
/// `<config-dir>/plugins/<id>/` root, so neither can be replaced by a user file.
pub fn is_reserved_plugin_id(id: &str) -> bool {
    id == BUILTIN_PLUGIN_ID || id == AI_AGENT_PLUGIN_ID
}
/// The on-disk policy: one active decoder, or `null` when all are disabled.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginPolicy {
    /// Policy schema version ([`PLUGIN_POLICY_VERSION`]).
    pub version: u32,
    /// The one active decoder id; `None` disables every decoder.
    pub active_decoder: Option<String>,
}
impl Default for PluginPolicy {
    fn default() -> Self {
        Self::builtin_default()
    }
}
impl PluginPolicy {
    /// The first-run policy: the bundled `tch` decoder is active.
    pub fn builtin_default() -> Self {
        Self {
            version: PLUGIN_POLICY_VERSION,
            active_decoder: Some(BUILTIN_PLUGIN_ID.to_string()),
        }
    }

    /// Parse and validate the policy file.
    ///
    /// `activeDecoder` must be present (the value `null` is the explicit
    /// "all disabled" state); a missing key is a malformed policy rather than a
    /// silent disable.
    pub fn parse(text: &str) -> Result<Self, String> {
        let value: serde_json::Value = serde_json::from_str(text)
            .map_err(|error| format!("{PLUGIN_POLICY_INVALID_REASON}: {error}"))?;
        if value.get("activeDecoder").is_none() {
            return Err(format!(
                "{PLUGIN_POLICY_INVALID_REASON}: missing activeDecoder"
            ));
        }
        let policy: Self = serde_json::from_value(value)
            .map_err(|error| format!("{PLUGIN_POLICY_INVALID_REASON}: {error}"))?;
        if policy.version != PLUGIN_POLICY_VERSION {
            return Err(format!(
                "{PLUGIN_POLICY_INVALID_REASON}: unsupported version {} (expected {})",
                policy.version, PLUGIN_POLICY_VERSION
            ));
        }
        Ok(policy)
    }

    /// Serialize the policy (including explicit `activeDecoder: null`).
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string(self)
            .map_err(|error| format!("{PLUGIN_IO_REASON}: policy serialization: {error}"))
    }
}
/// The synthesized manifest of one installed plugin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginManifest {
    pub manifest_version: u32,
    pub id: String,
    pub name: String,
    pub version: String,
    pub abi: u32,
    pub source_filename: String,
    pub entry: String,
    /// UTC install time, RFC 3339 (`2026-11-05T10:00:00Z`).
    pub installed_at: String,
}
impl PluginManifest {
    /// Synthesize the manifest the host writes for an installed bundle.
    pub fn synthesize(
        id: &str,
        name: &str,
        version: &str,
        source_filename: &str,
        installed_at: String,
    ) -> Self {
        Self {
            manifest_version: PLUGIN_MANIFEST_VERSION,
            id: id.to_string(),
            name: name.to_string(),
            version: version.to_string(),
            abi: PLUGIN_ABI_VERSION,
            source_filename: source_filename.to_string(),
            entry: PLUGIN_ENTRY_FILE.to_string(),
            installed_at,
        }
    }

    /// Parse and validate an installed manifest.
    pub fn parse(text: &str) -> Result<Self, String> {
        let manifest: Self = serde_json::from_str(text)
            .map_err(|error| format!("{PLUGIN_MANIFEST_INVALID_REASON}: {error}"))?;
        manifest.validate()?;
        Ok(manifest)
    }

    /// Validate the frozen manifest fields.
    pub fn validate(&self) -> Result<(), String> {
        if self.manifest_version != PLUGIN_MANIFEST_VERSION {
            return Err(format!(
                "{PLUGIN_MANIFEST_INVALID_REASON}: unsupported manifestVersion {}",
                self.manifest_version
            ));
        }
        if self.abi != PLUGIN_ABI_VERSION {
            return Err(format!(
                "{PLUGIN_MANIFEST_INVALID_REASON}: unsupported abi {}",
                self.abi
            ));
        }
        if self.entry != PLUGIN_ENTRY_FILE {
            return Err(format!(
                "{PLUGIN_MANIFEST_INVALID_REASON}: unsupported entry {}",
                self.entry
            ));
        }
        if !is_valid_plugin_id(&self.id) {
            return Err(format!(
                "{PLUGIN_MANIFEST_INVALID_REASON}: invalid id {}",
                self.id
            ));
        }
        if self.name.trim().is_empty() {
            return Err(format!("{PLUGIN_MANIFEST_INVALID_REASON}: empty name"));
        }
        if self.version.trim().is_empty() {
            return Err(format!("{PLUGIN_MANIFEST_INVALID_REASON}: empty version"));
        }
        Ok(())
    }

    /// Serialize the manifest.
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string(self)
            .map_err(|error| format!("{PLUGIN_IO_REASON}: manifest serialization: {error}"))
    }
}
/// Derive the id slug from an install filename.
///
/// The extension must be `.js`/`.mjs` (case-insensitive). Characters outside
/// `[a-z0-9_-]` become `-`, repeated dashes collapse, and the result is trimmed
/// and truncated to [`MAX_PLUGIN_ID_BYTES`]. `None` when no usable id remains.
pub fn plugin_slug(filename: &str) -> Option<String> {
    let (stem, extension) = filename.rsplit_once('.')?;
    if !extension.eq_ignore_ascii_case("js") && !extension.eq_ignore_ascii_case("mjs") {
        return None;
    }
    let mut slug = String::new();
    let mut last_dash = false;
    for character in stem.chars() {
        let lower = character.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() || lower == '_' {
            slug.push(lower);
            last_dash = false;
        } else if !slug.is_empty() && !last_dash {
            slug.push('-');
            last_dash = true;
        }
    }
    while slug.ends_with(['-', '_']) {
        slug.pop();
    }
    while slug.starts_with(['-', '_']) {
        slug.remove(0);
    }
    if slug.len() > MAX_PLUGIN_ID_BYTES {
        slug.truncate(MAX_PLUGIN_ID_BYTES);
        while slug.ends_with(['-', '_']) {
            slug.pop();
        }
    }
    if !is_valid_plugin_id(&slug) {
        return None;
    }
    Some(slug)
}
/// Validate an install filename and return the id it maps to.
///
/// The id must be derived from a basename with a `.js`/`.mjs` extension and must
/// not collide with the reserved built-in id.
pub fn plugin_id_for_filename(filename: &str) -> Result<String, String> {
    if filename.trim().is_empty()
        || filename.contains('/')
        || filename.contains('\\')
        || filename.contains('\0')
    {
        return Err(format!("{PLUGIN_INVALID_FILENAME_REASON}: {filename}"));
    }
    let Some(id) = plugin_slug(filename) else {
        return Err(format!("{PLUGIN_INVALID_FILENAME_REASON}: {filename}"));
    };
    if is_reserved_plugin_id(&id) {
        return Err(format!("{PLUGIN_RESERVED_ID_REASON}: {id}"));
    }
    Ok(id)
}
/// Decode the base64 install payload under the frozen size limit.
pub fn decode_plugin_payload(payload: &str) -> Result<Vec<u8>, String> {
    // Bound the encoded length before allocating: standard base64 uses 4
    // characters per 3 bytes, plus padding.
    let max_encoded = MAX_PLUGIN_BYTES.div_ceil(3) * 4 + 4;
    if payload.len() > max_encoded {
        return Err(PLUGIN_PAYLOAD_TOO_LARGE_REASON.to_string());
    }
    let bytes = decode_base64(payload)
        .map_err(|error| format!("{PLUGIN_INVALID_BASE64_REASON}: {error}"))?;
    if bytes.len() > MAX_PLUGIN_BYTES {
        return Err(PLUGIN_PAYLOAD_TOO_LARGE_REASON.to_string());
    }
    Ok(bytes)
}
/// Encode entry bytes for the `read_entry` wire frame.
pub fn encode_plugin_entry(bytes: &[u8]) -> String {
    encode_base64(bytes)
}
/// Format unix epoch seconds as a UTC RFC 3339 timestamp.
///
/// A tiny civil-date conversion keeps the manifest timestamp stable without a
/// date crate. Out-of-range values clamp to the epoch.
pub fn format_installed_at(unix_seconds: u64) -> String {
    let days = (unix_seconds / 86_400) as i64;
    let seconds_of_day = unix_seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    let hour = seconds_of_day / 3_600;
    let minute = (seconds_of_day % 3_600) / 60;
    let second = seconds_of_day % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}
/// Howard Hinnant's `civil_from_days` (days since 1970-01-01).
pub(crate) fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * month_prime + 2) / 5 + 1) as u32;
    let month = (month_prime + if month_prime < 10 { 3 } else { -9 }) as u32;
    let year = year + if month <= 2 { 1 } else { 0 };
    (year, month, day)
}
/// One row of the plugin list (`cad_plugin_status().plugins[]`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginRow {
    pub id: String,
    pub name: String,
    pub version: String,
    pub abi: u32,
    pub source: PluginSource,
    pub enabled: bool,
    pub session_active: bool,
    pub status: PluginRowStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installed_at: Option<String>,
}
impl PluginRow {
    /// Project a validated manifest into a healthy status row.
    pub fn from_manifest(manifest: &PluginManifest, enabled: bool, session_active: bool) -> Self {
        Self {
            id: manifest.id.clone(),
            name: manifest.name.clone(),
            version: manifest.version.clone(),
            abi: manifest.abi,
            source: PluginSource::User,
            enabled,
            session_active,
            status: PluginRowStatus::Ok,
            installed_at: Some(manifest.installed_at.clone()),
        }
    }

    /// A row whose manifest could not be read or parsed.
    ///
    /// Only facts the directory itself provides are shown (`id`); version/abi
    /// stay empty/zero and the non-`ok` status is the host's verdict.
    pub fn invalid(id: &str, status: PluginRowStatus, enabled: bool, session_active: bool) -> Self {
        Self {
            id: id.to_string(),
            name: id.to_string(),
            version: String::new(),
            abi: 0,
            source: PluginSource::User,
            enabled,
            session_active,
            status,
            installed_at: None,
        }
    }
}
/// The full plugin-manager status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginStatusFrame {
    /// Whether this carrier serves the plugin manager.
    pub supported: bool,
    /// The carrier wire name (`native-below` / `dom-canvas`).
    pub carrier: String,
    /// Built-in decoder first, then installed decoders in id order.
    pub plugins: Vec<PluginRow>,
    /// Bundled UI plugins (not part of the single-decoder selection).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ui_plugins: Vec<PluginRow>,
    /// The decoder the persisted policy selects.
    pub active_decoder: Option<String>,
    /// The decoder this process actually enabled at launch.
    pub session_active_decoder: Option<String>,
    /// Whether a restart is needed for `activeDecoder` to take effect.
    pub restart_required: bool,
    /// Non-fatal problems; an unsupported carrier names its reason here.
    pub diagnostics: Vec<String>,
}
