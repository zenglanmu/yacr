#![allow(unused_imports, unused_macros)]
use super::*;

impl HostCore {
    /// Drain a finished save interaction and perform the requested export.
    ///
    /// Runs on the timer; it always sets an explicit status and never returns an
    /// error the timer would turn into a generic failure. A cancel writes
    /// nothing and reports the cancel, not a failure.
    pub(crate) fn poll_pending_save(&self) -> CadResult<()> {
        let Some(PendingSave { purpose, result }) = self.pending_save.borrow_mut().take() else {
            return Ok(());
        };
        // A typed `EXPORT <TOKEN>` armed the writer for exactly this interaction.
        // Taking it here covers the target, the cancel and the platform failure
        // alike, so a forced writer never leaks into a later save; a bare EXPORT
        // and every other purpose leave the slot `None`.
        let forced_export = if purpose == SavePurpose::SaveExport {
            self.pending_export_format.borrow_mut().take()
        } else {
            None
        };
        // A `CAPTURE` interaction reuses the plot save purpose; take its intent
        // before the match so every arm (cancel, failure, write) can word it
        // correctly.
        let capture_only = if purpose == SavePurpose::Plot {
            self.pending_capture_only.replace(false)
        } else {
            false
        };
        let catalog = |key: &str, args: &[(&str, &str)]| StatusMessage::Catalog {
            key: key.to_string(),
            args: args
                .iter()
                .map(|(name, value)| StatusArgument {
                    key: (*name).to_string(),
                    value: (*value).to_string(),
                })
                .collect(),
        };
        let status = match (purpose, result) {
            // A closed dialog is a cancel, not a failure (all save formats).
            (SavePurpose::SaveExport | SavePurpose::SaveYmodel, Err(FileAbort::Cancelled)) => {
                catalog("save.cancelled", &[])
            }
            (SavePurpose::Plot, Err(FileAbort::Cancelled)) => catalog(
                if capture_only {
                    "capture.cancelled"
                } else {
                    "plot.cancelled"
                },
                &[],
            ),
            // The platform's reason is already localized: show it verbatim.
            (SavePurpose::SaveExport | SavePurpose::SaveYmodel, Err(FileAbort::Failed(reason))) => {
                catalog("save.export_failed", &[("reason", &reason)])
            }
            (SavePurpose::Plot, Err(FileAbort::Failed(reason))) => catalog(
                if capture_only {
                    "capture.export_failed"
                } else {
                    "plot.export_failed"
                },
                &[("reason", &reason)],
            ),
            (SavePurpose::SaveExport, Ok(target)) => {
                match self.export_save(&target, forced_export) {
                    // A connector export (mesh/IFC/SKP) has its own wording: the
                    // file is not a DXF, and the format key is what the user
                    // chose. Complete vs. partial still comes from the report's
                    // single completeness authority.
                    Ok(outcome) if outcome.connector.is_some() => {
                        let format = outcome.connector.unwrap_or_default();
                        if outcome.completeness == Completeness::Complete {
                            catalog(
                                "save.exported_connector",
                                &[("path", &target.display_name), ("format", format)],
                            )
                        } else {
                            catalog(
                                "save.exported_connector_partial",
                                &[
                                    ("path", &target.display_name),
                                    ("format", format),
                                    ("converted", &outcome.converted.to_string()),
                                    ("dropped", &outcome.dropped.to_string()),
                                ],
                            )
                        }
                    }
                    // A DWG write always states it is experimental (the target
                    // extension, not the opened source, decided this lane); a
                    // clean/partial distinction only changes whether conversions
                    // are counted. A DWG that carries an exact `3DSOLID` says so
                    // too (`save.exported_acis_sab`), because its ACIS payload is a
                    // SAB blob in the AcDs section.
                    Ok(outcome) if outcome.wrote_dwg => {
                        let clean = outcome.completeness == Completeness::Complete;
                        let key = match (outcome.acis_sab_dwg, clean) {
                            (true, true) => "save.exported_acis_sab",
                            (true, false) => "save.exported_acis_sab_partial",
                            (false, true) => "save.dwg_exported_experimental",
                            (false, false) => "save.dwg_exported_partial",
                        };
                        if clean {
                            catalog(key, &[("path", &target.display_name)])
                        } else {
                            catalog(
                                key,
                                &[
                                    ("path", &target.display_name),
                                    ("converted", &outcome.converted.to_string()),
                                    ("dropped", &outcome.dropped.to_string()),
                                ],
                            )
                        }
                    }
                    // Clean success only when the export report is Complete; the
                    // UI never re-derives the verdict from the counts. A file that
                    // carries a `3DSOLID` says which container/payload combination
                    // was written (R2010 inline SAT text, or a R2013/R2018 SAB
                    // blob in ACDSDATA), which the status states out loud.
                    Ok(outcome) if outcome.completeness == Completeness::Complete => {
                        let key = if outcome.acis_sab_dxf {
                            "save.exported_acis_sab_dxf"
                        } else if outcome.acis_sat_ac1024 {
                            "save.exported_acis_sat"
                        } else {
                            "save.exported"
                        };
                        catalog(key, &[("path", &target.display_name)])
                    }
                    Ok(outcome) => {
                        let key = if outcome.acis_sab_dxf {
                            "save.exported_acis_sab_dxf_partial"
                        } else if outcome.acis_sat_ac1024 {
                            "save.exported_acis_sat_partial"
                        } else {
                            "save.exported_partial"
                        };
                        catalog(
                            key,
                            &[
                                ("path", &target.display_name),
                                ("converted", &outcome.converted.to_string()),
                                ("dropped", &outcome.dropped.to_string()),
                            ],
                        )
                    }
                    Err(SaveFailure::Reason(reason)) => {
                        catalog("save.export_failed", &[("reason", &reason)])
                    }
                }
            }
            (SavePurpose::SaveYmodel, Ok(target)) => match self.export_ymodel(&target) {
                // The native format has its own wording: reusing `save.exported`
                // would tell the user a DXF was written when the file is a
                // `.ymodel`. The foreign-entry count has no key yet, so it stays
                // in the document's persistence state rather than being guessed at.
                //
                // A save that packed external resources reports them on this same
                // line (ADR-0040 D13): the catalog's two sentences
                // (`save.embed.report` / `save.embed.report_skipped`) followed by
                // the machine detail when anything was skipped or failed. It is
                // deliberately *not* written into `tables/compat.json` — that table
                // describes the content and is capped at 32 rows, so an over-budget
                // resource would be lost.
                Ok(outcome) if !outcome.resources.is_empty() => StatusMessage::ExternalText(
                    outcome
                        .resources
                        .status_text(&target.display_name, outcome.stale_recovery.as_deref()),
                ),
                Ok(YmodelSaveOutcome {
                    resources: _,
                    stale_recovery: None,
                }) => catalog("save.exported_ymodel", &[("path", &target.display_name)]),
                // Saved, but the recovery snapshot could not be removed. The file
                // is durable, so this is a warning that names both facts instead
                // of failing a save that succeeded.
                Ok(YmodelSaveOutcome {
                    resources: _,
                    stale_recovery: Some(reason),
                }) => catalog(
                    "save.exported_ymodel_stale_recovery",
                    &[("path", &target.display_name), ("reason", &reason)],
                ),
                Err(SaveFailure::Reason(reason)) => {
                    catalog("save.export_failed", &[("reason", &reason)])
                }
            },
            (SavePurpose::Plot, Ok(target)) => {
                let extension = policy::extension_of(&target.display_name);
                // `CAPTURE` is PNG-only; a plain `PLOT` whose chosen extension is
                // `.png` also captures the current frame (the dialog now offers
                // PNG next to SVG/PDF). Both go through the same writer.
                if capture_only || extension == "png" {
                    match self.export_capture(&target) {
                        Ok(outcome) => catalog(
                            if capture_only {
                                "capture.exported"
                            } else {
                                "plot.exported"
                            },
                            &[
                                ("path", &target.display_name),
                                ("width", &outcome.width.to_string()),
                                ("height", &outcome.height.to_string()),
                            ],
                        ),
                        Err(error) => catalog(
                            if capture_only {
                                "capture.export_failed"
                            } else {
                                "plot.export_failed"
                            },
                            &[("reason", &error_text(&error))],
                        ),
                    }
                } else {
                    match self.export_plot(&target) {
                        // Clean success only when nothing was dropped; a partial
                        // export is reported as such, never as a clean success.
                        Ok(outcome) if outcome.dropped == 0 => {
                            catalog("plot.exported", &[("path", &target.display_name)])
                        }
                        Ok(outcome) => catalog(
                            "plot.exported_partial",
                            &[
                                ("path", &target.display_name),
                                ("count", &outcome.dropped.to_string()),
                            ],
                        ),
                        Err(error) => {
                            catalog("plot.export_failed", &[("reason", &error_text(&error))])
                        }
                    }
                }
            }
        };
        self.set_status_message(status)?;
        Ok(())
    }

    /// Write the lossy drawing export for `target`'s extension (the `EXPORT`
    /// command, ADR-0041 D2/D4).
    ///
    /// Every extension — `.dxf`, `.dwg` and the connector keys
    /// `.stl`/`.obj`/`.ply`/`.off`/`.coff`/`.ifc`/`.skp` — is dispatched through
    /// the connector registry ([`HostController::export_connector`]), so the
    /// writer's own [`cad_connector_core::CompatReport`] is the single source of the
    /// counts, the verdict and the note codes. Any other extension fails.
    ///
    /// **Overwriting is allowed** (ADR-0041 D4): a target that names the opened
    /// source is a deliberate user choice, not a refusal. The previous bytes are
    /// protected by the platform's atomic write (the Linux carrier keeps a
    /// `<name>.<ext>.bak`); the host adds no identity guard of its own.
    ///
    /// After the bytes are durable, the report is recorded in the in-memory
    /// `Document.compat` table (the next `.ymodel` save persists it). A recording
    /// failure never fails the save: the file is already written.
    ///
    /// `forced` is the writer a typed `EXPORT <TOKEN>` fixed for this interaction
    /// (ADR-0052). The classification below is still derived from the **chosen
    /// target's extension**, which remains the authority: a forced writer that
    /// disagrees with it is refused as `export.format_mismatch` **before** any
    /// bytes are produced or written, never silently written as the other format.
    fn export_save(
        &self,
        target: &FileTarget,
        forced: Option<&'static str>,
    ) -> Result<SaveOutcome, SaveFailure> {
        let (wrote_dwg, format_id): (bool, &'static str) =
            match policy::save_format(&policy::extension_of(&target.display_name)) {
                SaveFormat::Dwg => (true, "dwg"),
                SaveFormat::Dxf => (false, "dxf"),
                // Every other supported extension is a connector export key
                // (`stl`, `obj`, `ply`, `off`, `coff`, `ifc`, `skp`).
                SaveFormat::Connector(id) => (false, id),
                SaveFormat::NoExtension => {
                    return Err(SaveFailure::Reason(self.message("save.no_extension", &[])))
                }
                SaveFormat::Unknown(ext) => {
                    return Err(SaveFailure::Reason(
                        self.message("save.unknown_format", &[("ext", &ext)]),
                    ))
                }
            };
        if let Some(requested) = forced {
            // The extension, not the token, decides: `.coff` classifies to the
            // `off` writer, so `EXPORT COFF` matched against `.coff` or `.off`
            // both succeed while `EXPORT GLB` against `.dxf` is refused.
            if requested != format_id {
                return Err(SaveFailure::Reason(format!(
                    "export.format_mismatch: requested {requested}, target .{} is {format_id}",
                    policy::extension_of(&target.display_name)
                )));
            }
        }
        // Install the configured Save-As options on the controller first: the
        // ACIS payload version and DXF container are host settings, and the DXF
        // and DWG lanes read them when they build their request. The mesh/IFC/SKP
        // writers ignore them. A DWG is always AC1032, so the registry names the
        // DWG's own container for that format.
        let options = self.export_options();
        self.controller.borrow_mut().set_export_options(options);
        // The connector lane: the registry is the dispatch authority (DXF/DWG
        // included) and the writer's own report supplies both the counts and the
        // verdict.
        let output = self
            .controller
            .borrow()
            .export_connector(format_id)
            .map_err(|error| SaveFailure::Reason(error_text(&error)))?;
        self.files
            .write_atomic(target, &output.bytes)
            .map_err(|error| SaveFailure::Reason(error_text(&error)))?;
        // The file is durable; recording the report is metadata. A failure here
        // (no document open, a poisoned slot) must not turn a written file into a
        // failed save, so it is deliberately ignored. The next `.ymodel` save
        // persists whatever was recorded.
        let _ = self
            .controller
            .borrow_mut()
            .record_export_report(&output.report);
        let dxf_or_dwg = format_id == "dxf" || format_id == "dwg";
        Ok(SaveOutcome {
            converted: output.report.counts.converted,
            dropped: output.report.counts.dropped,
            completeness: output.report.completeness,
            wrote_dwg,
            connector: if dxf_or_dwg { None } else { Some(format_id) },
            // The ACIS notes are produced by the acadrust DXF/DWG adapter and
            // copied verbatim into the shared report; no other lane writes them.
            acis_sat_ac1024: output
                .report
                .entries
                .iter()
                .any(|entry| entry.code == "export.note.acis_sat_text_version"),
            acis_sab_dwg: output
                .report
                .entries
                .iter()
                .any(|entry| entry.code == "export.note.acis_sab_dwg"),
            acis_sab_dxf: output
                .report
                .entries
                .iter()
                .any(|entry| entry.code == "export.note.acis_sab_dxf"),
        })
    }
}
