#![allow(unused_imports, unused_macros)]
use super::*;

/// The plan and 3D (spatial) vendor snapshots installed by one pass.
///
/// `selected` is the snapshot currently published to the application and the
/// render session. The host switches between `plan` (2D/plan views) and
/// `spatial` (3D camera views) when the viewport's projection mode changes.
#[derive(Default)]
pub(crate) struct VendorViewStores {
    pub(crate) plan: Option<Arc<cad_app::vendor::VendorRepresentationStore>>,
    pub(crate) spatial: Option<Arc<cad_app::vendor::VendorRepresentationStore>>,
    pub(crate) selected: Option<Arc<cad_app::vendor::VendorRepresentationStore>>,
}

/// Clone handle over the shared host orchestration state.
#[derive(Clone)]
pub struct HostCore {
    pub controller: Rc<RefCell<HostController>>,
    pub render: RenderSessionHandle,
    pub options: HostOptions,
    pub files: Rc<dyn PlatformFiles>,
    pub config_store: Rc<dyn ConfigStore>,
    pub surface: Rc<dyn SurfaceSource>,
    /// The host's font/image installation strategy (see [`HostResources`]).
    pub resources: Rc<dyn HostResources>,
    pub capabilities: HostCapabilities,
    pub(crate) viewer_config: Rc<RefCell<ViewerConfigStore>>,
    pub(crate) canvas_metrics: Rc<Cell<CanvasMetrics>>,
    pub(crate) metrics_revision: Rc<Cell<u64>>,
    pub(crate) full_dirty: Rc<Cell<bool>>,
    pub(crate) navigation_dirty: Rc<Cell<bool>>,
    pub(crate) config_dirty: Rc<Cell<bool>>,
    pub(crate) status_dirty: Rc<Cell<bool>>,
    /// Last published raw backend state, so a lifecycle/actual-backend change
    /// yields a `HostUpdates.backend` delta even when every other dirty flag is
    /// clear. `None` until the first publication.
    pub(crate) last_backend: Rc<RefCell<Option<RenderBackendState>>>,
    /// A picker/read is in flight (analogous to the old `pending_open`).
    pub(crate) open_pending: Rc<Cell<bool>>,
    /// The drawing captured when an open attempt began, so a superseded result
    /// is discarded.
    pub(crate) open_guard: Rc<RefCell<Option<Arc<DrawingDatabase>>>>,
    /// Set by `CancelLoading`; a delivery that arrives afterwards is discarded
    /// rather than installed (mirrors the old `pending_read.cancelled`).
    pub(crate) open_abort: Rc<Cell<bool>>,
    /// The platform target of the open in flight, retained until the async import
    /// publishes so the source-overwrite guard arms against the real handle.
    pub(crate) open_target: Rc<RefCell<Option<FileTarget>>>,
    /// A localized open failure delivered by the platform.
    pub(crate) open_failure: Rc<RefCell<Option<String>>>,
    /// Whether an open-cancel event was delivered this tick.
    pub(crate) open_cancelled: Rc<Cell<bool>>,
    /// Whether the open funnel graded a cancel/failure status this gesture/tick,
    /// so the generic "completed" must not overwrite it.
    pub(crate) open_status_graded: Rc<Cell<bool>>,
    /// A document open is presenting (bytes delivered, import/presentation).
    pub(crate) presenting_open: Rc<Cell<bool>>,
    /// A save dialog is in flight.
    pub(crate) save_pending: Rc<Cell<bool>>,
    /// Whether the current authoritative document finished its open pipeline
    /// (ADR-0030 D9): the vendor pass settled and the derived snapshot is
    /// installed.
    ///
    /// Deliberately separate from [`Self::loading`]: a vendor decode/apply pass is
    /// **not** a loading state (NEW/OPEN stay available so the user can cancel or
    /// switch files), but the writing funnels (`SAVE`/`EXPORT`/`PLOT`) must wait
    /// for it. Defaults to `true`: a published/blank document is ready until a
    /// vendor pass starts. Carriers flip it on the owner thread
    /// ([`Self::set_document_ready`]).
    pub(crate) document_ready: Rc<Cell<bool>>,
    /// A completed save interaction, awaiting export.
    pub(crate) pending_save: Rc<RefCell<Option<PendingSave>>>,
    /// The writer a typed `EXPORT <TOKEN>` forced for the save interaction that
    /// is in flight (a connector registry key). `None` for a bare `EXPORT` and
    /// for every other purpose: the chosen target's extension is then the only
    /// dispatch authority. Consumed by the one `SaveExport` poll it belongs to.
    pub(crate) pending_export_format: Rc<RefCell<Option<&'static str>>>,
    /// Whether the in-flight `SavePurpose::Plot` interaction is a **current-frame
    /// capture** (`CAPTURE`) rather than a vector plot. It lets the one save
    /// funnel keep its existing purpose/filter while choosing the capture writer
    /// and the `capture.*` status wording; consumed by the same poll.
    pub(crate) pending_capture_only: Rc<Cell<bool>>,
    /// Path of the drawing being opened (or already open), used to resolve its
    /// sibling raster images. Armed only on a **successful** open.
    pub(crate) drawing_path: Rc<RefCell<Option<PathBuf>>>,
    /// The platform target of the **successfully opened** source drawing.
    ///
    /// Mirrors [`cad_platform::PlatformFiles::set_source`] on the host side so
    /// the save funnel can apply a platform-independent, normalized
    /// path/name equality backstop (the web has no filesystem identity and
    /// Android has only a SAF URI). Cleared by New; replaced only on a
    /// successful open.
    pub(crate) source_target: Rc<RefCell<Option<FileTarget>>>,
    /// The carrier's native document archive (ADR-0037 D1/D16).
    ///
    /// `None` on a carrier that cannot decode/encode `.ymodel`. The open funnel
    /// then refuses a `.ymodel` target **by name** (`unsupported-runtime:
    /// ymodel`) instead of feeding archive bytes to a connector importer, and
    /// the save funnel refuses the native save the same way. Carrier-owned: the
    /// shared layers may not link `cad-store-zip` (architecture gate), so the
    /// implementation arrives as a trait object.
    pub(crate) archive: Rc<RefCell<Option<Arc<dyn DocumentArchive>>>>,
    /// The cross-drawing page-setup import/list state (`PSETUPIN LIST|FROM`).
    pub(crate) page_setup_import: Rc<RefCell<crate::page_setup_import::PageSetupImportStore>>,
    /// The carrier's recovery-snapshot store (ADR-0037 D12).
    ///
    /// `None` on a carrier with no durable private directory (browser, Android
    /// SAF): the host then writes no snapshot at all rather than inventing a
    /// place for one.
    pub(crate) persistence: Rc<RefCell<Option<Arc<dyn cad_platform::Persistence>>>>,
    /// Timing / one-report-per-document state for the recovery writer.
    pub(crate) recovery: Rc<RefCell<RecoveryState>>,
    /// The monotonic clock the recovery interval is measured against. Separate
    /// from [`Self::hover_now`] only so the two timing contracts can be driven
    /// independently; production installs the same `Instant::now` in both.
    pub(crate) recovery_now: Rc<dyn Fn() -> Instant>,
    /// Last semantic status update.
    pub(crate) last_status: Rc<RefCell<Option<StatusMessage>>>,
    /// Last raster-image loading outcome, surfaced by the diagnostics drawer.
    pub(crate) last_image_report: Rc<RefCell<Option<cad_platform::images::ImageLoadReport>>>,
    /// The normalised image-key set the last `install_images` pass ran for.
    ///
    /// A committed edit that changes this set (an `IMAGEATTACH`, an erase or an
    /// undo) reloads images without a reopen; an unchanged set never decodes
    /// again. Cleared with a document replacement so the next command rechecks.
    pub(crate) last_image_keys: Rc<RefCell<std::collections::BTreeSet<cad_resources::ResourceKey>>>,
    /// Last shaping-font loading outcome (the real per-face report), surfaced by
    /// the read-only Font Manager and the diagnostics drawer.
    ///
    /// Document-scoped: cleared when the authoritative document is replaced.
    pub(crate) last_font_report: Rc<RefCell<Option<cad_platform::fonts::FontLoadReport>>>,
    /// The real load that produced the currently installed font engine.
    ///
    /// Engine-scoped and deliberately kept across a document replacement: the
    /// installed engine is host-wide, so a document that reuses it must still be
    /// able to publish the faces that were actually loaded instead of an empty
    /// report (or invented rows).
    pub(crate) engine_font_report: Rc<RefCell<Option<cad_platform::fonts::FontLoadReport>>>,
    /// The real terminal snapshot of a *synchronous* deliver (no worker): the
    /// opened entity count or the original failure. Composed by
    /// [`Self::import_snapshot`] under the real async snapshot; cleared by a new
    /// open attempt. Reuses the shared `ImportProgressSnapshot` type.
    pub(crate) sync_terminal: Rc<RefCell<Option<ImportProgressSnapshot>>>,
    /// Monotonic Host open-attempt id; bumped by every `begin_open_attempt`.
    /// Scopes the snapshot to the current attempt so an old terminal never masks
    /// a new picker/read/sync deliver.
    pub(crate) open_attempt: Rc<Cell<u64>>,
    /// The attempt id for which a real async job was actually started. The
    /// controller's retained async snapshot is only eligible when this equals the
    /// current [`Self::open_attempt`].
    pub(crate) async_report_attempt: Rc<Cell<Option<u64>>>,
    /// The latest admitted drawing-edit receipt, handed to the render session
    /// by the next post-commit sync. `None` when the last confirm created no
    /// incremental transition (or it was already published).
    pub(crate) pending_edit: Rc<RefCell<Option<cad_app::render_scene::DrawingEditReceipt>>>,
    /// Render-publication batch depth (`0` = publishing normally).
    ///
    /// A caller that applies N inputs in one tick brackets them with
    /// [`Self::begin_render_batch`] / [`Self::end_render_batch`], so every
    /// business step still runs in order but the derived render publication
    /// (overlay clones/fingerprints/content advances/worker submissions) runs
    /// once for the whole batch.
    pub(crate) render_batch: Rc<Cell<u32>>,
    /// Plan and 3D vendor snapshots for the current pass (selected by the
    /// viewport's 2D/3D mode).
    pub(crate) vendor_views: Rc<RefCell<VendorViewStores>>,
    /// Edit receipt stashed while a render batch is open.
    ///
    /// A post-commit sync inside the batch cannot publish immediately, but the
    /// incremental append hint must not be lost: it is retained here and handed
    /// to the single flush at depth 0. `None` after every flush.
    pub(crate) deferred_edit: Rc<RefCell<Option<cad_app::render_scene::DrawingEditReceipt>>>,
    /// Whether the last confirmation supplied an admitted edit receipt to the
    /// render sync. Contract-test observation only; never read by behaviour.
    #[cfg(test)]
    pub(crate) last_edit_receipt_for_test: Rc<Cell<bool>>,
    /// Per-instance pointer navigation state.
    pub(crate) navigation: Rc<NavInner>,
    /// Concept-domain sticky face inference (the plane a drawing capture's
    /// points project onto). Session state; never persisted.
    pub(crate) face_inference: Rc<RefCell<Option<crate::input::FaceInference>>>,
    /// Transient hover state feeding `OverlayInputs::hovered` (ADR-0012 §10 S2).
    pub(crate) hover: Rc<HoverState>,
    /// Transient selection-cycling state (`SELECTIONCYCLING`): the live
    /// `Shift+Space` step and the hover overlap size, both from the real
    /// multi-candidate pick. Never persisted, never a second source.
    pub(crate) selection_cycle: Rc<SelectionCycleState>,
    /// The last pointer position in canvas-local logical pixels, feeding the
    /// renderer's pointer-cursor overlay (the crosshair + pickbox). `None` until
    /// the pointer is on the surface and after it leaves or cancels; it is pure
    /// session state and never touches the database, the revision or the history.
    pub(crate) cursor_logical: Rc<Cell<Option<[f64; 2]>>>,
    /// The monotonic clock the hover dwell is measured against. Defaults to
    /// `Instant::now` on every target; host tests install a fake to drive the
    /// dwell deterministically (no timer thread exists).
    pub(crate) hover_now: Rc<dyn Fn() -> Instant>,
    /// Diagnostics from reading the config / preference files at startup.
    pub(crate) startup_diagnostics: Rc<RefCell<Vec<String>>>,
    /// The durable renderer backend preference: `Some("auto"|"vulkan"|"dx12")`
    /// once the user chose one, `None` before that (the wire default is `auto`).
    ///
    /// It deliberately lives **outside** the `ViewerConfig` schema: the graphics
    /// backend is renderer state, not viewer configuration, and the closed
    /// allowed-path projection cannot carry it. The value is re-read at startup
    /// and merged back into every preference write (see
    /// `HostCore::persist_preference`), so an unrelated setting write can never
    /// drop it, and the host's presenter construction — which reads the same
    /// preference file — sees exactly what the Options dialog wrote.
    pub(crate) wgpu_backend: Rc<RefCell<Option<String>>>,
    /// The five host-owned appearance/navigation preferences (`theme`,
    /// `navbarVisible`, `navvcubeDisplay`, `viewCubeIn2d`, `viewCubeIn3d`).
    ///
    /// Like [`Self::wgpu_backend`] they are root-level `preference.json` leaves
    /// outside the `ViewerConfig` schema; the host re-emits them on every
    /// preference write (`HostCore::persist_preference`) so an unrelated write
    /// can never drop them. `None` = the user never chose one, which is the
    /// documented default.
    pub(crate) root_preferences: Rc<RefCell<crate::settings_root::RootPreferences>>,
    /// The durable recent-drawings list (root `recentFiles` array).
    ///
    /// User data, not an Options setting: it is outside the `ViewerConfig`
    /// schema and [`crate::HOST_ALLOWED_PATHS_JSON`], seeded from the preference
    /// document at startup and re-emitted on every preference write so an
    /// unrelated setting change cannot drop it. One entry is recorded only after
    /// a **successful** open; a real clear drops the leaf.
    pub(crate) recent_files: Rc<RefCell<Vec<crate::recent::RecentEntry>>>,
    /// The durable runtime command aliases (root `commandAliases` object).
    ///
    /// User vocabulary, not an Options setting: seeded from the preference
    /// document at startup and re-emitted on every preference write so an
    /// unrelated setting change cannot drop it. `ALIASEDIT ADD|REMOVE` is the only
    /// writer; the session validates each row against the command table.
    pub(crate) command_aliases: Rc<RefCell<std::collections::BTreeMap<String, String>>>,
    /// The bounded P3 request queue. Admission/identity/ordering live in the
    /// engine; the host only drives it through `dispatch_immediate`.
    pub(crate) queue: Rc<RequestQueue>,
    /// The registered "queue became non-empty" callback. Invoked only after every
    /// queue borrow is released, and only to schedule (never to pump).
    pub(crate) request_waker: Rc<RefCell<Option<RequestWaker>>>,
    /// Independent host document epoch: incremented only when the authoritative
    /// document is actually replaced (never on edits/tools/camera).
    pub(crate) document_epoch: Rc<Cell<u64>>,
    /// The last authoritative drawing seen, compared by real `Arc` identity plus
    /// document identity so an address reuse is not mistaken for "unchanged".
    pub(crate) last_document: Rc<RefCell<Option<Arc<DrawingDatabase>>>>,
    /// Re-entrancy guard: a nested `pump` returns `Busy`.
    pub(crate) pump_active: Rc<Cell<bool>>,
    /// The monotonic millisecond clock used to enforce the pump time budget.
    /// Native hosts install a real `PumpClock`; wasm hosts must inject one (there
    /// is no platform clock), and pump with pending work refuses without a clock.
    pub(crate) request_clock: Rc<RefCell<Option<RequestClock>>>,
    /// Guard while a clock callback is being sampled, so a re-entrant
    /// `pump`/`dispatch`/`submit`/`set_request_clock` sees `Busy`.
    pub(crate) clock_sampling: Rc<Cell<bool>>,
    /// Guard while a public synchronous entry (`command`/`execute`/`dispatch`)
    /// runs, so a platform service callback cannot re-enter and jump the queue.
    pub(crate) sync_active: Rc<Cell<bool>>,
    /// Bounded engine event ring shared with adapters (P4).
    pub(crate) events: Rc<EventRing>,
    /// Per accepted queued request: its reserved trace permit and trace
    /// metadata. Removed when the request finishes (executed) or when its
    /// superseded completion is polled.
    pub(crate) permits: Rc<RefCell<p4::PermitMap>>,
    /// The single actual command trace collected while a request runs; drained
    /// into events by [`p4`] after the business call returns.
    pub(crate) pending_trace: Rc<RefCell<Vec<RawCommandTrace>>>,
    /// Last observed selection refs, for real `SelectionChanged` diffs.
    pub(crate) last_selection: Rc<RefCell<Vec<SelectionRef>>>,
    /// Monotonic selection revision, bumped only on a real refs change.
    pub(crate) selection_revision: Rc<Cell<u64>>,
    /// Last observed tool generation, for real `ToolChanged` diffs.
    pub(crate) last_tool_generation: Rc<Cell<u64>>,
    /// Typed, bounded command echo (observational only; never an input path).
    pub(crate) command_log: Rc<RefCell<crate::command_log::CommandLog>>,
}
/// RAII flag guard: sets the flag on construction and clears it on drop,
/// including on panic/unwind.
pub(crate) struct ActiveGuard<'a> {
    flag: &'a Cell<bool>,
}
impl<'a> ActiveGuard<'a> {
    pub(crate) fn new(flag: &'a Cell<bool>) -> Self {
        flag.set(true);
        Self { flag }
    }
}
impl Drop for ActiveGuard<'_> {
    fn drop(&mut self) {
        self.flag.set(false);
    }
}
impl HostCore {
    /// Open a render-publication batch.
    ///
    /// While a batch is open, [`Self::sync_render_with_edit`] still installs the
    /// interaction tolerance (so every input reads the same pickbox/snap policy)
    /// but defers the actual render publication. Every open must be closed with
    /// [`Self::end_render_batch`]; the depth is counted, so nested brackets are
    /// safe.
    pub fn begin_render_batch(&self) {
        self.render_batch
            .set(self.render_batch.get().saturating_add(1));
    }

    /// Close a render-publication batch and flush at depth 0.
    ///
    /// Unconditional: the depth is always decremented and the outermost close
    /// always publishes (with any stashed edit receipt). The real flush error is
    /// returned rather than hidden, and the stashed receipt is consumed either
    /// way so a later batch cannot replay it.
    pub fn end_render_batch(&self) -> CadResult<()> {
        let depth = self.render_batch.get().saturating_sub(1);
        self.render_batch.set(depth);
        if depth > 0 {
            return Ok(());
        }
        let edit = self.deferred_edit.borrow_mut().take();
        self.sync_render_with_edit(edit.as_ref())
    }

    /// The current render-publication batch depth (`0` outside a batch).
    pub fn render_batch_depth(&self) -> u32 {
        self.render_batch.get()
    }

    /// Take the vendor records copied by the last successful import.
    ///
    /// The owner tick is the only caller: it stages them into the WebView pass.
    /// `Some([])` is a new document with no vendor objects (the caller clears the
    /// previous pass); `None` means no document was published since the last call.
    pub fn take_vendor_records(&self) -> Option<Vec<VendorRecord>> {
        self.controller.borrow_mut().take_vendor_records()
    }

    /// Take the vendor semantics rows a `.ymodel` open owes one `YANS` pass
    /// (ADR-0030 D8). `None` means this document has no such pass.
    pub fn take_vendor_semantics(&self) -> Option<Vec<serde_json::Value>> {
        self.controller.borrow_mut().take_vendor_semantics()
    }

    /// Persist one validated import-time `YANE` batch on the document slot.
    ///
    /// The controller resolves source handles to entity ids; this wrapper only
    /// marshals to the owner thread. Errors are stable `vendor.semantics.*` /
    /// `vendor.*` strings, never an empty success.
    pub fn apply_vendor_semantics(&self, rows: Vec<serde_json::Value>) -> Result<usize, String> {
        self.controller.borrow_mut().apply_vendor_semantics(rows)
    }

    /// Install the vendor derived-representation snapshot and invalidate the
    /// scene when it changed. Display-only: `cad-db` is never touched.
    ///
    /// Kept as the single-snapshot API (tests and carriers without a spatial
    /// view). A non-`None` value installs the plan snapshot and clears any
    /// spatial snapshot; `None` clears both.
    pub fn set_vendor_representations(
        &self,
        store: Option<Arc<cad_app::vendor::VendorRepresentationStore>>,
    ) {
        if store.is_none() {
            self.set_vendor_view_representations(None, None);
        } else {
            self.set_vendor_view_representations(store, None);
        }
    }

    /// Install the plan and world-space 3D snapshots for one settled pass.
    ///
    /// The selected snapshot is chosen by the active viewport's projection
    /// mode; the 3D mode falls back to the plan snapshot when the plugin did
    /// not supply a spatial view (older plugin or an unsupported class set).
    pub fn set_vendor_view_representations(
        &self,
        plan: Option<Arc<cad_app::vendor::VendorRepresentationStore>>,
        spatial: Option<Arc<cad_app::vendor::VendorRepresentationStore>>,
    ) {
        // Clearing both snapshots is an explicit state change even when the
        // selected snapshot was already `None` (for example after a failed
        // plugin pass that never installed one): the application and render
        // copies must still be cleared. `sync_vendor_view_representation`
        // compares `(selected, chosen)`, where `(None, None)` means "no
        // change", so the clear has to be published here.
        let clear = plan.is_none() && spatial.is_none();
        {
            let mut views = self.vendor_views.borrow_mut();
            views.plan = plan;
            views.spatial = spatial;
            views.selected = None;
        }
        if clear {
            self.controller
                .borrow_mut()
                .application
                .set_vendor_representations(None);
            self.render.set_vendor_representations(None);
        }
        self.sync_vendor_view_representation();
    }

    /// Re-check the viewport's 2D/3D mode and publish the matching snapshot.
    ///
    /// Called after every vendor pass and from the post-command render sync, so
    /// switching between the plan and 3D camera swaps the derived geometry
    /// without re-running the plugin. A changed snapshot advances the render
    /// input (and the `SceneVersion` revision) exactly like a new pass.
    pub(crate) fn sync_vendor_view_representation(&self) {
        let is_3d = {
            let c = self.controller.borrow();
            c.application
                .workspace
                .viewports
                .get(&c.viewport_id)
                .is_some_and(|viewport| {
                    viewport.view_mode.kind() == cad_app::ProjectionKind::ThreeD
                })
        };
        let chosen = {
            let views = self.vendor_views.borrow();
            if is_3d {
                views.spatial.clone().or_else(|| views.plan.clone())
            } else {
                views.plan.clone()
            }
        };
        let changed = {
            let mut views = self.vendor_views.borrow_mut();
            let same = match (&views.selected, &chosen) {
                (Some(current), Some(next)) => Arc::ptr_eq(current, next),
                (None, None) => true,
                _ => false,
            };
            if same {
                false
            } else {
                views.selected = chosen.clone();
                true
            }
        };
        if changed {
            // Display and measurement/query share one snapshot. The application
            // copy is what `AREA OBJECT` and selection properties read; the
            // render session keeps the same `Arc`.
            self.controller
                .borrow_mut()
                .application
                .set_vendor_representations(chosen.clone());
            self.render.set_vendor_representations(chosen);
        }
    }
}
/// The initial controller selected by [`HostOptions::document_at_start`].
///
/// Production hosts start with no document at all (the start page); tests and
/// headless fixtures keep the historical synthetic demo, and `Blank` is the
/// explicit "real empty untitled drawing" option.
pub(crate) fn initial_controller(options: &HostOptions) -> CadResult<HostController> {
    match options.document_at_start {
        StartDocument::Empty => HostController::with_no_document(options.size),
        StartDocument::Blank => HostController::with_blank_document(options.size),
        StartDocument::Demo => HostController::with_demo_document(options.size),
    }
}
