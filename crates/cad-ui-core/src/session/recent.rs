//! The `cad_recent_files` / `cad_open_recent` / `cad_open_path` /
//! `cad_set_recent_pinned` wire surface.
//!
//! Recent drawings are **host file data**, not CAD document data and not a
//! drawing command: the browser carriers cannot reopen a past file without a new
//! user gesture, so their adapter refuses by name, and the three names are
//! deliberately absent from `cad_commands` / the typed command table.
//!
//! The answer shape is exactly what the start panel parses:
//! `{ supported, entries, reason }` with `camelCase` rows. A native host answers
//! `supported: true` with its real list (possibly empty); a carrier without the
//! capability answers `supported: false`, an empty list and the stable
//! `unsupported-runtime: <command>` reason. A malformed/absent preference file
//! is an empty list, never a fabricated row.
//!
//! Each row carries `pinned` (camelCase): an older host omits the field and the
//! UI reads that as `false`; this host writes the explicit boolean on every
//! row. Pinning changes the marker and persists it — never the row order, the
//! timestamp or the cap. The command answers the updated real list, so the
//! start panel can redraw from the host's own answer.
//!
//! The same open funnel also serves an **explicit path** the carrier received from
//! the OS (macOS `RunEvent::Opened`) or from the Task Pane file explorer's
//! `cad_open_path` command; that is not a recent row, so it skips the list
//! validation. See [`CadSession::open_path`].

use std::path::Path;

use cad_host::{PathOpenOutcome, RecentEntry};

use super::CadSession;

/// The recent-list command name (also the browser adapter's refusal subject).
pub const RECENT_FILES_COMMAND: &str = "cad_recent_files";

/// The reopen command name.
pub const OPEN_RECENT_COMMAND: &str = "cad_open_recent";

/// The explicit-path open command name (Task Pane file explorer rows).
pub const OPEN_PATH_COMMAND: &str = "cad_open_path";

/// The pin command name: validate one recorded handle and set its marker.
pub const SET_RECENT_PINNED_COMMAND: &str = "cad_set_recent_pinned";

/// Map the explicit-path funnel's outcome onto the host seam's reply.
///
/// `Started` is the only success: the platform read began and the document
/// outcome still arrives through `cad_status`. `Busy` means a save or another
/// load owns the file slot, so the seam answers the stable `open.busy:` refusal
/// instead of dropping the request silently. A platform/import error is
/// returned unchanged.
pub fn open_path_seam_result(outcome: Result<PathOpenOutcome, String>) -> Result<(), String> {
    match outcome? {
        PathOpenOutcome::Started => Ok(()),
        PathOpenOutcome::Busy => Err(
            "open.busy: another save or open owns the file slot; retry once it finishes"
                .to_string(),
        ),
    }
}

/// One recent-drawings answer (`cad_recent_files` and the pin command).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadRecentFiles {
    /// Whether this carrier tracks recents at all.
    pub supported: bool,
    /// The stored rows, newest first (empty on an unsupported carrier).
    pub entries: Vec<RecentEntry>,
    /// The stable reason when `supported` is false, otherwise `None`.
    pub reason: Option<String>,
}

impl CadRecentFiles {
    /// A native carrier's real list (possibly empty; never invented).
    pub fn supported(entries: Vec<RecentEntry>) -> Self {
        Self {
            supported: true,
            entries,
            reason: None,
        }
    }

    /// A carrier that cannot track recents.
    ///
    /// The reason is the one stable marker the chrome already understands for a
    /// missing capability (`unsupported-runtime: <command>`), so a caller never
    /// needs a second vocabulary.
    pub fn unsupported(command: &str) -> Self {
        Self {
            supported: false,
            entries: Vec::new(),
            reason: Some(format!("unsupported-runtime: {command}")),
        }
    }
}

impl CadSession {
    /// The host's real recent-drawings list (newest first, possibly empty).
    ///
    /// Pure read of the durable list the host loaded/recorded; it never touches
    /// the drawing, the revision or the history.
    pub fn recent_files(&self) -> CadRecentFiles {
        CadRecentFiles::supported(self.core.recent_entries())
    }

    /// Reopen one recorded recent drawing by its opaque handle.
    ///
    /// The host validates the handle against its own list (an unknown/crafted
    /// handle is refused, not opened), then starts the ordinary
    /// `begin_open_target` funnel; a real platform failure (missing file, revoked
    /// grant) is returned unchanged. The document is not touched here.
    pub fn open_recent(&self, opaque: &str, display_name: &str) -> Result<(), String> {
        self.core
            .open_recent(opaque, display_name)
            .map_err(|error| super::cad_error_text(&error))
    }

    /// Set one recorded recent drawing's pinned marker and return the updated
    /// real list.
    ///
    /// The host validates the handle against its own durable list (an unknown,
    /// blank or crafted handle is refused without writing), persists the
    /// `recentFiles` array, and rolls the marker back when the write fails. The
    /// row order, `openedAtMs` and the cap are unchanged; the UI sorts pinned
    /// rows first for display.
    pub fn set_recent_pinned(
        &self,
        opaque: &str,
        display_name: &str,
        pinned: bool,
    ) -> Result<CadRecentFiles, String> {
        let entries = self
            .core
            .set_recent_pinned(opaque, display_name, pinned)
            .map_err(|error| super::cad_error_text(&error))?;
        Ok(CadRecentFiles::supported(entries))
    }

    /// Open one explicit filesystem path at runtime (an OS "open with").
    ///
    /// This is the macOS `RunEvent::Opened` seam — the runtime counterpart of the
    /// startup `--open` drawing, on the **same** funnel
    /// ([`cad_host::HostCore::open_path`]): import worker or synchronous install,
    /// xref policy rooted at the drawing's directory, `openedSource` notice and
    /// recent/source bookkeeping. It is **not** a recent-row reopen, so there is no
    /// list validation: the caller owns the path. `Started` means the platform read
    /// began (the document still arrives through `cad_status`); `Busy` means a save
    /// or load already owns the slot and the carrier should retry rather than drop
    /// the user's file. A platform refusal is returned unchanged.
    pub fn open_path(&self, path: &Path) -> Result<PathOpenOutcome, String> {
        self.core
            .open_path(path)
            .map_err(|error| super::cad_error_text(&error))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(name: &str, pinned: bool) -> RecentEntry {
        RecentEntry {
            display_name: name.to_string(),
            opaque: format!("/tmp/{name}"),
            location: Some("/tmp".to_string()),
            opened_at_ms: 1_700_000_000_000,
            pinned,
        }
    }

    #[test]
    fn the_pinned_command_name_is_stable() {
        assert_eq!(SET_RECENT_PINNED_COMMAND, "cad_set_recent_pinned");
        assert_eq!(RECENT_FILES_COMMAND, "cad_recent_files");
        assert_eq!(OPEN_RECENT_COMMAND, "cad_open_recent");
        assert_eq!(OPEN_PATH_COMMAND, "cad_open_path");
    }

    #[test]
    fn the_open_path_seam_maps_started_busy_and_platform_errors() {
        assert_eq!(open_path_seam_result(Ok(PathOpenOutcome::Started)), Ok(()));
        let busy = open_path_seam_result(Ok(PathOpenOutcome::Busy)).expect_err("busy refuses");
        assert!(busy.starts_with("open.busy:"), "{busy}");
        assert_eq!(
            open_path_seam_result(Err("import.failed: unsupported bytes".to_string())),
            Err("import.failed: unsupported bytes".to_string())
        );
    }

    #[test]
    fn the_wire_row_is_camel_case_and_writes_pinned_explicitly() {
        let answer = CadRecentFiles::supported(vec![row("plan.dwg", true), row("site.dxf", false)]);
        let json = serde_json::to_value(&answer).expect("serializable");
        assert_eq!(json["supported"], serde_json::json!(true));
        assert_eq!(json["reason"], serde_json::Value::Null);
        assert_eq!(
            json["entries"][0]["displayName"],
            serde_json::json!("plan.dwg")
        );
        assert_eq!(
            json["entries"][0]["openedAtMs"],
            serde_json::json!(1_700_000_000_000_u64)
        );
        assert_eq!(json["entries"][0]["pinned"], serde_json::json!(true));
        assert_eq!(json["entries"][1]["pinned"], serde_json::json!(false));
    }

    #[test]
    fn an_old_wire_row_without_pinned_reads_as_false() {
        let old = serde_json::json!({
            "displayName": "plan.dwg",
            "opaque": "/tmp/plan.dwg",
            "location": null,
            "openedAtMs": 7_u64,
        });
        let entry: RecentEntry = serde_json::from_value(old).expect("an old row still parses");
        assert!(!entry.pinned);
        let pinned = serde_json::json!({
            "displayName": "plan.dwg",
            "opaque": "/tmp/plan.dwg",
            "location": null,
            "openedAtMs": 7_u64,
            "pinned": true,
        });
        let entry: RecentEntry = serde_json::from_value(pinned).expect("a pinned row parses");
        assert!(entry.pinned);
        // A present non-boolean is a wrong field type and is rejected, never
        // coerced into a pin state.
        let bad = serde_json::json!({
            "displayName": "plan.dwg",
            "opaque": "/tmp/plan.dwg",
            "location": null,
            "openedAtMs": 7_u64,
            "pinned": "yes",
        });
        assert!(serde_json::from_value::<RecentEntry>(bad).is_err());
    }
}
