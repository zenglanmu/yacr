//! Save-time collection of the external resources a `.ymodel` can carry
//! (ADR-0040 D9/D10/D13).
//!
//! Three kinds of asset can be packed into an archive so one file is
//! self-contained: shapes/fonts the drawing names, the source bytes of its
//! external references, and the rasters its `IMAGE` entities point at.
//!
//! The split of responsibility is ADR-0040 D13's: `cad-db` only persists bytes
//! that were already decided, and this module is the **I/O** half — it resolves
//! names through the host's effective font/image directories, reads the files,
//! applies the budget and ignores nothing silently. The collected bytes then go
//! through [`cad_app::host::BundledResource`] / `HostController::insert_bundled_resources`
//! into the authoritative database, immediately before the save takes its
//! snapshot.
//!
//! # Rules this module owns
//!
//! * **budget** (D10): one entry ≤ 32 MiB, one save ≤ 64 MiB. An over-budget or
//!   unreadable entry is skipped and reported, never fatal: the rest of the file
//!   still saves.
//! * **keys** (D1): `<sha256(bytes) 前 32 hex>.<ext>`, lowercase extension taken
//!   from the resolved file. The digest is computed **here**, from the bytes that
//!   are about to be stored, because a key that disagrees with its bytes is the
//!   one silent corruption path the store cannot repair.
//! * **names** (D4): the row carries the logical reference verbatim — the font
//!   key / `cad:Image.file` spelling / `ExternalReference.name` the document
//!   already uses. A name already bound to different bytes, or a payload already
//!   bound to a different name, is `resource.name_conflict`, not a rewrite.
//! * **missing is explicit**: a name that resolves to nothing, or whose extension
//!   no kind accepts, is reported with its marker instead of being guessed at or
//!   quietly dropped.
//!
//! Nothing here is persisted. The per-save outcome travels on the save status
//! line (D13: writing it into `tables/compat.json` would land it in the *archive
//! being written* and inside that table's 32-row cap).

#![allow(unused_imports, unused_macros)]
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use cad_app::host::resources::BundledResource;
use cad_db::DrawingDatabase;
use cad_domain::ymodel::markers;
use cad_domain::BundledKind;

use crate::*;

#[cfg(test)]
mod status_tests {
    use super::*;

    pub(crate) fn skip(name: &str, reason: &'static str) -> ResourceSkip {
        ResourceSkip {
            kind: BundledKind::Font,
            name: name.to_string(),
            reason,
        }
    }

    #[test]
    fn byte_totals_read_like_the_dialog_and_never_as_raw_counts() {
        assert_eq!(human_bytes(0), "0 B");
        assert_eq!(human_bytes(64), "64 B");
        assert_eq!(human_bytes(1023), "1023 B");
        assert_eq!(human_bytes(1024), "1 KB");
        assert_eq!(human_bytes(1536), "1.5 KB");
        // 1.4 MiB exactly: the value the save dialog shows for the same bytes.
        assert_eq!(human_bytes(1_468_006), "1.4 MB");
        assert_eq!(human_bytes(64 * 1024 * 1024), "64 MB");
        // Three digits drop the decimal instead of rounding to "100.0".
        assert_eq!(human_bytes(1024 * 1024 * 150), "150 MB");
    }

    /// (a) Nothing embedded, nothing skipped: `is_empty()` is what the save
    /// funnel guards on, so that save keeps the ordinary `save.exported_ymodel`
    /// status — no extra text at all (pinned at the host level too).
    #[test]
    fn an_empty_report_is_empty_so_the_ordinary_status_stays() {
        let report = ResourceReport::default();
        assert!(report.is_empty());
        assert_eq!(
            report.diagnostic_line("plan.ymodel", None),
            "resource.embedded: path=plan.ymodel embedded=0 bytes=0 skipped=0"
        );
    }

    /// (b) A clean embed: only the catalog sentence, no machine detail.
    #[test]
    fn a_clean_embed_is_one_catalog_sentence() {
        let report = ResourceReport {
            embedded: 2,
            bytes: 1_468_006,
            ..ResourceReport::default()
        };
        assert!(!report.is_empty());
        assert_eq!(
            report.status_text("plan.ymodel", None),
            "save.embed.report count=2 size=1.4 MB"
        );
    }

    /// (c) A skip: the second catalog sentence plus the marker detail, in that
    /// order (the human line is never replaced by the diagnostic).
    #[test]
    fn a_skipped_resource_adds_the_second_sentence_and_the_detail() {
        let report = ResourceReport {
            embedded: 2,
            bytes: 1_468_006,
            skipped: vec![skip("absent.ttf", markers::RESOURCE_UNAVAILABLE)],
            failure: None,
        };
        assert_eq!(
            report.status_text("plan.ymodel", None),
            "save.embed.report count=2 size=1.4 MB; \
             save.embed.report_skipped count=1; \
             resource.embedded: path=plan.ymodel embedded=2 bytes=1468006 skipped=1 \
             skip=absent.ttf:resource.unavailable"
        );
    }

    /// (d) A refused document write with nothing embedded: the human line still
    /// leads, and the failure is in the detail.
    #[test]
    fn a_failure_reports_the_empty_embed_plus_the_reason() {
        let report = ResourceReport {
            failure: Some("resource.name_conflict: arial.ttf is bound elsewhere".to_string()),
            ..ResourceReport::default()
        };
        assert!(!report.is_empty(), "a failure alone must reach the status");
        assert_eq!(
            report.status_text("plan.ymodel", None),
            "save.embed.report count=0 size=0 B; \
             resource.embedded: path=plan.ymodel embedded=0 bytes=0 skipped=0 \
             failed=resource.name_conflict: arial.ttf is bound elsewhere"
        );
    }

    /// A stale recovery snapshot is a save warning of its own: embedding must not
    /// swallow it, so it rides the detail line even with no skip.
    #[test]
    fn a_stale_recovery_warning_keeps_its_detail_line() {
        let report = ResourceReport {
            embedded: 1,
            bytes: 12,
            ..ResourceReport::default()
        };
        assert_eq!(
            report.status_text("plan.ymodel", Some("recovery.discard_failed")),
            "save.embed.report count=1 size=12 B; \
             resource.embedded: path=plan.ymodel embedded=1 bytes=12 skipped=0 \
             recovery_error=recovery.discard_failed"
        );
    }
}
mod resource_budget_entry_bytes;
mod ymodel_resource_preview;
pub(crate) use resource_budget_entry_bytes::{
    bare_file_name, catalog_message, extension_of, sha256_prefix,
};
pub use resource_budget_entry_bytes::{
    human_bytes, ResourceCandidate, ResourcePreview, ResourceReport, ResourceSkip,
    RESOURCE_BUDGET_ENTRY_BYTES, RESOURCE_BUDGET_TOTAL_BYTES,
};
pub(crate) use ymodel_resource_preview::{
    already_embedded, conflicting, font_candidate, image_candidate, readable, resolve_image_path,
    xref_candidate,
};
