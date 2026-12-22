//! The named page-setup library writes (`PAGESETUP APPLY|MODIFY|SAVE|RENAME|DELETE`).
//!
//! The library itself lives in the session store (`SessionState::page_setups`)
//! and is persisted in the drawing header (`variables.page_setups`). The
//! operations split into two groups:
//!
//! * `SAVE <name> <layout>` captures that layout's **effective** page setup —
//!   its stored `PLOTSETTINGS` row (including the read-only device/style names),
//!   or the documented default page the reader reports for a layout with none —
//!   into the library. An existing name (case-insensitively) is replaced and
//!   moves to the newest position, which is the Plot dialog's `Add` overwrite
//!   rule. It never touches any layout row, so overwriting a name does **not**
//!   propagate to layouts bound to it (use `MODIFY` for the propagation).
//! * `RENAME`/`DELETE` edit the library only; `DELETE` refuses with
//!   `pagesetup.in_use` while any layout is bound to the name.
//! * `APPLY <name> <layout>` copies the whole named row (device/style included)
//!   onto that layout and records the binding `page_setup_name = Some(name)`.
//! * `MODIFY <name> <paper> <width> <height> [<num>:<den>] [0|90|180|270]`
//!   updates the named row and propagates the whole updated row to every layout
//!   bound to the name.
//!
//! `RENAME`/`MODIFY` propagate to the bound layouts in **one** transaction and
//! one undo step (`apply_layout_changes` + one `LayoutPatch` per layout). The
//! library row itself is session/header state and, like every other library
//! write, is not part of the drawing undo stack.
//!
//! Every refusal is a stable name: `pagesetup.name_empty`/`name_control`/
//! `name_too_long`/`paper_name` (validated by [`cad_db::NamedPageSetup`]),
//! `pagesetup.unknown_name`, `pagesetup.name_duplicate`, `pagesetup.in_use`,
//! `pagesetup.invalid_paper`/`invalid_scale` and the drawing's own
//! `layout.unknown`/`layout.ambiguous`. Nothing is silently repaired.

use super::*;

/// Layout ids whose stored page setup is bound to `name` (case-insensitively),
/// in `LayoutId` order.
fn bound_layout_ids(drawing: &DrawingDatabase, name: &str) -> Vec<LayoutId> {
    let wanted = name.trim();
    let mut ids: Vec<LayoutId> = drawing
        .layouts()
        .filter(|layout| {
            drawing
                .plot_settings(layout.id)
                .and_then(|record| record.page_setup_name.as_deref())
                .is_some_and(|bound| bound.eq_ignore_ascii_case(wanted))
        })
        .map(|layout| layout.id)
        .collect();
    ids.sort_by_key(|id| id.0);
    ids
}

/// The layout display names bound to `name`, for the refusal/report message.
fn bound_layout_names(drawing: &DrawingDatabase, ids: &[LayoutId]) -> Vec<String> {
    ids.iter()
        .filter_map(|id| drawing.layout(*id).map(|layout| layout.name.clone()))
        .collect()
}

fn unknown_page_setup(name: &str) -> CadError {
    CadError::InvalidInput(format!(
        "pagesetup.unknown_name: no page setup named {:?}",
        name.trim()
    ))
}

impl Application {
    /// Replace the given layouts' plot rows in one transaction and one undo step.
    ///
    /// Returns the transaction's `ChangeSet` when at least one layout changed;
    /// an empty list is a no-op (no revision, no undo entry).
    fn publish_bound_plot_rows(
        &mut self,
        document_id: DocumentId,
        drawing: &DrawingDatabase,
        updates: Vec<(LayoutId, cad_db::PlotSettingsRecord)>,
        label: &str,
    ) -> CadResult<Option<Arc<cad_db::ChangeSet>>> {
        if updates.is_empty() {
            return Ok(None);
        }
        let transaction = next_transaction_id();
        let mut candidate = drawing.clone();
        let mut changes = Vec::with_capacity(updates.len());
        let mut patches = Vec::with_capacity(updates.len());
        for (id, record) in updates {
            let Some(before) = layout_row(drawing, id) else {
                continue;
            };
            let after = cad_db::LayoutRow {
                layout: before.layout.clone(),
                plot: Some(record),
            };
            changes.push((id, Some(after.clone())));
            patches.push(layout_patch(id, Some(before), Some(after)));
        }
        if changes.is_empty() {
            return Ok(None);
        }
        let change_set = candidate.apply_layout_changes(label, transaction, &changes)?;
        self.publish_layout_record(document_id, candidate, transaction, label, patches)?;
        Ok(Some(Arc::new(change_set)))
    }

    /// Apply one `PAGESETUP APPLY|MODIFY|SAVE|RENAME|DELETE` library write.
    pub(crate) fn page_setup_library_write(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        payload: &LayoutPayload,
    ) -> CadResult<CommandOutcome> {
        match payload {
            LayoutPayload::PageSetupApply { name, layout } => {
                let resolved = name.trim();
                let setup = session
                    .page_setups
                    .resolve(resolved)
                    .cloned()
                    .ok_or_else(|| unknown_page_setup(resolved))?;
                let document_id = command.document;
                let drawing = self.drawing(document_id)?.clone();
                let (id, layout_name, _) = resolve_layout_name(&drawing, layout)?;
                let record = setup.bound_record(id);
                let before = layout_row(&drawing, id);
                let transaction = next_transaction_id();
                let mut candidate = drawing;
                let change_set = candidate.set_plot_settings(
                    id,
                    record.clone(),
                    transaction,
                    "pagesetup apply",
                )?;
                let after = layout_row(&candidate, id);
                self.publish_layout_record(
                    document_id,
                    candidate,
                    transaction,
                    "pagesetup apply",
                    vec![layout_patch(id, before, after)],
                )?;
                let (width, height) = record.rotated_size();
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: Some(Arc::new(change_set)),
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "pagesetup.applied".into(),
                        message: format!(
                            "PAGESETUP: applied named page setup {:?} ({} x {} after rotation, \
                             scale {}:{} rotation {}°) to layout {} ({:?}) and bound it",
                            setup.name,
                            width,
                            height,
                            record.scale_numerator,
                            record.scale_denominator,
                            record.rotation.to_degrees(),
                            id.0,
                            layout_name
                        ),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            LayoutPayload::PageSetupModify {
                name,
                paper,
                scale,
                rotation,
            } => {
                let stored = session
                    .page_setups
                    .resolve(name)
                    .cloned()
                    .ok_or_else(|| unknown_page_setup(name))?;
                validate_paper_setup(paper, "pagesetup")?;
                let (numerator, denominator) = scale.unwrap_or((1.0, 1.0));
                if !numerator.is_finite()
                    || !denominator.is_finite()
                    || numerator <= 0.0
                    || denominator <= 0.0
                {
                    return Err(CadError::InvalidInput(
                        "pagesetup.invalid_scale: the page-setup scale must be finite and > 0"
                            .into(),
                    ));
                }
                let modified = cad_db::NamedPageSetup {
                    paper_size_name: paper.name.trim().to_string(),
                    paper_width: paper.width,
                    paper_height: paper.height,
                    scale_numerator: numerator,
                    scale_denominator: denominator,
                    rotation: *rotation,
                    ..stored.clone()
                };
                modified.validate()?;
                let document_id = command.document;
                let drawing = self.drawing(document_id)?.clone();
                let bound = bound_layout_ids(&drawing, &stored.name);
                let updates: Vec<(LayoutId, cad_db::PlotSettingsRecord)> = bound
                    .iter()
                    .map(|id| (*id, modified.bound_record(*id)))
                    .collect();
                let changes = self.publish_bound_plot_rows(
                    document_id,
                    &drawing,
                    updates,
                    "pagesetup modify",
                )?;
                // The library row changes only after the layout propagation
                // succeeded; the modified entry was validated above, so this
                // cannot fail on an existing name.
                session.page_setups.replace_in_place(modified)?;
                let propagated = bound_layout_names(&drawing, &bound);
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes,
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "pagesetup.modified".into(),
                        message: format!(
                            "PAGESETUP: modified named page setup {:?} and propagated it to {} \
                             bound layout(s){}{}",
                            stored.name,
                            propagated.len(),
                            if propagated.is_empty() { "" } else { ": " },
                            propagated.join(", ")
                        ),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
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
                // Rename a candidate library first so every refusal (unknown old,
                // invalid/duplicate new) happens before any layout is written.
                let mut candidate_library = session.page_setups.clone();
                candidate_library.rename(old, new)?;
                let new_name = new.trim().to_string();
                let document_id = command.document;
                let drawing = self.drawing(document_id)?.clone();
                let bound = bound_layout_ids(&drawing, old);
                let updates: Vec<(LayoutId, cad_db::PlotSettingsRecord)> = bound
                    .iter()
                    .filter_map(|id| {
                        drawing.plot_settings(*id).cloned().map(|mut record| {
                            record.page_setup_name = Some(new_name.clone());
                            (*id, record)
                        })
                    })
                    .collect();
                let changes = self.publish_bound_plot_rows(
                    document_id,
                    &drawing,
                    updates,
                    "pagesetup rename",
                )?;
                session.page_setups = candidate_library;
                let propagated = bound_layout_names(&drawing, &bound);
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes,
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "pagesetup.renamed".into(),
                        message: format!(
                            "PAGESETUP: renamed page setup {:?} to {:?} ({} bound layout(s){}{})",
                            old.trim(),
                            new_name,
                            propagated.len(),
                            if propagated.is_empty() { "" } else { ": " },
                            propagated.join(", ")
                        ),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            LayoutPayload::PageSetupDelete { name } => {
                let wanted = name.trim();
                let Some(setup) = session.page_setups.resolve(wanted).cloned() else {
                    return Err(unknown_page_setup(wanted));
                };
                let document_id = command.document;
                let drawing = self.drawing(document_id)?.clone();
                let bound = bound_layout_ids(&drawing, &setup.name);
                if !bound.is_empty() {
                    let layouts = bound_layout_names(&drawing, &bound);
                    return Err(CadError::InvalidInput(format!(
                        "pagesetup.in_use: page setup {:?} is still bound to layout(s) {}; \
                         unbind or rename it before deleting",
                        setup.name,
                        layouts.join(", ")
                    )));
                }
                if !session.page_setups.remove(wanted) {
                    return Err(unknown_page_setup(wanted));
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
                 Layout(PageSetupApply|PageSetupModify|PageSetupSave|PageSetupRename|\
                 PageSetupDelete) payload"
                    .into(),
            )),
        }
    }
}
