#![allow(unused_imports, unused_macros)]
use super::*;

impl HostCore {
    /// Write the native `.ymodel` archive for `target` (ADR-0037 D8/D11/D12).
    ///
    /// The order is the contract:
    /// 1. the carrier archive must exist — otherwise the marker, never a fallback
    ///    export of another format;
    /// 2. `previous` is the document's **own** archive bytes
    ///    ([`crate::PersistenceState::archive_bytes`]), not the target's:
    ///    a narrowed write keeps that base's entries and a Save As must not adopt
    ///    a different file's contents;
    /// 3. for an **in-place** save only, re-read the target and refuse when its
    ///    bytes differ from what was opened/saved (`ymodel.conflict`) — the
    ///    no-lock-file rule of D12. An unreadable in-place target is a refusal
    ///    too, because the write would replace bytes it never verified. A Save As
    ///    to a different/new target reads nothing;
    /// 4. `dirty` is the scope accumulated by every commit since the last
    ///    save/open (empty for a first save, which conservatively rewrites);
    /// 5. encode from a **fresh snapshot of the current revision**;
    /// 6. write atomically, and only then advance `saved_revision`, retain the
    ///    committed bytes as the next base and clear the dirty scope. A write
    ///    failure leaves the state untouched.
    /// 7. discard the recovery snapshot this document was writing.
    ///
    /// Step 7 is the only recovery action a save takes, and it never fails the
    /// save: the bytes are already durable, and a snapshot that survives can only
    /// be discarded as stale at the next open (it is never offered above the
    /// saved revision). Its refusal is returned as a warning for the status line,
    /// not as an error.
    ///
    /// Between steps 4 and 5 the external resources are collected when the
    /// document opted into self-containment (ADR-0040 D13): the collection writes
    /// the decided bytes into `cad-db` (so the snapshot below is the authority),
    /// and **never fails the save** — a missing or over-budget resource is a
    /// report, not an error.
    pub(crate) fn export_ymodel(
        &self,
        target: &FileTarget,
    ) -> Result<YmodelSaveOutcome, SaveFailure> {
        let Some(archive) = self.document_archive() else {
            // A carrier with no archive cannot save the native format. Explicit,
            // never a silent DXF/DWG export under a `.ymodel` name.
            return Err(SaveFailure::Reason(policy::UNSUPPORTED_YMODEL.to_string()));
        };
        // A session-side file setting (`GRID`/`SNAP`/`UCS SAVE`/...) may have
        // changed through a path that bypasses the command wrappers; make sure
        // the dirty flag, header revision offset and baseline reflect it before
        // the snapshot is encoded.
        self.controller.borrow_mut().sync_file_settings_dirty();
        // In-place means the target is the exact handle the host recorded for the
        // opened/last-saved file (`source_target` is always set from a real
        // `FileTarget`, never re-derived), so the opaque handle is the identity.
        let in_place = self
            .source_target
            .borrow()
            .as_ref()
            .is_some_and(|source| source.opaque == target.opaque);
        // The key the snapshot was written under, captured **before** the write
        // moves `source_target` (a first save switches uuid key → path key, and a
        // Save As switches to a new path): otherwise the discard would look under
        // the new name and leave the old snapshot behind.
        let recovery_key = self.recovery_key();
        let persistence = self.controller.borrow().persistence().cloned();
        // Conflict detection applies only to the file this document was opened
        // from: a Save As to a different, existing archive must not refuse because
        // its bytes differ from the source we opened, and must not need to read it
        // at all.
        if in_place {
            let target_bytes = self
                .files
                .read_target(target)
                // An existing in-place target we cannot re-read is a real
                // refusal, not "absent": the save would overwrite a file whose
                // contents it never verified.
                .map_err(SaveFailure::Reason)?;
            if let Some(expected) = persistence
                .as_ref()
                .and_then(|state| state.source_sha256.clone())
            {
                if sha256_hex(&target_bytes) != expected {
                    return Err(SaveFailure::Reason(
                        cad_domain::ymodel::markers::CONFLICT.to_string(),
                    ));
                }
            }
        }
        // The base of the write: the document's own archive, never the target's
        // bytes. `None` (blank/imported) means there is nothing to copy through.
        let previous = persistence
            .as_ref()
            .and_then(|state| state.archive_bytes.clone());
        // ADR-0040 D13: collect the document's external resources **before** the
        // snapshot, so the bytes the write encodes are already `cad-db` state and
        // the scope it computes names `tables/resources.json`. A no-op for every
        // document that never opted in (the flag is a document property, D3).
        let resources = self.collect_ymodel_resources();
        // The one clock read of this durable write. The snapshot encodes it and
        // the live document records it only after `write_atomic` succeeds, so a
        // failed save never advances the reported last-update instant.
        let saved_at = unix_seconds_now();
        let snapshot = self
            .controller
            .borrow()
            .snapshot_document_at(saved_at)
            .map_err(|error| SaveFailure::Reason(error_text(&error)))?;
        // Every commit since the last save/open, accumulated by the controller
        // (command path, plugin commits and the engine request funnel). Empty for
        // a first save, where rewriting every entry is the conservative answer.
        let dirty = self.controller.borrow().dirty_scope().clone();
        let document_uuid = persistence.as_ref().and_then(|p| p.document_uuid.clone());
        let open_revision = persistence
            .as_ref()
            .and_then(|p| p.open_revision)
            // No baseline: `u64::MAX` makes the L0 passthrough predicate
            // unsatisfiable rather than accidentally true (D2).
            .map_or(u64::MAX, |revision| revision.0);
        let request = cad_platform::ArchiveWrite {
            snapshot: &snapshot,
            dirty: &dirty,
            previous: previous.as_deref(),
            document_uuid: document_uuid.as_deref(),
            open_revision,
            // No clock in the shared host: the manifest timestamp stays absent.
            saved_at: None,
        };
        let encoded = archive
            .write(&request)
            .map_err(|error| SaveFailure::Reason(format!("{}: {}", error.marker, error.detail)))?;
        self.files
            .write_atomic(target, &encoded.bytes)
            .map_err(|error| SaveFailure::Reason(error_text(&error)))?;
        // Durable: now the document may claim the new saved revision, retain the
        // bytes just written and clear the scope that produced them — one fact,
        // committed only after the write.
        let committed: Arc<[u8]> = Arc::from(encoded.bytes);
        let source_sha256 = sha256_hex(&committed);
        // The archive does not echo the uuid it may have minted, so this either
        // keeps the known identity or stays `None` — never a fabricated v4 uuid.
        let foreign_entries = persistence
            .as_ref()
            .map(|state| state.foreign_entries.clone())
            .unwrap_or_default();
        {
            let mut controller = self.controller.borrow_mut();
            controller.mark_saved(encoded.saved_revision, document_uuid, foreign_entries);
            controller.set_source_sha256(Some(source_sha256));
            controller.record_saved_archive(committed);
            // The bytes carry this instant; the live document now reports it too.
            if let Some(saved_at) = saved_at {
                controller.record_document_saved_at(saved_at);
            }
        }
        // The document now *is* this file: the next save is in place against it
        // and the source-overwrite guard must name the target we just wrote.
        *self.source_target.borrow_mut() = Some(target.clone());
        self.files.set_source(Some(target));
        self.full_dirty.set(true);
        // The document is durable: the snapshot it was protecting is obsolete.
        // A refusal here is surfaced on the save status by the caller, but it
        // never turns a written file into a failed save.
        Ok(YmodelSaveOutcome {
            stale_recovery: self.discard_recovery(recovery_key.as_ref()),
            resources,
        })
    }

    pub(crate) fn report_plot_failed(&self, reason: &str) -> CadResult<()> {
        self.set_catalog_status("plot.export_failed", &[("reason", reason)])?;
        Ok(())
    }

    /// Render and atomically write the vector export selected by `target`'s
    /// extension. Never writes a vector document into a `.png` name.
    pub(crate) fn export_plot(&self, target: &FileTarget) -> CadResult<PlotOutcome> {
        let extension = policy::extension_of(&target.display_name);
        match policy::plot_format(&extension) {
            PlotFormat::Png => {
                // The one poll dispatches `.png` to `export_capture` before this
                // function; reaching here is a caller bug, not a user format
                // refusal. Never write a vector document into a `.png` name.
                return Err(CadError::Invariant(
                    "plot.png_must_use_capture: the PNG lane is the frame capture writer".into(),
                ));
            }
            PlotFormat::NoExtension => {
                return Err(CadError::InvalidInput(
                    self.message("plot.no_extension", &[]),
                ))
            }
            PlotFormat::Unknown(ext) => {
                return Err(CadError::InvalidInput(
                    self.message("plot.unknown_format", &[("ext", &ext)]),
                ))
            }
            PlotFormat::Svg | PlotFormat::Pdf => {}
        }
        let (database, layout) = self.plot_layout()?;
        let registry = cad_representation::ProviderRegistry::with_default_provider();
        let context = self.plot_context()?;
        let record = database.plot_settings_for(layout);
        // 96 DPI is a nominal vector resolution; SVG/PDF carry the physical page
        // size, not the raster size.
        let page = cad_representation::plan_plot_for_record(
            &record,
            cad_representation::PlotTarget::Dpi(96.0),
        )?;
        let representation = cad_representation::build_paper_space_plot_with_viewport_overrides(
            &registry,
            &database,
            layout,
            &context,
            &|entity| cad_representation::entity_effectively_visible(&database, entity),
            self.vplayer_overrides_mode(),
        )?;
        // `Include layer information` is a PDF-only option: when the chosen
        // target is `.pdf` and the persisted `ui.export.pdfIncludeLayers`
        // preference is on, collect the effective layer name of every path so
        // the PDF writer can emit one Optional Content Group per layer. The
        // default (off) and every SVG plot use the layer-free collector.
        let document = if extension == "pdf" && self.pdf_include_layers() {
            cad_representation::build_vector_document_with_layers(
                &representation,
                &page,
                &database,
            )?
        } else {
            cad_representation::build_vector_document(&representation, &page)?
        };
        let dropped = document.diagnostics.len();
        let bytes = if extension == "svg" {
            cad_representation::render_svg(&document)?
        } else {
            cad_representation::render_pdf(&document)?
        };
        if bytes.is_empty() {
            return Err(CadError::InvalidInput(
                self.message("plot.empty_output", &[]),
            ));
        }
        self.files.write_atomic(target, &bytes)?;
        Ok(PlotOutcome { dropped })
    }

    /// The database clone and the layout to plot: **the sheet the session is
    /// on**, else the populated-sheet fallback, excluding the synthesised
    /// model-space `LayoutId(0)` "Model" (model space is not a sheet).
    ///
    /// The session's own sheet wins because a plot is an action on the layout
    /// the user is looking at — the first question a command-line plot asks is
    /// the layout name, and the dialog titles itself after the active sheet.
    /// Picking "the sheet with the most viewports" instead would plot a
    /// different sheet than the one on screen (Layout1's frame while Layout2 is
    /// current), which reads as a silent wrong output rather than a refusal.
    ///
    /// Model space has no page setup of its own (`LayoutId(0)` is excluded and
    /// only paper layouts carry `PLOTSETTINGS`), so with the model tab current
    /// there is no session sheet to honour: the populated sheet is kept as the
    /// documented fallback instead of failing the whole plot. A stale session id
    /// (a layout deleted while selected) takes the same fallback rather than
    /// failing.
    ///
    /// Drift risk (P6): the CLI keeps an equivalent `select_plot_layout`
    /// (`crates/cad-cli-tools/src/ops/render/paper_json.rs`). The two differ only
    /// where the carriers differ: the CLI is headless, so it plots the layout
    /// named by `--layout` and guesses only when no layout was named; the
    /// interactive host has a real active sheet and never has to guess.
    fn plot_layout(&self) -> CadResult<(cad_db::DrawingDatabase, cad_domain::LayoutId)> {
        let controller = self.controller.borrow();
        let drawing = controller
            .drawing()
            .ok_or_else(|| CadError::InvalidInput(self.message("plot.no_document", &[])))?;
        let descriptors: Vec<_> = cad_representation::enumerate_layouts(drawing.as_ref())
            .into_iter()
            .filter(|d| !(d.id == cad_domain::LayoutId(0) && d.name == "Model"))
            .collect();
        if descriptors.is_empty() {
            return Err(CadError::InvalidInput(self.message("plot.no_layout", &[])));
        }
        if let cad_domain::SpaceId::Paper(current) = controller.session.active_space {
            if let Some(sheet) = descriptors.iter().find(|d| d.id == current) {
                return Ok(((*drawing).clone(), sheet.id));
            }
        }
        let id = match descriptors.iter().max_by_key(|d| d.viewport_count) {
            Some(richest) if richest.viewport_count > 0 => richest.id,
            _ => descriptors[0].id,
        };
        Ok(((*drawing).clone(), id))
    }

    /// The representation context for plotting, with the desktop font engine so
    /// text is shaped exactly as the render path shapes it.
    pub(crate) fn plot_context(&self) -> CadResult<cad_representation::RepresentationContext> {
        let (document, generation, requested, text_needed, wipeout_frames, fill) = {
            let controller = self.controller.borrow();
            (
                controller.document_id,
                controller.session.generation,
                controller
                    .drawing()
                    .map(|drawing| cad_platform::fonts::requested_fonts(drawing.as_ref()))
                    .unwrap_or_default(),
                controller
                    .drawing()
                    .map(|drawing| cad_platform::fonts::needs_text_shaping(drawing.as_ref()))
                    .unwrap_or(false),
                controller.session.drafting_extras.wipeout_frames(),
                controller.session.drafting_extras.fill(),
            )
        };
        let mut context = cad_representation::RepresentationContext::new(
            document,
            cad_domain::TolerancePolicy::default(),
            cad_domain::TaskStamp::new(document, generation),
        );
        // `WIPEOUTFRAME 1` plots the boundary frame; `2` displays it only and
        // `0` hides it. The vector path therefore builds its context with the
        // frame flag set **only for ON** — this is the whole display/plot split,
        // and it never writes the drawing.
        context = context.with_wipeout_frames(wipeout_frames == cad_app::WipeoutFrames::On);
        // `FILL` governs the display *and* the vector output: `FILL OFF` plots
        // filled hatches/2D solids/wide polylines as their outline, the same rule
        // the display base applies. `QTEXT` is deliberately not applied here —
        // quick text is a screen mode and AutoCAD plots the real text.
        context = context.with_fill(fill);
        // `ATTDISP` is a screen mode: the plot always uses `NORMAL`, so an
        // `ATTDISP OFF` on screen cannot hide the drawing's visible attribute
        // values in a plot. Constant definitions draw in every mode.
        context = context.with_attdisp(cad_representation::AttributeDisplay::Normal);
        if let Some(engine) = self.load_plot_fonts(&requested, text_needed)? {
            context = context.with_fonts(engine);
        }
        Ok(context)
    }
}
