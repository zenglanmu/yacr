#![allow(unused_imports, unused_macros)]
use super::*;

impl HostCore {
    /// Advance the background solid boolean and publish a current result.
    ///
    /// The controller commits the body (one transaction/one undo step) before
    /// this returns `Done`; the render side is then told to rebuild from the new
    /// document, exactly like an opened drawing. `Idle`/`Running` change no status
    /// and no document; `Stale` is reported explicitly (the drawing is unchanged),
    /// and `Failed` is reported without republishing anything.
    pub(crate) fn poll_solid_boolean(&self) -> CadResult<()> {
        let poll = self.controller.borrow_mut().poll_solid_boolean();
        self.apply_solid_boolean_poll(poll)
    }

    /// The status/document half of [`Self::poll_solid_boolean`].
    ///
    /// Split out so the `Stale`/`Failed` status contracts can be exercised
    /// without a kernel modeler: the poll itself is covered end-to-end by
    /// `cad-app`'s host contracts, and this function owns everything the host
    /// does with its answer.
    pub(crate) fn apply_solid_boolean_poll(&self, poll: SolidBooleanPoll) -> CadResult<()> {
        match poll {
            SolidBooleanPoll::Idle | SolidBooleanPoll::Running => {}
            SolidBooleanPoll::Stale => {
                // Explicit, not silent: the result was discarded because an
                // operand changed, and the drawing is exactly as it was.
                self.set_catalog_status("solid.boolean_stale", &[])?;
            }
            SolidBooleanPoll::Done { .. } => {
                self.controller.borrow_mut().cancel_tool()?;
                let drawing = self.controller.borrow().drawing();
                self.publish_render_drawing(drawing, None);
                self.full_dirty.set(true);
                self.set_catalog_status("solid.boolean_done", &[])?;
            }
            SolidBooleanPoll::Cancelled => {
                self.set_catalog_status("solid.boolean_cancelled", &[])?;
            }
            SolidBooleanPoll::Failed { error } => {
                // A failed boolean provably changed nothing: republishing the
                // drawing would only invalidate every derived cache for a no-op.
                self.set_catalog_status(
                    "solid.boolean_failed",
                    &[("error", &solid_boolean_error_text(&error))],
                )?;
            }
        }
        Ok(())
    }

    /// Advance the background mesh boolean/repair and publish a current result.
    ///
    /// The controller commits the mesh (one transaction/one undo step) before
    /// this returns `Done`; the render side is then told to rebuild from the new
    /// document. `Idle`/`Running` change nothing; `Stale`, `Cancelled` and
    /// `Failed` are reported explicitly and leave the drawing untouched.
    pub(crate) fn poll_mesh_job(&self) -> CadResult<()> {
        let poll = self.controller.borrow_mut().poll_mesh_job();
        self.apply_mesh_job_poll(poll)
    }

    /// The status/document half of [`Self::poll_mesh_job`].
    pub(crate) fn apply_mesh_job_poll(&self, poll: MeshJobPoll) -> CadResult<()> {
        match poll {
            MeshJobPoll::Idle | MeshJobPoll::Running => {}
            MeshJobPoll::Stale => {
                self.set_catalog_status("mesh.job_stale", &[])?;
            }
            MeshJobPoll::Done { repair, .. } => {
                self.controller.borrow_mut().cancel_tool()?;
                let drawing = self.controller.borrow().drawing();
                self.publish_render_drawing(drawing, None);
                self.full_dirty.set(true);
                // A repair is the only product that carries a report; the status
                // names it so a user sees which command settled.
                let key = if repair.is_some() {
                    "mesh.repair_done"
                } else {
                    "mesh.boolean_done"
                };
                self.set_catalog_status(key, &[])?;
            }
            MeshJobPoll::Cancelled => {
                self.set_catalog_status("mesh.job_cancelled", &[])?;
            }
            MeshJobPoll::Failed { error } => {
                self.set_catalog_status(
                    "mesh.job_failed",
                    &[("error", &mesh_job_error_text(&error))],
                )?;
            }
        }
        Ok(())
    }

    /// Advance the background `MAKE2D` job and commit a current result.
    ///
    /// The application commits the flat polylines (one transaction/one undo
    /// step) before this returns `Done`; the render side is then told to rebuild.
    /// `Idle`/`Running` change nothing; the terminal failures are reported
    /// explicitly and leave the drawing untouched.
    pub(crate) fn poll_make2d_job(&self) -> CadResult<()> {
        let poll = self.controller.borrow_mut().poll_make2d_job();
        self.apply_make2d_job_poll(poll)
    }

    /// Live `MAKE2D` progress, or `None` when no job is current.
    pub fn make2d_progress(&self) -> Option<cad_app::Make2DProgressSnapshot> {
        self.controller.borrow().make2d_progress()
    }

    /// The status/document half of [`Self::poll_make2d_job`].
    pub(crate) fn apply_make2d_job_poll(&self, poll: Make2DJobPoll) -> CadResult<()> {
        match poll {
            Make2DJobPoll::Idle | Make2DJobPoll::Running => {}
            Make2DJobPoll::Stale => {
                self.set_catalog_status("make2d.stale", &[])?;
            }
            Make2DJobPoll::Done {
                visible,
                hidden,
                section,
                insert_references,
            } => {
                self.controller.borrow_mut().cancel_tool()?;
                let drawing = self.controller.borrow().drawing();
                self.publish_render_drawing(drawing, None);
                self.full_dirty.set(true);
                // Name the documented boundary instead of silently claiming a
                // complete projection when block definitions were skipped.
                let key = if insert_references > 0 {
                    "make2d.done_insert_skipped"
                } else {
                    "make2d.done"
                };
                let visible = visible.to_string();
                let hidden = hidden.to_string();
                let section = section.to_string();
                self.set_catalog_status(
                    key,
                    &[
                        ("visible", &visible),
                        ("hidden", &hidden),
                        ("section", &section),
                    ],
                )?;
            }
            Make2DJobPoll::Cancelled => {
                self.set_catalog_status("make2d.cancelled", &[])?;
            }
            Make2DJobPoll::Failed { error } => {
                self.set_catalog_status("make2d.failed", &[("error", &error_text(&error))])?;
            }
        }
        Ok(())
    }

    /// Advance the background `POINTCLOUDATTACH` decode and commit a current
    /// result.
    ///
    /// The controller embeds the resource and creates the entity (one
    /// transaction / one undo step) before this returns `Done`; the render side
    /// is then told to rebuild. `Idle`/`Running` change nothing; the terminal
    /// failures are reported explicitly and leave the drawing untouched.
    pub(crate) fn poll_point_cloud_attach(&self) -> CadResult<()> {
        let poll = self.controller.borrow_mut().poll_point_cloud_attach();
        self.apply_point_cloud_attach_poll(poll)
    }

    /// Live `POINTCLOUDATTACH` progress, or `None` when no job is current.
    pub fn point_cloud_attach_progress(&self) -> Option<cad_app::PointCloudAttachProgressSnapshot> {
        self.controller.borrow().point_cloud_attach_progress()
    }

    /// The status/document half of [`Self::poll_point_cloud_attach`].
    pub(crate) fn apply_point_cloud_attach_poll(
        &self,
        poll: PointCloudAttachPoll,
    ) -> CadResult<()> {
        match poll {
            PointCloudAttachPoll::Idle | PointCloudAttachPoll::Running => {}
            PointCloudAttachPoll::Stale => {
                self.set_catalog_status("pointcloudattach.stale", &[])?;
            }
            PointCloudAttachPoll::Done {
                format,
                points,
                resource_key,
                ..
            } => {
                self.controller.borrow_mut().cancel_tool()?;
                let drawing = self.controller.borrow().drawing();
                self.publish_render_drawing(drawing, None);
                self.full_dirty.set(true);
                let points = points.to_string();
                self.set_catalog_status(
                    "pointcloudattach.done",
                    &[
                        ("format", &format),
                        ("points", &points),
                        ("resourceKey", &resource_key),
                    ],
                )?;
            }
            PointCloudAttachPoll::Cancelled => {
                self.set_catalog_status("pointcloudattach.cancelled", &[])?;
            }
            PointCloudAttachPoll::Failed { error } => {
                self.set_catalog_status(
                    "pointcloudattach.failed",
                    &[("error", &point_cloud_attach_error_text(&error))],
                )?;
            }
        }
        Ok(())
    }

    /// Advance the asynchronous import and refresh availability/presentation.
    ///
    /// Always sets an explicit status and never returns an error the timer would
    /// turn into a generic failure.
    pub(crate) fn poll_loading(&self) -> CadResult<()> {
        let poll = self.controller.borrow_mut().poll_async_open();
        let opened = matches!(poll, AsyncOpenPoll::Opened { .. });
        let cancelled = matches!(poll, AsyncOpenPoll::Cancelled { .. });
        // The asynchronous publish already replaced the authoritative document.
        // Record the epoch IMMEDIATELY, before any fallible post-step (fit,
        // cancel, resources): the replacement is real and old requests must go
        // stale even if a later step fails.
        if opened {
            self.note_document_replaced();
            let vendor_pending =
                !self.options.headless && self.controller.borrow().vendor_input_pending();
            self.set_document_ready(!vendor_pending);
        }
        if matches!(
            poll,
            AsyncOpenPoll::Failed { .. } | AsyncOpenPoll::Cancelled { .. }
        ) {
            self.presenting_open.set(false);
            self.full_dirty.set(true);
            // Drop a target that will never publish so it cannot arm a later guard.
            *self.open_target.borrow_mut() = None;
        }
        // Resource installation is NON-FATAL for presentation: the drawing is
        // still shown, and the failure is reported after the opened/presenting
        // grading so it is not erased within this tick.
        let mut resource_error: Option<String> = None;
        if opened {
            // A published import is a real successful open: record it exactly
            // like the synchronous deliver, before any fallible post-step (a fit
            // or resource failure must not lose the row). A persistence failure
            // is surfaced as a post-commit status error, not as a failed open.
            if let Some(target) = self.open_target.borrow().clone() {
                if let Err(error) = self.record_recent_success(&target) {
                    self.note_post_commit_error(&error);
                }
            }
            self.controller.borrow_mut().fit_opened_document()?;
            self.controller.borrow_mut().cancel_tool()?;
            // Arm the corruption guard against the real delivered target (its
            // opaque handle, not a path derived from the display name).
            if let Some(target) = self.open_target.borrow_mut().take() {
                self.files.set_source(Some(&target));
                *self.drawing_path.borrow_mut() = Some(PathBuf::from(&target.opaque));
                *self.source_target.borrow_mut() = Some(target);
            }
            if let Err(error) = self.install_fonts() {
                resource_error = Some(error_text(&error));
            }
            if let Err(error) = self.install_images() {
                if resource_error.is_none() {
                    resource_error = Some(error_text(&error));
                }
            }
            let drawing = self.controller.borrow().drawing();
            self.publish_render_drawing(drawing, None);
            self.full_dirty.set(true);
        }
        let snapshot = self.import_snapshot();
        if snapshot.is_some() {
            self.full_dirty.set(true);
        }
        if let AsyncOpenPoll::Failed { error, .. } = poll {
            self.set_catalog_status("linux.failed", &[("error", &error_text(&error))])?;
        } else if cancelled {
            self.set_catalog_status("linux.picker_cancelled", &[])?;
        } else if opened {
            self.set_catalog_status("linux.opened", &[])?;
        }
        if self.presenting_open.get() && !snapshot.as_ref().is_some_and(|s| s.running) {
            if let Some(error) = self.render.scene_error() {
                self.set_catalog_status("linux.failed", &[("error", &error)])?;
                self.presenting_open.set(false);
            } else if self.render.preparation_current() {
                self.presenting_open.set(false);
                self.set_catalog_status("linux.opened", &[])?;
            }
        }
        // The resource failure is the final status of this tick.
        if let Some(error) = &resource_error {
            self.set_catalog_status("fonts.failed", &[("error", error)])?;
        }
        // A published import is a real document install: offer that document's
        // recovery snapshot last, after this tick's `linux.opened` and resource
        // lines, so the data-loss warning cannot be overwritten by them.
        if opened {
            self.observe_recovery_on_install();
        }
        Ok(())
    }

    /// Install a delivered `.ymodel` archive as the authoritative document.
    ///
    /// Synchronous by construction: an archive decode is a zip read, not a
    /// background parse, so this runs in the delivery gesture on every carrier
    /// (a worker host simply never starts an import job for it).
    ///
    /// Every failure — no carrier archive, a refused/corrupt archive, a snapshot
    /// that cannot hydrate — is reported through the same
    /// [`ImportTerminal::Failed`] terminal an import failure uses and leaves the
    /// previous document exactly as it was: nothing is installed half-way.
    pub(crate) fn deliver_ymodel_open(
        &self,
        target: FileTarget,
        bytes: Arc<[u8]>,
    ) -> CadResult<()> {
        // No archive means the carrier cannot read the format at all. There is no
        // connector fallback that could read these bytes, and an import attempt
        // would report a parse error instead of the real cause.
        let Some(archive) = self.document_archive() else {
            return self.fail_ymodel_open(CadError::Unsupported(
                policy::UNSUPPORTED_YMODEL.to_string(),
            ));
        };
        let loaded = match archive.read(&bytes) {
            Ok(loaded) => loaded,
            // The marker, not the prose, is the contract (D13).
            Err(error) => {
                return self.fail_ymodel_open(CadError::Unsupported(format!(
                    "{}: {}",
                    error.marker, error.detail
                )))
            }
        };
        // Two revisions, kept apart (D2): `saved_revision` seeds the in-memory
        // revision (the hydrated database already carries it) and the manifest's
        // import baseline is carried separately, never advanced by a save.
        let persistence = cad_app::PersistenceState {
            saved_revision: loaded.manifest.saved_revision,
            open_revision: Some(loaded.manifest.open_revision),
            header: cad_app::DocumentHeaderMetadata::default(),
            document_uuid: Some(loaded.manifest.document_uuid.clone()),
            foreign_entries: loaded.manifest.foreign_entries.clone(),
            source_sha256: Some(sha256_hex(&bytes)),
            // The document's own bytes are the base later saves encode from: a
            // narrowed write keeps their entries, and a Save As carries them
            // forward instead of adopting the destination file's contents
            // (ADR-0037 D8/D11/D12 Phase 2).
            archive_bytes: Some(bytes.clone()),
            // Filled from `tables/vendor.json` by `install_snapshot` (ADR-0030
            // D7); the reader owns that table, not this manifest-derived state.
            vendor_rows: Vec::new(),
            // Set by `install_snapshot` when those rows are non-empty.
            vendor_semantics_pending: false,
        };
        let label = target.display_name.clone();
        if let Err(error) = self.controller.borrow_mut().install_snapshot(
            &loaded.snapshot,
            persistence,
            Some(label),
        ) {
            return self.fail_ymodel_open(error);
        }
        // The authoritative document was replaced: bump the host document epoch
        // and record the real opened terminal before any fallible post-step.
        self.presenting_open.set(false);
        self.note_document_replaced();
        let vendor_pending =
            !self.options.headless && self.controller.borrow().vendor_input_pending();
        self.set_document_ready(!vendor_pending);
        let entities = self
            .controller
            .borrow()
            .drawing()
            .map_or(0, |drawing| drawing.entity_count());
        *self.sync_terminal.borrow_mut() =
            Some(ImportProgressSnapshot::terminal(ImportTerminal::Opened {
                entities,
            }));
        // Arm the corruption guard only now that the open succeeded, before
        // `install_images` reads the directory for sibling raster resources.
        self.files.set_source(Some(&target));
        *self.drawing_path.borrow_mut() = Some(PathBuf::from(&target.opaque));
        *self.source_target.borrow_mut() = Some(target.clone());
        if let Err(error) = self.record_recent_success(&target) {
            self.note_post_commit_error(&error);
        }
        self.controller.borrow_mut().fit_opened_document()?;
        self.controller.borrow_mut().cancel_tool()?;
        // Resource installation is non-fatal for presentation, exactly like the
        // connector open path: the document is shown and the failure is a status.
        let mut resource_error: Option<String> = None;
        if let Err(error) = self.install_fonts() {
            resource_error = Some(error_text(&error));
        }
        if let Err(error) = self.install_images() {
            if resource_error.is_none() {
                resource_error = Some(error_text(&error));
            }
        }
        if let Some(error) = &resource_error {
            self.set_catalog_status("fonts.failed", &[("error", error)])?;
        }
        // Offer (or silently discard) this document's recovery snapshot, exactly
        // like the connector open path: the file just opened is the baseline the
        // record's revision is compared against.
        self.observe_recovery_on_install();
        let drawing = self.controller.borrow().drawing();
        self.publish_render_drawing(drawing, None);
        self.full_dirty.set(true);
        Ok(())
    }

    /// Report a `.ymodel` open failure without touching the current document.
    fn fail_ymodel_open(&self, error: CadError) -> CadResult<()> {
        self.presenting_open.set(false);
        *self.open_target.borrow_mut() = None;
        *self.sync_terminal.borrow_mut() =
            Some(ImportProgressSnapshot::terminal(ImportTerminal::Failed {
                error: error.clone(),
            }));
        self.full_dirty.set(true);
        Err(error)
    }
}
