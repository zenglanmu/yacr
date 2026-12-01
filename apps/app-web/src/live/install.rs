#![allow(unused_imports, unused_macros)]
use super::*;

impl Live {
    /// Build the session over `bytes` and open them.
    ///
    /// The platform surface is reported **before** the session exists: the host's
    /// open funnel validates the canvas metrics against it, and an unmapped surface
    /// is an explicit refusal downstream. Both memory budgets run before the bytes
    /// are handed to the importer, and a refusal leaves nothing installed (the
    /// caller's previous session, if any, is untouched — `start` builds a *new*
    /// one, and an open replaces in place through [`Live::replace_document`]).
    pub fn install(
        render: RenderSessionHandle,
        clock: RequestClock,
        label: &str,
        bytes: &[u8],
        metrics: Metrics,
        heap: &dyn Fn() -> Option<f64>,
    ) -> Result<Self, Failure> {
        let label = label.trim();
        if label.is_empty() {
            return Err(Failure::new(
                STEP_INPUT,
                "open_bytes needs a non-empty label (the source file name)",
            ));
        }
        // Both budgets, before anything is copied or parsed.
        budget::check_input_bytes(label, bytes.len()).map_err(Failure::from_refusal)?;
        budget::check_heap_after_build(label, heap()).map_err(Failure::from_refusal)?;

        let platform = BrowserPlatform::new();
        platform.surface().report(metrics.css, metrics.dpr);
        let started = clock();
        let session = CadSession::from_bytes(
            options(metrics),
            // The browser carrier's real answer: the session performs the SAVE/PLOT
            // export and owns the download (`crate::download`), while the file
            // picker is the page's DOM capability, so the session still reports
            // `canOpen: false` (the TS transport lifts that one and delivers bytes
            // through `open_bytes`).
            platform.host_platform(BROWSER_CAPABILITIES),
            render,
            Rc::clone(&clock),
            // The carrier archive is part of the document descriptor so the host
            // installs it before delivering the bytes: an uploaded `.ymodel` can
            // be the *first* document, not just a replacement (ADR-0037 D16).
            BytesDocument::new(label, bytes).with_archive(crate::ymodel_archive::ZipArchive::new()),
        )
        .map_err(|error| Failure::new(STEP_IMPORT, error.to_string()))?;
        // This is the wasm `dom-canvas` carrier: it has no cast-shadow pass, so
        // the session refuses `SHADOWS CAST ON` by name (native-below accepts).
        session.set_surface_mode(cad_ui_core::session::HostSurfaceMode::DomCanvas);
        install_mesh_modeler(&session);
        let import_ms = (clock() - started).max(0.0);
        session
            .set_canvas_metrics(metrics.css, metrics.dpr)
            .map_err(|message| Failure::new(STEP_VIEWPORT, message))?;
        // Hand the importer's vendor records to the pass exactly once, after the
        // open is known to have succeeded. `Some([])` means "a new document with no
        // vendor objects" and clears any previous pass, so an old token can never
        // settle into this document. The export's own flush announces it.
        let semantics = session.take_vendor_semantics();
        let records = session.take_vendor_records();
        if semantics.is_some() || records.is_some() {
            // The previous document's derived display is not this document's.
            session.set_vendor_representations(None);
        }
        if semantics.is_some() {
            crate::vendor::stage_semantics(semantics);
        } else {
            crate::vendor::stage(records);
        }
        session.set_document_ready(!crate::vendor::is_pending());
        let measured = heap();
        Ok(Self {
            session,
            platform,
            label: label.to_string(),
            bytes: bytes.len(),
            metrics,
            import_ms,
            heap_after_open: measured,
            over_budget: over_budget(label, measured),
            ticks: 0,
            frames: 0,
            waited: 0,
            last_error: None,
            clock,
            popups: PopupSlot::default(),
            input: input::InputState::default(),
        })
    }

    /// Build the session with **no document** (the page carrier's start page).
    ///
    /// The real desktop session is still the only owner: the canvas, the pointer
    /// seam, the command router and the carrier archive are installed exactly as
    /// in [`Live::install`], but no bytes are delivered. `shell_status_json`
    /// omits `canvasSession` and the chrome shows its start panel; the
    /// first `open_bytes` is an ordinary document replacement, not a rebuild.
    pub fn install_empty(
        render: RenderSessionHandle,
        clock: RequestClock,
        metrics: Metrics,
        heap: &dyn Fn() -> Option<f64>,
    ) -> Result<Self, Failure> {
        budget::check_heap_after_build("start page", heap()).map_err(Failure::from_refusal)?;

        let platform = BrowserPlatform::new();
        platform.surface().report(metrics.css, metrics.dpr);
        let started = clock();
        let session = CadSession::from_empty(
            options(metrics),
            platform.host_platform(BROWSER_CAPABILITIES),
            render,
            Rc::clone(&clock),
            Some(crate::ymodel_archive::ZipArchive::new()),
        )
        .map_err(|error| Failure::new(STEP_STATE, error.to_string()))?;
        session.set_surface_mode(cad_ui_core::session::HostSurfaceMode::DomCanvas);
        install_mesh_modeler(&session);
        let import_ms = (clock() - started).max(0.0);
        session
            .set_canvas_metrics(metrics.css, metrics.dpr)
            .map_err(|message| Failure::new(STEP_VIEWPORT, message))?;
        let measured = heap();
        Ok(Self {
            session,
            platform,
            // No document: the descriptor is not published (see
            // `shell_status_json`), and `documentLabel` stays the session's own
            // `None`.
            label: String::new(),
            bytes: 0,
            metrics,
            import_ms,
            heap_after_open: measured,
            over_budget: over_budget("start page", measured),
            ticks: 0,
            frames: 0,
            waited: 0,
            last_error: None,
            clock,
            popups: PopupSlot::default(),
            input: input::InputState::default(),
        })
    }

    /// Replace the open document with `bytes`, in place.
    ///
    /// This is the second open of the one session
    /// ([`CadSession::open_bytes`](cad_ui_core::session::CadSession::open_bytes) →
    /// the host's own `deliver_external_open`), so the device, the presenter, the
    /// platform adapters and the import counter survive. Both budgets run first;
    /// a refusal (or a failed parse) leaves the previous document, its pixels and
    /// its navigation exactly as they were.
    pub fn replace_document(
        &mut self,
        label: &str,
        bytes: &[u8],
        heap: &dyn Fn() -> Option<f64>,
    ) -> Result<(), Failure> {
        let label = label.trim();
        if label.is_empty() {
            return Err(Failure::new(
                STEP_INPUT,
                "open_bytes needs a non-empty label (the source file name)",
            ));
        }
        budget::check_input_bytes(label, bytes.len()).map_err(Failure::from_refusal)?;
        budget::check_heap_after_build(label, heap()).map_err(Failure::from_refusal)?;
        // A pan gesture belongs to the document that was open when it started.
        self.close_pan_inputs();
        let started = self.clock_now();
        self.session
            .open_bytes(label, bytes)
            .map_err(|error| Failure::new(STEP_IMPORT, error.to_string()))?;
        // Same rule as `Live::install`: stage only after the replacement really
        // happened, so a refused open leaves the previous pass (and the previous
        // document) untouched.
        let semantics = self.session.take_vendor_semantics();
        let records = self.session.take_vendor_records();
        if semantics.is_some() || records.is_some() {
            self.session.set_vendor_representations(None);
        }
        if semantics.is_some() {
            crate::vendor::stage_semantics(semantics);
        } else {
            crate::vendor::stage(records);
        }
        self.session
            .set_document_ready(!crate::vendor::is_pending());
        self.import_ms = (self.clock_now() - started).max(0.0);
        self.label = label.to_string();
        self.bytes = bytes.len();
        self.heap_after_open = heap();
        self.over_budget = over_budget(label, self.heap_after_open);
        Ok(())
    }

    /// The clock this module measures with (the session's own request clock).
    fn clock_now(&self) -> f64 {
        (self.clock)()
    }

    /// Refresh the canvas metrics: the session's own metric revision **and** the
    /// platform surface it validates against.
    pub fn set_metrics(&mut self, metrics: Metrics) -> Result<(), Failure> {
        self.platform.surface().report(metrics.css, metrics.dpr);
        self.session
            .set_canvas_metrics(metrics.css, metrics.dpr)
            .map_err(|message| Failure::new(STEP_VIEWPORT, message))?;
        self.metrics = metrics;
        Ok(())
    }

    /// One owner-thread tick, counted.
    pub fn tick(&mut self) -> Result<(), Failure> {
        self.session
            .tick()
            .map_err(|message| Failure::new(STEP_UPLOAD, message))?;
        self.ticks += 1;
        Ok(())
    }

    /// The physical size the presenter must be configured at.
    pub fn physical(&self) -> Result<(u32, u32), Failure> {
        self.metrics
            .physical()
            .map_err(|message| Failure::new(STEP_VIEWPORT, message))
    }

    /// The resident draw batches of the prepared scene, when one is published.
    ///
    /// A real count from the session's own prepared scene; `None` before the first
    /// preparation completes (never `0`, which would claim an empty drawing).
    pub fn batches(&self) -> Option<u64> {
        self.session
            .render_session()
            .current_prepared_scene()
            .map(|scene| scene.base.batch_len() as u64)
    }

    /// The import progress the host reports right now (`prepared`/`total` pages).
    pub fn prepared(&self) -> Option<[u64; 2]> {
        self.session
            .render_session()
            .drawing_progress()
            .map(|(done, total)| [done as u64, total as u64])
    }

    /// Record a failure that must stay visible in the status (a retryable frame
    /// error), without destroying the session.
    pub fn note_failure(&mut self, failure: Failure) {
        self.last_error = Some(failure);
    }

    /// Clear the recorded failure after a step that succeeded.
    pub fn clear_failure(&mut self) {
        self.last_error = None;
    }

    // -- status projections -------------------------------------------------

    /// The frozen `cad_status` snapshot, projected from the authoritative session.
    ///
    /// `backend`/`adapter`/`frame_count` are the presenter's own values: without a
    /// live presenter nothing proves the backend came up. The popup block is the
    /// projected gate state (the session owns no window, so the host projects it).
    pub fn cad_status(&self, present: &PresenterFacts) -> CadStatus {
        let status = self.session.snapshot(
            Some(crate::shell::BACKEND_WEBGL2.to_string()),
            Some(present.adapter.clone()),
            present.presented,
        );
        projected_popup(status, self.popups.current().as_ref())
    }

    /// The whole `cad_status` wire object (`shell_status`).
    pub fn shell_status_json(&self, present: &PresenterFacts) -> String {
        let status = self.cad_status(present);
        // The descriptor names an open drawing. A live start-page session has
        // none, and must not be published as `{"label": ""}`: the chrome keys the
        // start panel on its absence, exactly like a host that never opened a
        // file.
        let carrier = crate::shell::Carrier {
            canvas_session: (!self.label.is_empty()).then(|| crate::shell::CanvasSession {
                label: self.label.clone(),
                batches: self.batches(),
                draws: None,
            }),
        };
        crate::shell::status_json(&status, &carrier)
    }

    /// The canvas status object the `start`/`open_bytes`/`resize`/`pan`/`zoom_at`
    /// exports answer with.
    ///
    /// The keys are the ones the viewer published, with two honest changes: `draws`
    /// is `null` (the session's engine owns the draw submission count and does not
    /// publish it to this layer), and `upload_chunks`/`peak_batches_per_chunk`/
    /// `bounds_retained` are gone (they described the viewer's chunked upload and
    /// its released database, neither of which exists here).
    ///
    /// `ok` means "the step completed on a live session": a **non-fatal** session
    /// diagnostic (an unresolved font/image package) is carried in `error` with
    /// `step: "session"` and does not clear it — the document really is open, and
    /// hiding that behind `ok: false` would make an opened drawing look like a
    /// failed open.
    pub fn canvas_status_json(&self, present: &PresenterFacts, heap: Option<f64>) -> String {
        let status = self.cad_status(present);
        let mut object = json!({
            // `ok` is "this call did what it was asked": a session that is live with
            // a document open is ok even when the session also carries a
            // **non-fatal** diagnostic (an unresolved font/image package, a host
            // catalog status). The diagnostic is still reported below — as `error`
            // with `step: "session"` — so nothing is hidden and nothing is
            // reclassified as a failed open.
            "ok": self.last_error.is_none(),
            "backend": present.backend,
            "adapter_name": present.adapter,
            "format": present.format,
            "target": present.target,
            "isolation": present.isolation,
            "physical": [present.physical.0, present.physical.1],
            "css": [self.metrics.css[0], self.metrics.css[1]],
            "dpr": self.metrics.dpr,
            "configure_count": present.configure_count,
            "label": self.label,
            "bytes": self.bytes,
            "entityCount": status.entity_count,
            "tool": status.tool.as_ref().map(tool_key),
            "selectionCount": status.selection.count,
            "presented": present.presented,
            "frames": self.frames,
            "ticks": self.ticks,
            "waited": self.waited,
            "batches": self.batches(),
            "draws": Value::Null,
            "prepared": self.prepared().map(|pages| json!(pages)),
            "world_per_px": status.camera.as_ref().map(|camera| camera.scale),
            "importCount": status.import_count,
            "import_ms": self.import_ms,
            "wasm_heap_bytes": heap,
            "heap_after_open": self.heap_after_open,
            "db_retained": DB_RETAINED,
        });
        if let Some(refusal) = &self.over_budget {
            object["over_budget"] = budget_json(refusal);
        }
        if let Some(failure) = &self.last_error {
            failure.apply(&mut object);
        } else if status.error.is_some() {
            // The session's own diagnostic (`fonts.failed`, a command/completion
            // failure, …) is the technical reason; it is reported, never swallowed.
            // It does not clear `ok`: the document is open and the session is live,
            // exactly like the desktop chrome, which shows `cad_status.error` while
            // the drawing stays interactive.
            object["step"] = json!("session");
            object["error"] = json!(status.error);
        }
        object.to_string()
    }

    /// The `document()` object: what this session holds, measured.
    pub fn document_json(&self, present: &PresenterFacts, heap: Option<f64>) -> String {
        let status = self.cad_status(present);
        let mut object = json!({
            // `ok` is "this call did what it was asked": a session that is live with
            // a document open is ok even when the session also carries a
            // **non-fatal** diagnostic (an unresolved font/image package, a host
            // catalog status). The diagnostic is still reported below — as `error`
            // with `step: "session"` — so nothing is hidden and nothing is
            // reclassified as a failed open.
            "ok": self.last_error.is_none(),
            "label": self.label,
            "bytes": self.bytes,
            "entityCount": status.entity_count,
            "batches": self.batches(),
            "draws": Value::Null,
            "presented": present.presented,
            "frames": self.frames,
            "importCount": status.import_count,
            "import_ms": self.import_ms,
            "wasm_heap_bytes": heap,
            "heap_after_open": self.heap_after_open,
            "db_retained": DB_RETAINED,
        });
        if let Some(refusal) = &self.over_budget {
            object["over_budget"] = budget_json(refusal);
        }
        if let Some(failure) = &self.last_error {
            failure.apply(&mut object);
        } else if let Some(error) = &status.error {
            // The session's own non-fatal diagnostic (`fonts.failed`, …) is reported
            // here too: `document()` never hides something `status()` reports.
            object["step"] = json!("session");
            object["error"] = json!(error);
        }
        object.to_string()
    }
}
/// The stable key of an active tool (`draw.line`, `measure.area`, …).
pub(crate) fn tool_key(tool: &CadTool) -> String {
    tool.key.clone()
}
/// Report the post-install measurement when it is over the named heap budget.
pub(crate) fn over_budget(label: &str, measured: Option<f64>) -> Option<BudgetRefusal> {
    budget::check_heap_after_build(label, measured).err()
}
