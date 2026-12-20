#![allow(unused_imports, unused_macros)]
use super::*;

/// Outcome of a vector export: how many items the vector document could not
/// represent (unshaped text, unsupported images, ...). A non-zero count means
/// the export is partial and must not be reported as a clean success.
pub(crate) struct PlotOutcome {
    pub(crate) dropped: usize,
}
/// Outcome of a lossy save: the export report's conversion/drop counts, its
/// completeness verdict (the single authority for the graded status) and which
/// format was actually written (decision = target extension, not dialog purpose).
pub(crate) struct SaveOutcome {
    pub(crate) converted: usize,
    pub(crate) dropped: usize,
    pub(crate) completeness: Completeness,
    pub(crate) wrote_dwg: bool,
    /// The registry key that wrote this file when a connector export (STL,
    /// OBJ, PLY, OFF, IFC, SKP) produced it; `None` for the DXF/DWG path.
    pub(crate) connector: Option<&'static str>,
    /// The export wrote a `3DSOLID` into a DXF, so the whole file was written as
    /// AC1024 to keep the ACIS payload as inline SAT text
    /// (`export.note.acis_sat_text_version`). The status names that choice instead
    /// of leaving it in a report the SAVE path never shows.
    pub(crate) acis_sat_ac1024: bool,
    /// The export wrote a `3DSOLID` into a DWG whose ACIS payload is a binary SAB
    /// blob in the AC1032 AcDs section (`export.note.acis_sab_dwg`). The status
    /// names that payload instead of only saying "experimental DWG", and still
    /// states that no third-party reader verified it.
    pub(crate) acis_sab_dwg: bool,
    /// The export wrote a `3DSOLID` into a R2013/R2018 DXF whose ACIS payload is
    /// a binary SAB blob in the `ACDSDATA` section
    /// (`export.note.acis_sab_dxf`). The status names the payload version and the
    /// container instead of only saying "Saved DXF".
    pub(crate) acis_sab_dxf: bool,
}
/// Why a lossy save could not be performed, for a graded status.
pub(crate) enum SaveFailure {
    /// The explicit failure, already localized.
    Reason(String),
}
/// What one native `.ymodel` save did, for the status line.
pub(crate) struct YmodelSaveOutcome {
    /// The recovery snapshot this document had could not be discarded. The file is
    /// durable, so this is a warning, not a failure.
    pub(crate) stale_recovery: Option<String>,
    /// The external resources this save embedded (ADR-0040 D13). Empty when the
    /// document does not embed resources or there was nothing to report.
    pub(crate) resources: ResourceReport,
}
/// The wall-clock instant of a durable save, in Unix seconds.
///
/// `None` when the system clock is before the Unix epoch: there is no real
/// instant to record, so the document keeps its stored timestamps rather than
/// writing a negative or invented one.
pub(crate) fn unix_seconds_now() -> Option<u64> {
    web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .ok()
        .map(|elapsed| elapsed.as_secs())
}
impl HostCore {
    /// Export the active drawing to a vector file (SVG/PDF), host-owned.
    ///
    /// The save path comes from the platform. The format is decided by the
    /// chosen extension: `.svg`/`.pdf` render on the CPU vector path; `.png` is
    /// an explicit refusal (GUI PNG needs surface readback, which the CLI does);
    /// anything else fails.
    pub(crate) fn request_plot(&self) -> CadResult<()> {
        if !self.capabilities.plot {
            let reason = self.message("command.unsupported", &[("command", "PLOT")]);
            self.report_plot_failed(&reason)?;
            return Err(CadError::Unsupported(reason));
        }
        // Same open-pipeline gate as SAVE/EXPORT (ADR-0030 D9): the vector export
        // must not read a document whose vendor pass is still applying. PLOT keeps
        // its own graded status key, like its existing busy refusal.
        if !self.document_ready() {
            let reason = self.message("save.document_not_ready", &[]);
            self.report_plot_failed(&reason)?;
            return Err(CadError::Unsupported(reason));
        }
        if self.loading() || self.save_pending.get() || self.pending_save.borrow().is_some() {
            let busy = self.message("linux.busy", &[]);
            self.report_plot_failed(&busy)?;
            return Err(CadError::Unsupported(busy));
        }
        let hint = self.controller.borrow().document_name_hint.clone();
        // The vector format comes from the validated host config
        // (`ui.export.plotFormat`, default svg): on the desktop it only picks the
        // dialog's suggested extension (the user still types the real one); on
        // the web, which has no dialog, it is authoritative for the download.
        let default_name = policy::default_save_name(&hint, self.plot_export_format().as_str());
        if let Err(error) = self.files.begin_save(SavePurpose::Plot, &default_name) {
            self.report_plot_failed(&error_text(&error))?;
            return Err(error);
        }
        self.save_pending.set(true);
        self.drain_files()?;
        self.finish_or_wait_save(SavePurpose::Plot)
    }

    /// Finish a save inside the gesture when the platform is synchronous.
    ///
    /// A desktop picker leaves `save_pending` set (the timer drains the chosen
    /// target later) and shows the picker-waiting status. A synchronous platform
    /// (the browser synthesizes the download target in `begin_save`) clears the
    /// flag during [`Self::drain_files`], so the export must run now to keep the
    /// whole download in the same gesture as the click.
    pub(crate) fn finish_or_wait_save(&self, purpose: SavePurpose) -> CadResult<()> {
        if self.save_pending.get() {
            // The picker-waiting line is the pre-write status the user sees while
            // choosing a target. SAVE and EXPORT are different intents, so each
            // names its own line rather than reusing the vector plot's.
            let waiting = if purpose == SavePurpose::Plot && self.pending_capture_only.get() {
                "capture.picker_waiting"
            } else {
                match purpose {
                    SavePurpose::Plot => "plot.picker_waiting",
                    SavePurpose::SaveExport => "export.picker_waiting",
                    // No ymodel-specific catalog line exists yet; the shared
                    // "choose where to save" line is the closest existing key.
                    SavePurpose::SaveYmodel => "save.picker_waiting",
                }
            };
            self.set_catalog_status(waiting, &[])?;
            return Ok(());
        }
        self.poll_pending_save()
    }

    /// The host-configured default vector plot format (`ui.export.plotFormat`).
    ///
    /// Read the effective format from the host-owned config store.
    fn plot_export_format(&self) -> cad_app::viewer_config::PlotExportFormat {
        self.viewer_config
            .borrow()
            .effective()
            .ui
            .export
            .plot_format
    }

    /// Whether a PDF plot writes per-layer optional-content groups
    /// (`ui.export.pdfIncludeLayers`, default `false`).
    ///
    /// Read from the host-owned config store when the plot is rendered; SVG
    /// ignores the option because `Include layer information` is PDF-only.
    pub(crate) fn pdf_include_layers(&self) -> bool {
        self.viewer_config
            .borrow()
            .effective()
            .ui
            .export
            .pdf_include_layers
    }

    /// The opened document's source name, when one was successfully opened.
    ///
    /// The platform target recorded at install time is the truthful identity
    /// (SAF URI / browser label / filesystem path); the controller's label hint
    /// is the fallback and also covers the built-in demo document.
    fn save_source_name(&self) -> Option<String> {
        self.source_target
            .borrow()
            .as_ref()
            .map(|target| target.display_name.clone())
    }

    /// The suggested `.ymodel` name for a document: the opened source's stem when
    /// there is one, else the document label hint.
    ///
    /// `SAVE` no longer derives its purpose or default name from the source
    /// extension (ADR-0041 D1): every document saves to the native archive, so the
    /// only thing the source contributes is its stem.
    fn default_ymodel_name(&self, hint: &str) -> String {
        let stem_source = self.save_source_name().unwrap_or_else(|| hint.to_string());
        policy::default_save_name(&stem_source, "ymodel")
    }

    /// The shared "this host can write at all, and is not already busy" guards of
    /// `SAVE`/`EXPORT`/`EXPORT <TOKEN>`.
    ///
    /// The graded status key is the same for all three (`save.export_failed`):
    /// they are one write intent, and the busy/unsupported reason is the real
    /// answer. The caller adds its own additional guards (the ymodel archive for
    /// `SAVE`, nothing for the lossy exports) afterwards.
    fn require_save_ready(&self, command: &str) -> CadResult<()> {
        if !self.capabilities.save {
            let reason = self.message("command.unsupported", &[("command", command)]);
            self.set_catalog_status("save.export_failed", &[("reason", &reason)])?;
            return Err(CadError::Unsupported(reason));
        }
        // The open pipeline of a newly installed document is not finished: its
        // vendor pass may still be applying rows, so a write now would serialise a
        // document missing them. Stable marker; the live `openProgress.stage` is
        // the UI's explanation (ADR-0030 D9).
        if !self.document_ready() {
            let reason = self.message("save.document_not_ready", &[]);
            self.set_catalog_status("save.export_failed", &[("reason", &reason)])?;
            return Err(CadError::Unsupported(reason));
        }
        if self.loading() || self.save_pending.get() || self.pending_save.borrow().is_some() {
            let busy = self.message("linux.busy", &[]);
            self.set_catalog_status("save.export_failed", &[("reason", &busy)])?;
            return Err(CadError::Unsupported(busy));
        }
        Ok(())
    }

    /// Save the active drawing as the native `.ymodel` archive, host-owned.
    ///
    /// `SAVE` is **always** [`SavePurpose::SaveYmodel`] (ADR-0041 D1), whatever
    /// the document was opened from: `.ymodel` is the only lossless, re-openable
    /// format. A carrier without a document archive refuses here with the stable
    /// `unsupported-runtime: ymodel` marker **before** opening a picker — never a
    /// silent export to another format. Every other writing format is reached
    /// through [`Self::request_export`].
    pub(crate) fn request_save(&self) -> CadResult<()> {
        self.require_save_ready("SAVE")?;
        // A carrier with no archive cannot write the native format. Refusing
        // before the picker is the honest answer; opening a chooser that can only
        // fail would look like a save that ran.
        if self.document_archive().is_none() {
            let reason = policy::UNSUPPORTED_YMODEL.to_string();
            self.set_catalog_status("save.export_failed", &[("reason", &reason)])?;
            return Err(CadError::Unsupported(reason));
        }
        let hint = self.controller.borrow().document_name_hint.clone();
        let default_name = self.default_ymodel_name(&hint);
        if let Err(error) = self
            .files
            .begin_save(SavePurpose::SaveYmodel, &default_name)
        {
            self.set_catalog_status("save.export_failed", &[("reason", &error_text(&error))])?;
            return Err(error);
        }
        self.save_pending.set(true);
        self.drain_files()?;
        self.finish_or_wait_save(SavePurpose::SaveYmodel)
    }

    /// Export the active drawing to another format, host-owned (ADR-0041 D2).
    ///
    /// The chooser offers every writable extension and the **chosen target's
    /// extension** decides the writer (the same dispatch `poll_pending_save`
    /// uses for SAVE before this ADR); an unsupported extension keeps its stable
    /// `save.unknown_format` / `<id>.not_implemented` marker. The default name is
    /// the document's stem with the source format's own extension when that
    /// source format is a non-experimental write-back format (ADR-0052), else
    /// `.dxf`; `.dwg`/`.skp` sources therefore still suggest `.dxf`.
    pub(crate) fn request_export(&self) -> CadResult<()> {
        self.require_save_ready("EXPORT")?;
        let hint = self.controller.borrow().document_name_hint.clone();
        let extension =
            policy::export_format_for_source(&hint).map_or("dxf", |spec| spec.extension);
        let default_name = policy::default_save_name(&hint, extension);
        // A bare EXPORT forces no writer: the chosen extension stays the
        // authority. Clearing here drops anything a previous typed request left.
        *self.pending_export_format.borrow_mut() = None;
        if let Err(error) = self
            .files
            .begin_save(SavePurpose::SaveExport, &default_name)
        {
            *self.pending_export_format.borrow_mut() = None;
            self.set_catalog_status("save.export_failed", &[("reason", &error_text(&error))])?;
            return Err(error);
        }
        self.save_pending.set(true);
        self.drain_files()?;
        self.finish_or_wait_save(SavePurpose::SaveExport)
    }

    /// The typed `EXPORT <TOKEN>` form: the same picker, with the chosen writer
    /// fixed for this one interaction (ADR-0052).
    ///
    /// Called by `cad-ui-core` after it resolved the token through
    /// [`policy::export_format_for_token`], so `format_id` is one of the registry
    /// keys and `extension` is that token's own suggested extension. The picker
    /// still runs — the user picks the actual destination — but the chosen
    /// target's extension is still the final authority: a mismatch is refused
    /// before any write by [`Self::export_save`] (`export.format_mismatch`),
    /// never written as a different format.
    pub fn request_export_format(
        &self,
        format_id: &'static str,
        extension: &'static str,
    ) -> CadResult<()> {
        self.require_save_ready("EXPORT")?;
        let hint = self.controller.borrow().document_name_hint.clone();
        let default_name = policy::default_save_name(&hint, extension);
        *self.pending_export_format.borrow_mut() = Some(format_id);
        if let Err(error) = self
            .files
            .begin_save(SavePurpose::SaveExport, &default_name)
        {
            *self.pending_export_format.borrow_mut() = None;
            self.set_catalog_status("save.export_failed", &[("reason", &error_text(&error))])?;
            return Err(error);
        }
        self.save_pending.set(true);
        self.drain_files()?;
        self.finish_or_wait_save(SavePurpose::SaveExport)
    }
}
