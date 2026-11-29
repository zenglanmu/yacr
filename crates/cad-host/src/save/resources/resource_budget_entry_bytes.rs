#![allow(unused_imports, unused_macros)]
use super::*;

/// Per-entry budget (ADR-0040 D10): 32 MiB.
pub const RESOURCE_BUDGET_ENTRY_BYTES: u64 = 32 * 1024 * 1024;
/// Per-save total budget (ADR-0040 D10): 64 MiB.
///
/// Deliberately not 256 MiB: the bytes are resident in the database and the write
/// path keeps more than one temporary copy, so a larger cap would make one save
/// peak above half a gigabyte.
pub const RESOURCE_BUDGET_TOTAL_BYTES: u64 = 64 * 1024 * 1024;
/// One external resource the document references, as the host could resolve it.
///
/// `resolved` + `size` describe what a save **would** read; `reason` says why it
/// cannot be embedded (unsupported extension, unreadable). The preview command and
/// the save-time collector share this list, so the dialog's "found / not found"
/// groups and the actual collection can never disagree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceCandidate {
    pub kind: BundledKind,
    /// The logical reference the document uses, verbatim.
    pub name: String,
    /// Where the bytes were found (or would be looked for); diagnostics only.
    pub source: Option<String>,
    /// The file a save would read, `None` when nothing resolved.
    pub resolved: Option<PathBuf>,
    /// Size of the resolved file in bytes (`0` when nothing resolved).
    pub size: u64,
    /// The document already carries this resource (ADR-0040 D5): the bytes are
    /// `cad-db` state, so a save keeps them without reading any file.
    pub embedded: bool,
    /// Why this candidate cannot be embedded, when it cannot.
    pub reason: Option<&'static str>,
}
impl ResourceCandidate {
    /// Whether a save could embed this candidate right now.
    ///
    /// "Found" means the bytes are there **and** the resource can be named
    /// (extension in the kind's allowlist). A file this build cannot name is not
    /// claimable as embeddable, so it stays in the dialog's missing group.
    pub fn found(&self) -> bool {
        // An already-embedded resource is available even when the host file is
        // gone: the document *is* the bytes (D5), so the dialog must not offer it
        // in the "not found" group and claim the save will drop it.
        self.embedded || (self.resolved.is_some() && self.reason.is_none())
    }

    pub(crate) fn unresolved(mut self, reason: &'static str) -> Self {
        self.resolved = None;
        self.size = 0;
        self.reason = Some(reason);
        self
    }
}
/// The answer `cad_ymodel_resource_preview` serves (ADR-0040 D17).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ResourcePreview {
    /// The document's current self-containment flag (D3).
    pub policy: bool,
    /// Every referenced resource, in `font`, `xref`, `image` order.
    pub entries: Vec<ResourceCandidate>,
}
/// One resource this save could not embed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceSkip {
    pub kind: BundledKind,
    pub name: String,
    pub reason: &'static str,
}
/// What one save did with the document's external resources.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ResourceReport {
    /// Resources the archive carries because of this save (already-present keys
    /// included: they are in the file).
    pub embedded: usize,
    /// Their byte total.
    pub bytes: u64,
    /// Everything that could not be embedded, with its stable marker.
    pub skipped: Vec<ResourceSkip>,
    /// The document write refused (a real technical reason). The save still
    /// wrote its file; this says the file does not carry the resources.
    pub failure: Option<String>,
}
impl ResourceReport {
    /// Whether this save has anything to say beyond "saved".
    pub fn is_empty(&self) -> bool {
        self.embedded == 0 && self.skipped.is_empty() && self.failure.is_none()
    }

    pub(crate) fn skip(&mut self, kind: BundledKind, name: &str, reason: &'static str) {
        self.skipped.push(ResourceSkip {
            kind,
            name: name.to_string(),
            reason,
        });
    }

    /// The user-visible status for one save, composed from the i18n catalog keys
    /// (`save.embed.report` always, `save.embed.report_skipped` when anything was
    /// skipped) plus the machine diagnostic.
    ///
    /// The two sentences are produced with [`catalog_message`] — the same
    /// locale-neutral `key arg=value` rendering every host status uses — so the
    /// catalog owns the prose and this crate carries no copy. `size` is a
    /// human-readable total ([`human_bytes`], the same units the save dialog
    /// shows), because the line is read by a person, not parsed.
    ///
    /// The marker detail ([`Self::diagnostic_line`]) is appended **after** the
    /// sentences, and only when it carries something: a skip, a refused document
    /// write, or a recovery snapshot that could not be discarded (a save warning
    /// that must not disappear just because resources were also embedded). A save
    /// that embedded nothing and skipped nothing produces no text at all, so the
    /// ordinary save status is unchanged.
    pub fn status_text(&self, path: &str, recovery: Option<&str>) -> String {
        let count = self.embedded.to_string();
        let size = human_bytes(self.bytes);
        let mut text = catalog_message(
            "save.embed.report",
            &[("count", count.as_str()), ("size", size.as_str())],
        );
        if !self.skipped.is_empty() {
            let skipped = self.skipped.len().to_string();
            text.push_str("; ");
            text.push_str(&catalog_message(
                "save.embed.report_skipped",
                &[("count", skipped.as_str())],
            ));
        }
        if !self.skipped.is_empty() || self.failure.is_some() || recovery.is_some() {
            text.push_str("; ");
            text.push_str(&self.diagnostic_line(path, recovery));
        }
        text
    }

    /// The machine detail of one save: stable dotted markers and `key=value`
    /// pairs, never localized prose.
    ///
    /// Kept verbatim from the first implementation — operators and tests grep for
    /// `resource.embedded:`/`skip=<name>:<marker>` — but it is a **diagnostic**
    /// now, never the user-facing sentence.
    pub fn diagnostic_line(&self, path: &str, recovery: Option<&str>) -> String {
        let mut line = format!(
            "resource.embedded: path={path} embedded={} bytes={} skipped={}",
            self.embedded,
            self.bytes,
            self.skipped.len()
        );
        for skip in &self.skipped {
            line.push_str(&format!(" skip={}:{}", skip.name, skip.reason));
        }
        if let Some(reason) = recovery {
            line.push_str(&format!(" recovery_error={reason}"));
        }
        if let Some(failure) = &self.failure {
            line.push_str(&format!(" failed={failure}"));
        }
        line
    }
}
/// One catalog key and its arguments, rendered exactly like
/// [`crate::HostCore::message`] does: `key arg=value …`.
///
/// No lookup happens here and none can: the catalog lives in `cad-ui-core`, one
/// layer above this crate, and localization is the UI's job. What travels is the
/// stable key plus its interpolation values, which is what every host status in
/// this crate already does (`save.exported_ymodel`, `command.unsupported`, …).
pub(crate) fn catalog_message(key: &str, values: &[(&str, &str)]) -> String {
    let mut text = key.to_string();
    for (name, value) in values {
        text.push(' ');
        text.push_str(name);
        text.push('=');
        text.push_str(value);
    }
    text
}
/// A byte total as a person reads it (`64 B`, `1.5 KB`, `1.4 MB`).
///
/// Binary units with one decimal below 100, mirroring the save dialog's own
/// formatter (`apps/desktop-ui/src/commands/save-embed.ts::formatByteSize`), so
/// the status and the checklist cannot disagree about "how much".
pub fn human_bytes(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64 / 1024.0;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    let number = if value >= 100.0 {
        format!("{}", value.round() as u64)
    } else {
        // `{:.1}` then drop a trailing `.0`: `1.0 MB` reads better as `1 MB`.
        let formatted = format!("{value:.1}");
        formatted
            .strip_suffix(".0")
            .map(str::to_string)
            .unwrap_or(formatted)
    };
    format!("{number} {}", UNITS[unit])
}
/// The `<32 lowercase hex>` prefix of `bytes`' SHA-256 (ADR-0040 D1).
pub(crate) fn sha256_prefix(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(cad_domain::resource::RESOURCE_KEY_HEX_LEN);
    for byte in &digest[..cad_domain::resource::RESOURCE_KEY_HEX_LEN / 2] {
        hex.push_str(&format!("{byte:02x}"));
    }
    hex
}
/// The lowercase extension of `path`, when it has one.
pub(crate) fn extension_of(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase)
}
/// A bare file name (no directory component, not a traversal) or `None`.
///
/// A drawing's font key is a name, not a path; anything with a separator would
/// make the archive depend on the host's file system, so it is not a candidate.
pub(crate) fn bare_file_name(name: &str) -> Option<&str> {
    let trimmed = name.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.split(['/', '\\']).count() != 1
        || trimmed.chars().any(char::is_control)
    {
        return None;
    }
    Some(trimmed)
}
