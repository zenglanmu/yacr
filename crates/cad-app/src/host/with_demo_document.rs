#![allow(unused_imports, unused_macros)]
use super::*;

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
            import_limits: crate::import::ImportLimits::default(),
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

    /// Apply a typed numeric value to the active capture and confirm it.
    ///
    /// CIRCLE's radius applies the typed scalar to the radius parameter; every
    /// other free-point step uses direct distance entry. The parameter/point and
    /// the confirmation run in one owner-thread step, so a queued value can never
    /// be applied after the confirm it belongs to. Other kinds are refused by
    /// name.
    pub fn apply_typed_tool_value(&mut self, number: f64) -> CadResult<CommandOutcome> {
        let kind = self.session.draw_kind().ok_or_else(|| {
            CadError::InvalidInput("tool.value: no drawing tool is active".into())
        })?;
        match kind {
            DrawToolKind::Circle => {
                self.session.set_tool_parameter(
                    crate::ToolParameter::CircleRadius,
                    crate::ToolValue::Number(number),
                )?;
                self.confirm_draw()
            }
            // Every other kind falls back to **direct distance entry**: a bare
            // number at a free-point prompt names the length along the current
            // preview direction. A step with no free-point field refuses by name
            // (see [`Self::apply_typed_tool_distance`]).
            _ => self.apply_typed_tool_distance(number),
        }
    }

    /// Apply a typed **direct distance** from the dynamic-input field.
    ///
    /// The length is the typed one and the direction is the live constrained
    /// preview (grid snap plus the active polar/`ORTHO` constraint), resolved by
    /// [`crate::SessionState::dyn_distance_point`]. Accepted only where the
    /// pending capture step really offers a free-point field
    /// ([`crate::dyn_input::DynInputHint`]) — a pick step, a step with no field and
    /// an entry without a base point are refused **by name**, never reinterpreted
    /// as a coordinate.
    ///
    /// Refusals (`tool.distance_*`, the same family `tool.point_*` uses):
    ///
    /// * `tool.distance_invalid: …` — not a finite positive length;
    /// * `tool.distance_not_point: …` — this step takes no direct distance;
    /// * `tool.distance_no_base: …` — there is no previous point to measure from;
    /// * `tool.distance_no_direction: …` — no live cursor (or a zero-length one).
    fn apply_typed_tool_distance(&mut self, distance: f64) -> CadResult<CommandOutcome> {
        let kind = self.session.draw_kind().ok_or_else(|| {
            CadError::InvalidInput("tool.value: no drawing tool is active".into())
        })?;
        if !distance.is_finite() || distance <= 0.0 {
            return Err(CadError::InvalidInput(
                "tool.distance_invalid: a direct distance must be a finite positive number".into(),
            ));
        }
        let hint = self.session.dyn_input_hint().ok_or_else(|| {
            CadError::Unsupported(format!(
                "tool.value: '{}' has no typed-value capture",
                kind.key()
            ))
        })?;
        if !hint.accepts_direct_distance() {
            return Err(CadError::Unsupported(format!(
                "tool.distance_not_point: draw kind '{}' takes no direct distance at this step",
                kind.key()
            )));
        }
        let base = hint.base.ok_or_else(|| {
            CadError::InvalidInput(
                "tool.distance_no_base: a direct distance needs a previous point".into(),
            )
        })?;
        let point = self
            .session
            .dyn_distance_point(base, distance)
            .ok_or_else(|| {
                CadError::InvalidInput(
                    "tool.distance_no_direction: a direct distance needs a live cursor direction"
                        .into(),
                )
            })?;
        // Exact capture: the length is the typed one, so neither object snap nor
        // the constraint pipeline may quantify it a second time. `dyn_distance_point`
        // already used the constrained *direction*.
        self.session.capture_exact_point(point)?;
        Ok(CommandOutcome::none())
    }

    /// Capture one exact world point without object snap or drafting
    /// constraints; used by the typed-coordinate channel.
    pub fn capture_tool_point_exact(&mut self, point: Point3) -> CadResult<bool> {
        self.session.capture_exact_point(point)
    }

    /// The last captured point of the active drawing tool, if any.
    pub fn last_draw_point(&self) -> Option<Point3> {
        self.session.last_draw_point()
    }

    /// Close the active LINE capture back to its first point.
    pub fn request_draw_close(&mut self) -> CadResult<()> {
        self.session.request_draw_close()
    }

    /// Undo the most recent capture step: a LINE vertex (dropping the last
    /// segment) or a HATCH *Pick points* internal point.
    pub fn undo_draw_point(&mut self) -> CadResult<()> {
        self.session.undo_draw_point()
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
        let capture_command = self.session.draw_command();
        self.session.complete_typed_circle()?;
        let intent = self.session.draw_intent()?;
        let selection = self
            .session
            .draw_selection_snapshot()
            .ok_or_else(|| CadError::InvalidInput("no drawing tool is active".into()))?
            .to_vec();
        let command = self.command_for_draw_intent(intent, &selection)?;
        let mut outcome = self.execute(command)?;
        self.session.complete_tool();
        if let (Some(kind), Some(command)) = (kind, capture_command) {
            if let Some(diagnostic) = self.continue_multiple(kind, command) {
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
        let capture_command = self.session.draw_command();
        self.session.complete_typed_circle()?;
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
            if let (Some(kind), Some(command)) = (kind, capture_command) {
                if let Some(diagnostic) = self.continue_multiple(kind, command) {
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
        // Keep the database copy as the archive/import seed; the live slot is
        // the authority from publication onward.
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
        let mut persistence = crate::PersistenceState::imported();
        persistence.header.application_domain = domain;
        persistence.header.embed_resources = imported.database.embed_resources();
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
            persistence,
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
        let revision_before = self
            .application
            .workspace
            .documents
            .get(&self.document_id)
            .map(|document| document.revision());
        let outcome = self.application.execute(&mut self.session, command)?;
        if let Some(changes) = &outcome.changes {
            // One command, one revision span: the scope travels with the
            // published `ChangeSet` (ADR-0037 D8/D12 Phase 2).
            self.dirty_scope.merge(&changes.scope);
        }
        // Session-owned file-level settings (`GRID`/`SNAP`/`UCS SAVE`/...)
        // still belong to the drawing: a change marks the header dirty.
        self.sync_file_settings_after_command(revision_before);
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
        let revision_before = self
            .application
            .workspace
            .documents
            .get(&self.document_id)
            .map(|document| document.revision());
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
        self.sync_file_settings_after_command(revision_before);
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
}
