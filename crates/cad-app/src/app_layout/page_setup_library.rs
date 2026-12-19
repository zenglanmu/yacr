//! The named page-setup library writes (`PAGESETUP SAVE|RENAME|DELETE`).
//!
//! These are the three library operations the Page Setup Manager and the Plot
//! dialog need, and they are header-only document edits:
//!
//! * `SAVE <name> <layout>` captures that layout's **effective** page setup —
//!   its stored `PLOTSETTINGS` row, or the documented default page the reader
//!   reports for a layout with none — into the drawing's named library. An
//!   existing name (case-insensitively) is replaced and moves to the newest
//!   position, which is the Plot dialog's `Add` overwrite rule;
//! * `RENAME <old> <new>` renames one entry in place (save order preserved);
//! * `DELETE <name>` removes one entry.
//!
//! None of them reads or writes a layout's own `PLOTSETTINGS` row: applying a
//! library entry is still the typed `PAGESETUP <layout> <paper> …` form, so the
//! two writes stay separable and a library edit cannot silently replot a sheet.
//! They also record no undo step and carry no `ChangeSet`: the library lives in
//! `document.json` (`variables.page_setups`), exactly like `LAYERSTATE SAVE`,
//! and the host marks the header dirty through its normal session-settings
//! baseline (`sync_file_settings_after_command`).
//!
//! Every refusal is a stable name: `pagesetup.name_empty`/`name_control`/
//! `name_too_long`/`paper_name` (validated by [`cad_db::NamedPageSetup`]),
//! `pagesetup.unknown_name`, `pagesetup.name_duplicate` and the drawing's own
//! `layout.unknown`/`layout.ambiguous`. Nothing is silently repaired.

use super::*;

impl Application {
    /// Apply one `PAGESETUP SAVE|RENAME|DELETE` library write.
    pub(crate) fn page_setup_library_write(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        payload: &LayoutPayload,
    ) -> CadResult<CommandOutcome> {
        match payload {
            LayoutPayload::PageSetupSave { name, layout } => {
                cad_db::validate_page_setup_name(name)?;
                let drawing = self.drawing(command.document)?;
                let (id, resolved, _) = resolve_layout_name(drawing, layout)?;
                let stored = drawing.plot_settings(id).is_some();
                let record = drawing.plot_settings_for(id);
                let setup = cad_db::NamedPageSetup::from_plot_record(&record, name)?;
                let replaced = session.page_setups.save(setup);
                let (width, height) = record.rotated_size();
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: None,
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: if replaced {
                            "pagesetup.saved_overwrite".into()
                        } else {
                            "pagesetup.saved".into()
                        },
                        message: format!(
                            "PAGESETUP: {} named page setup {:?} from layout {} ({:?}) — paper {:?} \
                             ({} x {} after rotation) scale {}:{} rotation {}°{}",
                            if replaced {
                                "overwrote"
                            } else {
                                "saved"
                            },
                            name.trim(),
                            id.0,
                            resolved,
                            record.paper_size_name,
                            width,
                            height,
                            record.scale_numerator,
                            record.scale_denominator,
                            record.rotation.to_degrees(),
                            if stored {
                                ""
                            } else {
                                " (captured the documented default page: the layout stores no \
                                 PLOTSETTINGS record)"
                            }
                        ),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            LayoutPayload::PageSetupRename { old, new } => {
                session.page_setups.rename(old, new)?;
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: None,
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "pagesetup.renamed".into(),
                        message: format!(
                            "PAGESETUP: renamed page setup {:?} to {:?}",
                            old.trim(),
                            new.trim()
                        ),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            LayoutPayload::PageSetupDelete { name } => {
                let wanted = name.trim();
                if !session.page_setups.remove(wanted) {
                    return Err(CadError::InvalidInput(format!(
                        "pagesetup.unknown_name: no page setup named {wanted:?}"
                    )));
                }
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: None,
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "pagesetup.deleted".into(),
                        message: format!("PAGESETUP: deleted page setup {wanted:?}"),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            _ => Err(CadError::InvalidInput(
                "pagesetup.invalid_payload: the named-library write needs a \
                 Layout(PageSetupSave|PageSetupRename|PageSetupDelete) payload"
                    .into(),
            )),
        }
    }
}
