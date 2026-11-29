//! Shared host wiring: application + session + one document slot.
//!
//! Spec v2.0 §2.1(4), §4.2, §9: every platform host (Android, Web, CLI)
//! assembles the same core objects and drives them through the same
//! `Application::execute` command path. Hosts own platform I/O (files, GPU,
//! lifecycle); this module owns the business path so hosts cannot drift apart.

use std::sync::Arc;

use cad_connector_acadrust::ImportedDrawing;
use cad_db::{
    transform_geometry, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer,
};
use cad_domain::*;
use cad_measure::{MeasurementEngine, SnapCandidate, SnapTarget};

use crate::{
    AppMode, Application, Command, CommandOutcome, Document, DrawToolKind, InputSnap, SessionState,
    Viewport,
};

mod databases;
mod display_switches;
mod documents;
mod domain;
mod draw_create;
mod draw_intent_map;
mod draw_pick;
mod export_options;
mod import_constraints;
mod mesh;
mod multiple;
mod open_import;
mod properties;
mod render_edit;
mod report_json;
pub mod resources;
mod snapshot;
mod solids;
mod tolerance;
mod vendor_properties;
mod vendor_semantics;

#[cfg(test)]
mod tests;

/// The import report type read via [`HostController::last_import_report`].
pub use cad_connector_acadrust::ImportReport;
/// External-reference loading policy and host file access.
///
/// Re-exported because [`HostController::open_bytes_with_xref`] and
/// [`HostController::begin_async_open_with_xref`] take it: host-side code should
/// not need a direct `cad-connector-acadrust` dependency to pass the policy.
pub use cad_connector_acadrust::XrefOptions;
/// A connector's compatibility report and export result (bytes + report).
pub use cad_connector_core::{CompatReport, ExportOutput};
pub use databases::{
    blank_database, demo_database, snap_candidates_near, snap_candidates_near_uncached,
    snap_candidates_near_with_policy,
};
/// The Save-As export option types (ACIS payload version, DXF container).
///
/// Re-exported so host-side code can name the option types without a direct
/// `cad-connector-acadrust` dependency, exactly like [`XrefOptions`].
pub use export_options::{AcisVersion, DxfTarget, ExportOptions};
pub use mesh::MeshJobPoll;
/// The background solid boolean and mesh job poll results (ADR-0036 / ADR-0061).
pub use solids::SolidBooleanPoll;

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
    last_vendor_records: Vec<crate::VendorRecord>,
    /// Whether a published document has not had its vendor records taken yet.
    /// Set on every publish (even with zero records) so a replacement document
    /// with no vendor objects still clears the previous pass.
    vendor_records_pending: bool,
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
    temporary_identity: u128,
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
    tolerance: TolerancePolicy,
    /// The Save-As export options: ACIS payload version and DXF container.
    ///
    /// Host-set app option, **not** document state (no `cad-db` write, no
    /// revision, no history). See [`HostController::set_export_options`].
    export_options: ExportOptions,
    /// Every commit's [`cad_db::ChangeScope`] accumulated since the last
    /// save/open/close (ADR-0037 D8/D12 Phase 2).
    ///
    /// Plain in-memory host state, never persisted: a save hands this to the
    /// archive writer as the dirty half of D11's entry set, then clears it only
    /// after the bytes are durable ([`HostController::mark_saved`]). A blank or
    /// freshly opened document starts empty, so the first save narrows nothing.
    dirty_scope: cad_db::ChangeScope,
}

impl HostController {
    /// Build a work-mode session with the synthetic demo drawing loaded.
    pub fn with_demo_document(logical_size: [f64; 2]) -> CadResult<Self> {
        let document_id = DocumentId(1);
        let viewport_id = ViewportId(1);
        let mut application = Application::new();
        let drawing = Arc::new(demo_database());
        application.workspace.documents.insert(
            document_id,
            Document {
                id: document_id,
                drawing,
                identity: DocumentIdentity::Temporary(0),
                units: UnitContext::drawing_units(),
                resource_keys: Vec::new(),
                compat: Vec::new(),
                sources: Vec::new(),
                persistence: crate::PersistenceState::untitled(),
            },
        );
        application.workspace.viewports.insert(
            viewport_id,
            Viewport::new(viewport_id, document_id, logical_size),
        );
        Ok(HostController {
            application,
            session: SessionState::new(document_id, AppMode::Work),
            document_id,
            viewport_id,
            last_status: "就绪（内置演示几何，非兼容性声明）".to_string(),
            document_name_hint: "yacr-demo".to_string(),
            last_import_report: None,
            last_vendor_records: Vec::new(),
            vendor_records_pending: false,
            import_manager: crate::tasks::ImportManager::new(document_id),
            pending_open_label: None,
            pending_open_guard: None,
            async_open: None,
            temporary_identity: 0,
            api_prompt: None,
            api_prompt_error: None,
            api_prompt_results: Vec::new(),
            tolerance: TolerancePolicy::default(),
            export_options: ExportOptions::default(),
            dirty_scope: cad_db::ChangeScope::default(),
        })
    }

    /// Start a session-owned draw capture. The UI remains a presenter only.
    pub fn begin_draw_tool(&mut self, kind: DrawToolKind) -> CadResult<()> {
        self.session.begin_draw(kind)
    }

    /// Capture a world point through the active session tool.
    ///
    /// The point is first resolved through [`HostController::resolve_snap`] so
    /// the committed point is the snapped point (ADR 0014 A.2). When there is
    /// no candidate the raw point is used unchanged; a resolution error (for
    /// example a non-finite point) is propagated, never swallowed.
    ///
    /// A click on a step that **accepts** an entity pick is routed to the one pick
    /// path ([`HostController::capture_tool_pick`]): a pick-only step refuses a
    /// miss immediately (no point stored, no step consumed), and DIMANGULAR's mixed
    /// first step keeps the same click as its three-point vertex. Once a
    /// pick-capturing tool is complete the click falls past that routing and is
    /// refused with the "ready; press Enter to confirm" reason, never silently
    /// ignored.
    pub fn capture_tool_point(&mut self, point: Point3) -> CadResult<bool> {
        let resolved = self.resolve_snap(point)?;
        let (point, snap) = match resolved {
            Some(candidate) => (candidate.point, Some(InputSnap::from_candidate(&candidate))),
            None => (point, None),
        };
        if self.capture_tool_pick(point)? {
            return Ok(false);
        }
        // The captured point and the provenance of the pick travel together, so
        // `ID` reports the same coordinate (and the same snap) the preview showed.
        self.session.capture_point_with_snap(point, snap)
    }

    /// Move the active tool preview cursor without advancing its generation.
    ///
    /// Like [`HostController::capture_tool_point`], the stored cursor is the
    /// resolved snap point so the preview and the eventual commit share one
    /// truth (ADR 0014 A.2). For a pending TRIM/EXTEND step it also resolves the
    /// entity under the cursor through the same pick path and publishes it as
    /// [`crate::DrawPreview::candidate`] — presentation feedback for the
    /// follow-up highlight, never a commit source, and `None` when nothing is
    /// under the cursor.
    pub fn move_tool_cursor(&mut self, point: Point3) -> CadResult<()> {
        let point = self.resolve_snap(point)?.map_or(point, |snap| snap.point);
        self.session.move_cursor(point)?;
        // The candidate is resolved for a step that **accepts** a pick, which
        // includes DIMANGULAR's mixed first step: the hover tint then shows the
        // line a click would pick, while a click on empty space still captures the
        // three-point form's vertex.
        let candidate = if self.session.draw_accepts_entity_pick() {
            self.draw_pick_ref(point)?
        } else {
            None
        };
        self.session.set_draw_candidate(candidate);
        Ok(())
    }

    /// Confirm a captured draw through the ordinary command/transaction path.
    /// The capture is cleared only after execution succeeds.
    ///
    /// A successful confirm also advances an armed `MULTIPLE` loop
    /// ([`Self::continue_multiple`]): the same capture is opened again until
    /// `Esc`/`CANCEL`, a failed re-start or the repetition guard.
    pub fn confirm_draw(&mut self) -> CadResult<CommandOutcome> {
        let kind = self.session.draw_kind();
        let intent = self.session.draw_intent()?;
        let selection = self
            .session
            .draw_selection_snapshot()
            .ok_or_else(|| CadError::InvalidInput("no drawing tool is active".into()))?
            .to_vec();
        let command = self.command_for_draw_intent(intent, &selection)?;
        let mut outcome = self.execute(command)?;
        self.session.complete_tool();
        if let Some(kind) = kind {
            if let Some(diagnostic) = self.continue_multiple(kind) {
                outcome.diagnostics.push(diagnostic);
            }
        }
        Ok(outcome)
    }

    /// Confirm a captured draw and return the exact command trace. Tool intent
    /// parsing can fail before a command is entered; an executed command failure
    /// is retained in the returned trace and leaves the capture untouched.
    pub fn confirm_draw_traced(&mut self) -> CadResult<crate::TracedCommandOutcome> {
        let kind = self.session.draw_kind();
        let intent = self.session.draw_intent()?;
        let selection = self
            .session
            .draw_selection_snapshot()
            .ok_or_else(|| CadError::InvalidInput("no drawing tool is active".into()))?
            .to_vec();
        let command = self.command_for_draw_intent(intent, &selection)?;
        let traced = self.execute_traced(command)?;
        if traced.result.is_ok() {
            self.session.complete_tool();
            if let Some(kind) = kind {
                if let Some(diagnostic) = self.continue_multiple(kind) {
                    // The traced outcome is an immutable `Arc`; the named repeat
                    // boundary surfaces through the host's status line instead.
                    self.last_status = diagnostic.message;
                }
            }
        }
        Ok(traced)
    }

    /// The current immutable drawing, for the render/composition pipeline.
    pub fn drawing(&self) -> Option<Arc<DrawingDatabase>> {
        self.application
            .workspace
            .documents
            .get(&self.document_id)
            .map(|d| d.drawing.clone())
    }

    /// Publish an imported drawing into the current document slot.
    ///
    /// The whole imported database is built before this point, so publication is
    /// atomic: a cancelled or failed import never reaches here and can never
    /// partially mutate the session. `stamp` is the identity the caller asserts;
    /// this method does not re-derive it, so a superseded job that somehow
    /// called it would still be rejected by the stamp guard at the call site.
    pub(crate) fn publish_imported(
        &mut self,
        mut imported: ImportedDrawing,
        _stamp: &TaskStamp,
    ) -> CadResult<OpenedDrawing> {
        let vendor_records = std::mem::take(&mut imported.vendor_records);
        let constraint_relations = import_constraints::take_imported_constraints(&mut imported);
        // ADR-0053 D2: the connector names the document's initial interface
        // domain. A connector with no domain mapping leaves the header unnamed,
        // which the reader derives conservatively (never a guessed profile).
        let domain = imported
            .report
            .connector
            .and_then(ApplicationDomain::from_connector);
        imported.database.set_application_domain(domain);
        let opened = OpenedDrawing {
            entities: imported.database.entity_count(),
            completeness_label: imported.report.completeness_label(),
            diagnostics: imported.report.diagnostics.clone(),
        };
        let label = self
            .pending_open_label
            .take()
            .unwrap_or_else(|| self.document_name_hint.clone());
        // Persisted report/provenance rows (ADR-0037 D11/D14).
        let (compat, sources) = report_json::import_rows(&imported.report, &label);
        let document = Document {
            id: self.document_id,
            drawing: Arc::new(imported.database),
            identity: imported.report.identity.clone(),
            units: imported.units,
            resource_keys: Vec::new(),
            compat,
            sources,
            // An import is an untitled document saved later (D3) with revision 0
            // as its import baseline (D2).
            persistence: crate::PersistenceState::imported(),
        };
        self.application
            .workspace
            .documents
            .insert(self.document_id, document);

        // Rebuild everything bound to the previous content identity.
        self.reset_for_new_content();
        self.session.constraint_relations = constraint_relations;
        // After `reset_for_new_content`, which clears the replaced content's scope.
        self.mark_import_metadata_dirty();
        self.document_name_hint = label.clone();
        self.last_import_report = Some(imported.report.clone());
        self.last_vendor_records = vendor_records;
        self.vendor_records_pending = true;
        self.last_status = format!("opened {label}: {}", opened.completeness_label);
        Ok(opened)
    }

    /// Replace the active document with a new, empty drawing.
    ///
    /// Builds the blank database (only layer `"0"`) and installs it in the
    /// single document slot with a fresh temporary identity, then rebuilds every
    /// derived state through [`HostController::reset_for_new_content`] so no undo
    /// record, selection, layer override or active tool can reference the
    /// previous drawing. The previous diagnostics report is dropped too. Hosts
    /// must cancel any UI-side draw capture themselves (the session reset clears
    /// the session tool and selection here).
    ///
    /// **New supersedes an in-flight open**: any running/retained background
    /// import is cancelled and its pending label, guard and UI snapshot are
    /// cleared, so a later `poll_async_open` cannot clobber the fresh drawing.
    ///
    /// The active viewport camera is reset to the deterministic fresh-document
    /// plan view (origin-anchored, [`crate::camera::DEFAULT_ORTHO_SCALE`]) — a
    /// default, not a fabricated fit. It deliberately does **not** use
    /// [`crate::camera::MIN_ORTHO_SCALE`]: a blank drawing must start in a
    /// readable empty model space, and the renderer's anti-aliased line ink uses
    /// world-space floors that a near-degenerate world-per-pixel scale would turn
    /// into a viewport-sized crosshair/pickbox. The returned
    /// [`NewDrawing::has_extent`] is always `false`.
    pub fn new_blank_document(&mut self) -> CadResult<NewDrawing> {
        // Supersede any open before the slot changes.
        self.import_manager.cancel();
        self.pending_open_label = None;
        self.pending_open_guard = None;
        self.async_open = None;

        let drawing = blank_database();
        let entities = drawing.entity_count();
        self.temporary_identity = self.temporary_identity.saturating_add(1);
        let document = Document {
            id: self.document_id,
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Temporary(self.temporary_identity),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        };
        self.application
            .workspace
            .documents
            .insert(self.document_id, document);
        self.reset_for_new_content();
        self.document_name_hint = "untitled".to_string();
        self.last_import_report = None;
        self.last_vendor_records = Vec::new();
        // `Some([])` on the next tick clears any previous vendor pass; a blank
        // document must not leave an old token settleable.
        self.vendor_records_pending = true;
        // Fresh-document default plan view anchored at the origin. This is NOT a
        // fabricated fit: the blank drawing has no extent, so the previous
        // drawing's framing must not linger.
        if let Some(viewport) = self
            .application
            .workspace
            .viewports
            .get_mut(&self.viewport_id)
        {
            let camera = crate::Camera {
                eye: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1000.0,
                },
                target: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                up: Point3 {
                    x: 0.0,
                    y: 1.0,
                    z: 0.0,
                },
                projection: crate::Projection::Orthographic {
                    scale: crate::camera::DEFAULT_ORTHO_SCALE,
                },
            };
            viewport.camera = camera;
            viewport.view_mode = crate::ViewMode2d3d::TwoD { saved: camera };
            viewport.work_plane = crate::xy_work_plane(0.0);
        }
        Ok(NewDrawing {
            entities,
            has_extent: false,
        })
    }

    /// Run one command through the single application entry point.
    ///
    /// `CancelLoading` is intercepted here because file open/cancel is
    /// host-owned I/O: the application layer does not run it (it returns
    /// `Unsupported`). Routing it to [`HostController::cancel_async_open`] lets
    /// the UI's cancel affordance work through the ordinary command path
    /// without changing the application's contract.
    pub fn execute(&mut self, command: Command) -> CadResult<CommandOutcome> {
        if command.id == crate::CommandId::CancelLoading {
            self.cancel_async_open();
            return Ok(CommandOutcome::none());
        }
        let outcome = self.application.execute(&mut self.session, command)?;
        if let Some(changes) = &outcome.changes {
            // One command, one revision span: the scope travels with the
            // published `ChangeSet` (ADR-0037 D8/D12 Phase 2).
            self.dirty_scope.merge(&changes.scope);
        }
        if let Some(diagnostic) = outcome.diagnostics.first() {
            self.last_status = diagnostic.message.clone();
        }
        Ok(outcome)
    }

    /// Execute once and retain a raw trace for the single command actually
    /// entered. The legacy owned-outcome method above remains unchanged.
    pub fn execute_traced(&mut self, command: Command) -> CadResult<crate::TracedCommandOutcome> {
        let command_id = command.id;
        if command_id == crate::CommandId::CancelLoading {
            self.cancel_async_open();
            return Ok(crate::api::traced_command(
                command_id,
                Ok(Arc::new(CommandOutcome::none())),
            ));
        }
        let traced = self
            .application
            .execute_traced(&mut self.session, command)?;
        // Every successful trace (an `Interaction` may enter several commands)
        // and the outer result contribute; merge is a union, so a command that
        // appears in both is counted once.
        for trace in &traced.commands {
            if let Ok(outcome) = &trace.result {
                if let Some(changes) = &outcome.changes {
                    self.dirty_scope.merge(&changes.scope);
                }
            }
        }
        if let Ok(outcome) = &traced.result {
            if let Some(changes) = &outcome.changes {
                self.dirty_scope.merge(&changes.scope);
            }
            if let Some(diagnostic) = outcome.diagnostics.first() {
                self.last_status = diagnostic.message.clone();
            }
        }
        Ok(traced)
    }

    /// Pure getter: the last UI-facing snapshot of the asynchronous open (F01).
    ///
    /// Returns `None` when the controller is genuinely idle (no running job and
    /// no retained terminal state). Reading it dispatches no command, drains no
    /// progress and never publishes a document; hosts call it after
    /// `poll_async_open` to push a progress panel.
    pub fn async_open_snapshot(&self) -> Option<crate::tasks::ImportProgressSnapshot> {
        self.async_open.clone()
    }

    /// The session's active drawing space.
    ///
    /// Pure getter: reading it dispatches no command and mutates nothing. It is
    /// the projection point for a UI that must show the current tab (for
    /// example `cad-ui-core`'s shell state) without reaching into the session.
    pub fn active_space(&self) -> SpaceId {
        self.session.active_space.clone()
    }

    /// Set the session's active drawing layer through the command path.
    ///
    /// Session state only: no transaction, no history. The create commands
    /// validate the layer against the drawing before writing.
    pub fn set_active_layer(&mut self, layer: LayerId) -> CadResult<()> {
        self.execute(Command {
            schema_version: 1,
            id: crate::CommandId::SetActiveLayer,
            document: self.document_id,
            viewport: self.viewport_id,
            payload: crate::CommandPayload::ActiveLayer(layer),
        })?;
        Ok(())
    }

    /// Resolve the `TEXTEDIT` prefill: the picked entity's current string.
    ///
    /// Uses the same [`crate::app_drawing::resolve_text_edit_target`] validator
    /// the command applies at commit time, so the pick-time refusal and the
    /// apply-time refusal name the same cases. Nothing is stored on a refusal.
    fn text_edit_prefill(&self, reference: &SelectionRef) -> CadResult<String> {
        let document = self
            .application
            .workspace
            .documents
            .get(&self.document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let entity =
            crate::app_drawing::resolve_text_edit_target(document.drawing.as_ref(), reference)?;
        // The resolver guarantees a text-bearing entity; the raw stored string
        // is the prefill (no `\P` interpretation in the quick line-edit path).
        crate::selection::editable_text_source(&entity)
            .map(|(text, _)| text.to_string())
            .ok_or_else(|| {
                CadError::Unsupported(format!(
                    "textedit.target_not_text: {} is not a text entity",
                    crate::app_drawing::class_name(&entity.geometry)
                ))
            })
    }

    /// Move a set of selected refs by a world delta in one transaction.
    pub fn move_entities(
        &mut self,
        refs: Vec<SelectionRef>,
        delta: Point3,
    ) -> CadResult<CommandOutcome> {
        self.execute(Command {
            schema_version: 1,
            id: crate::CommandId::MoveEntities,
            document: self.document_id,
            viewport: self.viewport_id,
            payload: crate::CommandPayload::Move { refs, delta },
        })
    }

    /// Trim one target against a boundary in one transaction (spec §3 subset).
    pub fn trim_entity(
        &mut self,
        target: SelectionRef,
        boundary: Vec<SelectionRef>,
        pick_point: Point3,
    ) -> CadResult<CommandOutcome> {
        self.execute(Command {
            schema_version: 1,
            id: crate::CommandId::TrimEntity,
            document: self.document_id,
            viewport: self.viewport_id,
            payload: crate::CommandPayload::Trim {
                target,
                boundary,
                pick_point,
            },
        })
    }

    pub fn status(&self) -> &str {
        &self.last_status
    }

    /// Independent undo/redo availability for the shell to bind to (audit U11).
    ///
    /// This is a pure getter: refreshing button state never dispatches a
    /// command.
    pub fn history_availability(&self) -> crate::HistoryAvailability {
        self.application.history_availability(&self.document_id)
    }

    /// Active measurement preview for the tool panel, if a tool is running.
    ///
    /// Pure getter: it reads `SessionState::measurement_preview()` and never
    /// dispatches a command or advances the tool (audit U04).
    pub fn measurement_preview(&self) -> Option<crate::MeasurementPreview> {
        self.session.measurement_preview()
    }

    /// The live world cursor of the active tool, if any tool is capturing.
    ///
    /// The cursor lives in the tool preview: [`crate::MeasurementPreview::cursor`]
    /// for a measurement tool and [`crate::DrawPreview::cursor`] for a drawing
    /// tool. Both are read here (drawing tools were previously omitted, which
    /// left LINE/CIRCLE/ARC without snap hints). Reading it dispatches no
    /// command.
    fn active_tool_cursor(&self) -> Option<Point3> {
        self.session
            .measurement_preview()
            .and_then(|preview| preview.cursor)
            .or_else(|| {
                self.session
                    .draw_preview()
                    .and_then(|preview| preview.cursor)
            })
    }

    /// Resolve the single object-snap candidate for a raw world point.
    ///
    /// This is the one acquisition entry point used by both tool boundaries
    /// ([`HostController::move_tool_cursor`] and
    /// [`HostController::capture_tool_point`], ADR 0014 A.1–A.3). It reads the
    /// exact same inputs as [`HostController::snap_hints_near_cursor`]: the
    /// viewport's `world_per_px`, the session's active space, the drawing's
    /// [`snap_candidates_near`] set and this session's
    /// [`HostController::tolerance`] policy inside the measurement engine (the
    /// configured object-snap aperture).
    ///
    /// The transform-baked snap targets are cached per scene identity, so a
    /// pointer move does not re-expand the drawing. The full candidate set this
    /// call resolves is recorded as the last move's query; the hint overlay
    /// reuses it for the stored cursor instead of walking the drawing again.
    /// The snapped point itself is stored by the caller, so it stays the single
    /// truth a commit reads.
    ///
    /// `Ok(None)` means only "nothing to snap to": snapping is disabled, the
    /// document or viewport is absent, or no candidate is near the point. A
    /// non-finite point or an unusable `world_per_px` is an explicit
    /// [`CadError::InvalidInput`], never a silent raw-point success.
    pub fn resolve_snap(&self, raw: Point3) -> CadResult<Option<SnapCandidate>> {
        if !raw.x.is_finite() || !raw.y.is_finite() || !raw.z.is_finite() {
            return Err(CadError::InvalidInput("snap cursor must be finite".into()));
        }
        if !self.session.snap_enabled() {
            return Ok(None);
        }
        let Some(viewport) = self.application.workspace.viewports.get(&self.viewport_id) else {
            return Ok(None);
        };
        let world_per_px = viewport.world_per_px();
        if !world_per_px.is_finite() || world_per_px <= 0.0 {
            return Err(CadError::InvalidInput(
                "snap world_per_px must be finite and positive".into(),
            ));
        }
        let Some(document) = self.application.workspace.documents.get(&self.document_id) else {
            return Ok(None);
        };
        let candidates = snap_candidates_near_with_policy(
            document.drawing.as_ref(),
            self.document_id,
            raw,
            world_per_px,
            self.session.active_space.clone(),
            &self.session_tolerance(),
        )?;
        Ok(candidates.into_iter().next())
    }

    /// The world units per logical pixel of the active viewport camera.
    ///
    /// Returns `None` when the viewport is missing or the value is not finite
    /// and positive, so the caller skips snapping rather than feeding a
    /// fabricated tolerance. `Viewport::world_per_px` already floors an
    /// orthographic scale, so this only fails for a genuinely absent viewport.
    fn viewport_world_per_px(&self) -> Option<f64> {
        let world_per_px = self
            .application
            .workspace
            .viewports
            .get(&self.viewport_id)?
            .world_per_px();
        (world_per_px.is_finite() && world_per_px > 0.0).then_some(world_per_px)
    }

    /// Real object-snap candidates under the active tool's world cursor.
    ///
    /// Pure getter (audit U04): it reads the tool preview (measurement **or**
    /// drawing cursor), the drawing and the viewport, resolves the snap
    /// candidates through the shared [`snap_candidates_near`] helper, and never
    /// dispatches a command or writes a database. When snapping is disabled the
    /// explicit empty vector is returned, so the host clears the snap-hint
    /// overlay rather than showing markers that a click would not honour. With
    /// no live cursor (idle, or a tool that has not moved yet) it also returns
    /// the explicit empty vector. A missing viewport likewise yields no hints —
    /// nothing is fabricated.
    ///
    /// The resolved candidate set is the **same one** the pointer move resolved
    /// and stored: [`HostController::resolve_snap`] records it, and this getter
    /// reuses it when the stored cursor (the snapped point) and the scene
    /// identity are unchanged, instead of walking the drawing a second time.
    /// The commit still reads the stored tool point, not this overlay set.
    ///
    /// The renderer independently gates the overlay on `view.overlays.snapHints`,
    /// so a host may call this unconditionally; the early returns only avoid
    /// needless work.
    pub fn snap_hints_near_cursor(&self) -> CadResult<Vec<SnapCandidate>> {
        if !self.session.snap_enabled() {
            return Ok(Vec::new());
        }
        let Some(cursor) = self.active_tool_cursor() else {
            return Ok(Vec::new());
        };
        let Some(world_per_px) = self.viewport_world_per_px() else {
            return Ok(Vec::new());
        };
        let drawing = self.drawing_required()?;
        databases::snap_candidates_for_hint(
            drawing,
            self.document_id,
            cursor,
            world_per_px,
            self.session.active_space.clone(),
            &self.session_tolerance(),
        )
    }

    /// The stable machine key of the current best object-snap candidate, or
    /// `None`.
    ///
    /// ADR 0014 A.7: the status projection derives the current candidate kind
    /// from here. It reuses [`HostController::snap_hints_near_cursor`] — the
    /// same cached hint resolution the overlay consumes — so reading it per
    /// frame never walks the drawing a second time. `None` means there is no
    /// candidate near the active tool's cursor (or no point prompt is active);
    /// the kind is never fabricated, and a genuine resolution failure is
    /// propagated rather than swallowed into a silent `None`.
    pub fn snap_hint_kind(&self) -> CadResult<Option<&'static str>> {
        Ok(self
            .snap_hints_near_cursor()?
            .first()
            .map(|candidate| candidate.kind.as_str()))
    }

    /// Human-facing unit label of the open document, for the status area.
    ///
    /// Unknown units report the spec's "drawing units" default rather than
    /// assuming millimetres (spec §16, audit N01).
    pub fn unit_label(&self) -> &'static str {
        self.application
            .workspace
            .documents
            .get(&self.document_id)
            .map(|d| d.units.label())
            .unwrap_or("drawing units")
    }

    /// The authoritative session mode (Viewer/Work) — the single source the UI
    /// label and affordances must reflect (audit U02).
    pub fn mode(&self) -> AppMode {
        self.session.mode()
    }

    /// Switch the session mode through the command path (audit U02).
    ///
    /// An unconfirmed tool is cancelled, never silently committed, and no
    /// Viewer-incompatible write is performed by the switch itself.
    pub fn set_mode(&mut self, mode: AppMode) -> CadResult<()> {
        self.execute(Command {
            schema_version: 1,
            id: crate::CommandId::SetMode,
            document: self.document_id,
            viewport: self.viewport_id,
            payload: crate::CommandPayload::Mode(mode),
        })?;
        Ok(())
    }

    /// The open document's immutable drawing, or an error when none is loaded.
    fn drawing_required(&self) -> CadResult<&DrawingDatabase> {
        self.application
            .workspace
            .documents
            .get(&self.document_id)
            .map(|d| d.drawing.as_ref())
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))
    }

    /// Full layer-panel projection: database layer table + temporary overrides.
    ///
    /// Pure getter (F03): it never rewrites the DWG layer table and never
    /// dispatches a command.
    pub fn layer_rows(&self) -> CadResult<Vec<crate::layers::LayerRow>> {
        let drawing = self.drawing_required()?;
        Ok(crate::layers::layer_rows(
            drawing,
            &self.session.layer_overrides,
        ))
    }

    /// Layer rows filtered by a case-insensitive name needle (search entry).
    pub fn search_layers(&self, needle: &str) -> CadResult<Vec<crate::layers::LayerRow>> {
        Ok(crate::layers::filter_layer_rows(
            &self.layer_rows()?,
            needle,
        ))
    }

    /// Ordered layer ids matching [`HostController::layer_rows`].
    ///
    /// The UI panel addresses rows by index, so the host passes this list to
    /// `UiHandle::set_layer_state` to keep index→LayerId exact (no lossy cast).
    pub fn layer_ids(&self) -> CadResult<Vec<LayerId>> {
        Ok(self.layer_rows()?.into_iter().map(|row| row.id).collect())
    }

    /// Apply a temporary layer visibility through the command path.
    pub fn set_layer_visible(&mut self, layer: LayerId, visible: bool) -> CadResult<()> {
        self.execute(Command {
            schema_version: 1,
            id: crate::CommandId::ToggleLayer,
            document: self.document_id,
            viewport: self.viewport_id,
            payload: crate::CommandPayload::Layer(layer, visible),
        })?;
        Ok(())
    }

    /// Atomically apply temporary layer visibility values through the command path.
    /// Empty, duplicate, unknown or stale targets are refused without publication.
    pub fn set_layer_visibilities(&mut self, changes: Vec<(LayerId, bool)>) -> CadResult<()> {
        self.execute(Command {
            schema_version: 1,
            id: crate::CommandId::SetLayerVisibilities,
            document: self.document_id,
            viewport: self.viewport_id,
            payload: crate::CommandPayload::LayerVisibilities(changes),
        })?;
        Ok(())
    }

    /// Drop every temporary layer override through the command path.
    pub fn restore_layers(&mut self) -> CadResult<()> {
        self.execute(Command {
            schema_version: 1,
            id: crate::CommandId::RestoreLayers,
            document: self.document_id,
            viewport: self.viewport_id,
            payload: crate::CommandPayload::None,
        })?;
        Ok(())
    }

    /// The current selection set (read-only view).
    pub fn selection(&self) -> &crate::SelectionSet {
        &self.session.selection
    }

    /// Replace the text of the **current single selection** (ADR 0020 amendment
    /// B: the docked panel's editable field).
    ///
    /// The caller never supplies an entity id: the host resolves the current
    /// selection itself, so a stale UI cannot retarget another object. Only
    /// exactly one selected ref is accepted; the command then re-validates that
    /// it is a directly addressable text entity (TEXT, MTEXT or MULTILEADER
    /// text; a block-instance member, compound child, sub-element or any other
    /// geometry is refused by name). One transaction / one undo step; nothing is
    /// written on a refusal. Newlines are converted to `\P` for MTEXT /
    /// MULTILEADER and refused for `AcDbText` (ADR-0021 D4), so the docked panel
    /// and the popup obey the same policy.
    ///
    /// Named refusals: `textedit.selection_empty`, `textedit.selection_multiple`
    /// (with the real count), the command's `textedit.target_missing` /
    /// `textedit.target_not_text` / `textedit.mleader_content_not_text` /
    /// `textedit.newline_text`; the text bound/emptiness refusals come from the
    /// same command.
    pub fn set_selected_text(&mut self, text: &str) -> CadResult<CommandOutcome> {
        let target = match self.session.selection.refs() {
            [] => {
                return Err(CadError::InvalidInput(
                    "textedit.selection_empty: select exactly one TEXT entity to edit".into(),
                ));
            }
            [only] => only.clone(),
            refs => {
                return Err(CadError::InvalidInput(format!(
                    "textedit.selection_multiple: TEXTEDIT edits one TEXT entity, {} are selected",
                    refs.len()
                )));
            }
        };
        self.execute(Command {
            schema_version: 1,
            id: crate::CommandId::TextEdit,
            document: self.document_id,
            viewport: self.viewport_id,
            payload: crate::CommandPayload::TextEdit {
                target,
                text: text.to_string(),
            },
        })
    }

    /// Replace the selection through the command path. Read-only: never writes
    /// the DWG and produces no history entry (F05).
    pub fn set_selection(&mut self, refs: Vec<SelectionRef>) -> CadResult<()> {
        self.execute(Command {
            schema_version: 1,
            id: crate::CommandId::Select,
            document: self.document_id,
            viewport: self.viewport_id,
            payload: crate::CommandPayload::Selection(refs),
        })?;
        Ok(())
    }

    /// Read-only property projection for the current selection.
    pub fn selection_properties(&self) -> CadResult<crate::SelectionProperties> {
        let drawing = self.drawing_required()?;
        let mut properties = crate::SelectionProperties::extract(drawing, &self.session.selection);
        self.append_vendor_property_rows(drawing, &mut properties);
        Ok(properties)
    }

    /// The host-derived target of the popup text editor (ADR-0021 D4).
    ///
    /// Returns the **raw stored string** of the current single selection and
    /// whether its source class treats a line break as a paragraph break
    /// (`AcDbMText` and MULTILEADER text: `true`; `AcDbText`: `false`), or `None`
    /// when the selection is not exactly one directly addressable text-bearing
    /// entity. The popup payload is built from this — the UI never supplies
    /// content, so it cannot write a different object or a different string.
    ///
    /// No content is interpreted here: `\P` is still `\P` and the caller decides
    /// how to present it. A content-less MULTILEADER, a compound (block /
    /// tolerance content), a multi-selection, an instance path and a sub-element
    /// all report `None`.
    pub fn selected_text_edit(&self) -> CadResult<Option<(String, bool)>> {
        let [only] = self.session.selection.refs() else {
            return Ok(None);
        };
        if !only.instance.0.is_empty() || only.sub_element.is_some() {
            return Ok(None);
        }
        let drawing = self.drawing_required()?;
        let Some(entity) = drawing.entity(only.entity) else {
            return Ok(None);
        };
        Ok(crate::selection::editable_text_source(entity)
            .map(|(text, multiline)| (text.to_string(), multiline)))
    }
}
