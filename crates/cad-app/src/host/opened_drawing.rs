#![allow(unused_imports, unused_macros)]
use super::*;

/// Result of a successful drawing open, for status lines and diagnostics.
#[derive(Debug, Clone)]
pub struct OpenedDrawing {
    pub entities: usize,
    pub completeness_label: String,
    pub diagnostics: Vec<Diagnostic>,
}
/// Result of starting a new blank drawing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewDrawing {
    /// Entity count of the fresh drawing (zero for the blank database).
    pub entities: usize,
    /// Whether the drawing has measurable bounds. Always `false` for a blank
    /// drawing, so a caller knows a fit is a documented no-op rather than a
    /// real framing.
    pub has_extent: bool,
}
/// One document session shared by a host and its UI.
pub struct HostController {
    pub application: Application,
    pub session: SessionState,
    pub document_id: DocumentId,
    pub viewport_id: ViewportId,
    /// Last human-facing status derived from a command outcome.
    pub last_status: String,
    /// Name hint for the currently open document.
    pub document_name_hint: String,
    /// Report of the most recent successful open, for diagnostics/CLI.
    pub last_import_report: Option<ImportReport>,
    /// Vendor records copied by the most recent successful import, waiting for
    /// the owner tick to hand them to the WebView plugin pass. Not document
    /// state: empty after the tick takes them, and never written to `cad-db`.
    pub(crate) last_vendor_records: Vec<crate::VendorRecord>,
    /// Whether a published document has not had its vendor records taken yet.
    /// Set on every publish (even with zero records) so a replacement document
    /// with no vendor objects still clears the previous pass.
    pub(crate) vendor_records_pending: bool,
    /// The single current background import (spec F01). Empty until a host
    /// starts an asynchronous open; the synchronous path never uses it.
    pub(crate) import_manager: crate::tasks::ImportManager,
    /// Label for the running asynchronous open, applied on publish.
    pub(crate) pending_open_label: Option<String>,
    pub(crate) pending_open_guard: Option<Arc<DrawingDatabase>>,
    /// Last UI-facing snapshot of the asynchronous open (F01).
    ///
    /// This is a *projection* of [`crate::tasks::AsyncOpenPoll`], updated only
    /// by `begin_async_open` / `cancel_async_open` / `poll_async_open`; the pure
    /// getter [`HostController::async_open_snapshot`] just reads it, so reading
    /// the panel state never drains progress or publishes a document.
    pub(crate) async_open: Option<crate::tasks::ImportProgressSnapshot>,
    /// Monotonic counter for a fresh `DocumentIdentity::Temporary` on each new
    /// blank document, so two New operations never share an identity.
    pub(crate) temporary_identity: u128,
    /// The plugin `Editor` prompt state (see [`crate::plugin_prompt`]).
    pub api_prompt: Option<crate::plugin_prompt::ApiPrompt>,
    pub api_prompt_error: Option<String>,
    pub api_prompt_results: Vec<crate::plugin_prompt::ApiPromptResult>,
    /// The one interaction tolerance policy the live session resolves picks and
    /// snaps with. It is **not** a second tolerance definition: a host derives it
    /// from its effective config via
    /// [`crate::viewer_config::ViewConfig::tolerance_policy`] and installs it with
    /// [`HostController::set_tolerance_policy`]. Left unset it stays
    /// [`TolerancePolicy::default`] (pickbox 3, aperture 12), so historical
    /// geometry and snapping are unchanged; `APERTURE <n>` overlays only the
    /// object-snap aperture, never the pickbox.
    pub(crate) tolerance: TolerancePolicy,
    /// The Save-As export options: ACIS payload version and DXF container.
    ///
    /// Host-set app option, **not** document state (no `cad-db` write, no
    /// revision, no history). See [`HostController::set_export_options`].
    pub(crate) export_options: ExportOptions,
    /// The import limits every open uses (`import.maxMeshEdges`, ADR-0049 D5).
    ///
    /// Host-set policy, **not** document state: the owner installs the effective
    /// preference before an open, and a caller that never sets it
    /// keeps [`crate::import::ImportLimits::default`] — the reader's own budget.
    /// The async worker captures this value when the job starts, so a setting
    /// changed mid-open cannot split one import across two budgets.
    pub import_limits: crate::import::ImportLimits,
    /// Every commit's [`cad_db::ChangeScope`] accumulated since the last
    /// save/open/close (ADR-0037 D8/D12 Phase 2).
    ///
    /// Plain in-memory host state, never persisted: a save hands this to the
    /// archive writer as the dirty half of D11's entry set, then clears it only
    /// after the bytes are durable ([`HostController::mark_saved`]). A blank or
    /// freshly opened document starts empty, so the first save narrows nothing.
    pub(crate) dirty_scope: cad_db::ChangeScope,
}
