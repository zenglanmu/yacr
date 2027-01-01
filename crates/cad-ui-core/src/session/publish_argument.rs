impl CadSession {
    /// Apply one typed `PUBLISH` line (the PDF subset or the current-drawing
    /// DSD subset).
    pub(super) fn publish_argument(&self, argument: &str, _text: &str) -> Result<(), String> {
        let parsed = match parse_publish_argument(argument) {
            Ok(parsed) => parsed,
            Err(reason) => return self.refuse_argument(reason),
        };
        // Authorize through the same gate the command layer uses before any
        // rendering or host I/O.
        if let Err(error) = self
            .core
            .controller
            .borrow()
            .session
            .authorize(CommandId::Extended(ExtendedCommandId::Publish))
        {
            return Err(cad_error_text(&error));
        }
        match parsed {
            PublishArguments::Pdf { path, layouts } => self.publish_pdf_subset(path, layouts),
            PublishArguments::Dsd {
                sheet_list,
                pdf_path,
            } => self.publish_dsd_subset(&sheet_list, &pdf_path),
        }
    }

    /// The existing `PUBLISH PDF <path.pdf> [layout...]` subset.
    fn publish_pdf_subset(&self, path: String, layouts: Vec<String>) -> Result<(), String> {
        // Resolve the pages and check the bounded page budget **before** the
        // host renders anything: the drawing is the authority for both the
        // named layouts and the non-empty paper subset.
        let (selected, page_count) = {
            let controller = self.core.controller.borrow();
            let Some(drawing) = controller.drawing() else {
                return self.refuse_argument(
                    "publish.no_document: no drawing is open; nothing was written".into(),
                );
            };
            if layouts.is_empty() {
                let count = drawing
                    .layouts()
                    .filter(|layout| {
                        layout.id != LayoutId(0)
                            && !(drawing.layout_entities(layout.id).is_empty()
                                && layout.viewports.is_empty())
                    })
                    .count();
                (None, count)
            } else {
                match resolve_selected_layouts(drawing.as_ref(), &layouts) {
                    Ok(ids) => {
                        let count = ids.len();
                        (Some(ids), count)
                    }
                    Err(reason) => return self.refuse_argument(reason),
                }
            }
        };
        if page_count > cad_host::save::MAX_PDF_LAYOUT_PAGES {
            return self.refuse_argument(page_budget_reason(page_count));
        }
        let rendered = match &selected {
            Some(ids) => self.core.export_pdf_layouts_selected(ids),
            None => self.core.export_pdf_layouts(),
        };
        let export = match rendered {
            Ok(export) => export,
            Err(error) => {
                return self.refuse_argument(format!(
                    "publish.render_failed: {}; nothing was written",
                    cad_error_text(&error)
                ))
            }
        };
        if export.page_names.is_empty() {
            let skipped = skipped_suffix(&export.skipped_empty);
            return self.refuse_argument(format!(
                "publish.no_layout: this drawing has no non-empty paper-space layout to publish\
                 {skipped} (layout id 0 is the reserved model row, never a PDF page); nothing \
                 was written"
            ));
        }
        if let Err(error) = self
            .core
            .resources
            .write_named_file(Path::new(&path), &export.bytes)
        {
            return self.refuse_argument(write_reason(&path, &error));
        }
        self.core.record_command("PUBLISH");
        *self.error.borrow_mut() = None;
        let mut line = format!(
            "PUBLISH: wrote {} page(s) to {} ({} bytes) from layout(s) {}; the drawing was not \
             modified",
            export.page_names.len(),
            path,
            export.bytes.len(),
            export.page_names.join(", "),
        );
        if !export.skipped_empty.is_empty() {
            line.push_str(&format!(
                "; skipped {} empty paper layout(s): {}",
                export.skipped_empty.len(),
                export.skipped_empty.join(", "),
            ));
        }
        if export.dropped > 0 {
            line.push_str(&format!(
                "; {} vector item(s) were reported as not representable, so the PDF is partial",
                export.dropped,
            ));
        }
        let _ = self.core.set_external_status(line);
        Ok(())
    }

    /// The current-drawing `PUBLISH DSD <path.dsd> PDF <path.pdf>` subset.
    ///
    /// Every sheet must be confirmed to belong to the open `.dwg` document and
    /// name a unique non-empty non-model layout with an empty `Setup`; only
    /// then does it publish those layouts in DSD order through the same
    /// renderer and atomic write as `PUBLISH PDF`. Any refusal happens before
    /// rendering or writing, and the drawing is never modified.
    fn publish_dsd_subset(&self, sheet_list: &str, pdf_path: &str) -> Result<(), String> {
        let current_dwg = {
            let controller = self.core.controller.borrow();
            if controller.drawing().is_none() {
                return self.refuse_argument(
                    "publish.no_document: no drawing is open; nothing was written".into(),
                );
            }
            drop(controller);
            let Some(path) = self.core.opened_source_path() else {
                return self.refuse_argument(
                    "publish.dsd.document_unconfirmed: the open document has no confirmed local \
                     source path, so DSD sheets cannot be confirmed to match it; this build \
                     publishes only DSD sheets from the current drawing; nothing was written"
                        .into(),
                );
            };
            let Some(normalized) = cad_app::dsd::normalize_drawing_path(&path.to_string_lossy())
            else {
                return self.refuse_argument(
                    "publish.dsd.document_unconfirmed: the open document's source path cannot \
                     be compared reliably; nothing was written"
                        .into(),
                );
            };
            if !cad_app::dsd::normalized_path_is_dwg(&normalized) {
                return self.refuse_argument(
                    "publish.dsd.document_unconfirmed: the open document was not opened from a \
                     .dwg file, so DSD sheets cannot be confirmed to match it; nothing was \
                     written"
                        .into(),
                );
            }
            normalized
        };
        let bytes =
            match self.core.resources.read_named_file(Path::new(sheet_list)) {
                Ok(bytes) => bytes,
                Err(NamedFileError::Unavailable) => return self.refuse_argument(
                    "unsupported-runtime: publish (this host has no filesystem for a user-named \
                     file; PUBLISH DSD reads the sheet list and writes nothing)"
                        .into(),
                ),
                Err(NamedFileError::Missing(reason)) => {
                    return self.refuse_argument(format!(
                        "publish.dsd.not_found: {sheet_list}: {reason}; nothing was written"
                    ))
                }
                Err(NamedFileError::Unreadable(reason)) => {
                    return self.refuse_argument(format!(
                        "publish.dsd.unreadable: {sheet_list}: {reason}; nothing was written"
                    ))
                }
            };
        let document = match cad_app::dsd::parse_dsd(&bytes) {
            Ok(document) => document,
            Err(reason) => return self.refuse_argument(format!("{reason}; nothing was written")),
        };
        let ids = {
            let controller = self.core.controller.borrow();
            let Some(drawing) = controller.drawing() else {
                return self.refuse_argument(
                    "publish.no_document: no drawing is open; nothing was written".into(),
                );
            };
            match resolve_dsd_sheets(drawing.as_ref(), &document, &current_dwg) {
                Ok(ids) => ids,
                Err(reason) => return self.refuse_argument(reason),
            }
        };
        if ids.len() > cad_host::save::MAX_PDF_LAYOUT_PAGES {
            return self.refuse_argument(page_budget_reason(ids.len()));
        }
        let export = match self.core.export_pdf_layouts_selected(&ids) {
            Ok(export) => export,
            Err(error) => {
                return self.refuse_argument(format!(
                    "publish.render_failed: {}; nothing was written",
                    cad_error_text(&error)
                ))
            }
        };
        if export.page_names.is_empty() {
            let skipped = skipped_suffix(&export.skipped_empty);
            return self.refuse_argument(format!(
                "publish.no_layout: this drawing has no non-empty paper-space layout to publish\
                 {skipped} (layout id 0 is the reserved model row, never a PDF page); nothing \
                 was written"
            ));
        }
        if let Err(error) = self
            .core
            .resources
            .write_named_file(Path::new(pdf_path), &export.bytes)
        {
            return self.refuse_argument(write_reason(pdf_path, &error));
        }
        self.core.record_command("PUBLISH");
        *self.error.borrow_mut() = None;
        let sheet_names: Vec<&str> = document
            .sheets
            .iter()
            .map(|sheet| sheet.sheet_name.as_str())
            .collect();
        let mut line = format!(
            "PUBLISH: wrote {} page(s) to {} ({} bytes) from DSD sheet list {} in DSD order \
             (sheet(s) {}; layout(s) {}); the drawing was not modified; DSD [Target] \
             (Type={}) and publish options were ignored; no publish log (.csv) was written",
            export.page_names.len(),
            pdf_path,
            export.bytes.len(),
            sheet_list,
            sheet_names.join(", "),
            export.page_names.join(", "),
            document.target.target_type,
        );
        if !export.skipped_empty.is_empty() {
            line.push_str(&format!(
                "; skipped {} empty paper layout(s): {}",
                export.skipped_empty.len(),
                export.skipped_empty.join(", "),
            ));
        }
        if export.dropped > 0 {
            line.push_str(&format!(
                "; {} vector item(s) were reported as not representable, so the PDF is partial",
                export.dropped,
            ));
        }
        let _ = self.core.set_external_status(line);
        Ok(())
    }
}

/// Resolve every DSD sheet to one authoritative layout of the open drawing, in
/// DSD order. Every sheet must confirm the open document's `.dwg` path, carry
/// no named page setup, not request 3D DWF, and name one non-empty, non-model,
/// unique layout; anything else is a named refusal before any write.
fn resolve_dsd_sheets(
    drawing: &cad_db::DrawingDatabase,
    document: &cad_app::dsd::DsdDocument,
    current_dwg: &str,
) -> Result<Vec<LayoutId>, String> {
    if cad_app::dsd::dsd_3d_options_requested(document) {
        return Err(
            "publish.dsd.3ddwf_unsupported: the sheet-list publish options request 3D DWF, \
             which is not modeled; nothing was written"
                .into(),
        );
    }
    let layouts: Vec<&cad_db::Layout> = drawing.layouts().collect();
    let mut selected: Vec<LayoutId> = Vec::with_capacity(document.sheets.len());
    for sheet in &document.sheets {
        if cad_app::dsd::dsd_sheet_has_3ddwf(sheet) {
            return Err(format!(
                "publish.dsd.3ddwf_unsupported: sheet `{}` requests 3D DWF (`Has3DDWF`), which \
                 is not modeled; nothing was written",
                sheet.sheet_name
            ));
        }
        let Some(dwg) = cad_app::dsd::normalize_drawing_path(&sheet.dwg) else {
            return Err(format!(
                "publish.dsd.document_unconfirmed: sheet `{}` has a DWG path that cannot be \
                 compared reliably; nothing was written",
                sheet.sheet_name
            ));
        };
        if dwg != current_dwg {
            return Err(format!(
                "publish.dsd.foreign_dwg: sheet `{}` refers to a drawing that is not the open \
                 document; this build publishes only DSD sheets from the current drawing; \
                 nothing was written",
                sheet.sheet_name
            ));
        }
        if let Some(original) = &sheet.original_sheet_path {
            if !original.trim().is_empty() {
                match cad_app::dsd::normalize_drawing_path(original) {
                    Some(normalized) if normalized == current_dwg => {}
                    _ => {
                        return Err(format!(
                            "publish.dsd.document_unconfirmed: sheet `{}` has an \
                             OriginalSheetPath that does not confirm the open document; nothing \
                             was written",
                            sheet.sheet_name
                        ))
                    }
                }
            }
        }
        if !sheet.setup.trim().is_empty() {
            return Err(format!(
                "publish.dsd.setup_unsupported: sheet `{}` names page setup `{}`; named page \
                 setups are not applied by this subset, so use an empty Setup; nothing was \
                 written",
                sheet.sheet_name,
                sheet.setup.trim()
            ));
        }
        let name = sheet.layout.as_str();
        if name.eq_ignore_ascii_case("MODEL") {
            return Err(format!(
                "publish.dsd.model_space: sheet `{}` selects the reserved model row (`{name}`); \
                 model space is not a PDF page; nothing was written",
                sheet.sheet_name
            ));
        }
        let id = match layouts.iter().find(|layout| layout.name == name) {
            Some(layout) if layout.id == LayoutId(0) => {
                return Err(format!(
                    "publish.dsd.model_space: sheet `{}` selects the reserved model row; \
                     nothing was written",
                    sheet.sheet_name
                ))
            }
            Some(layout) => layout.id,
            None => {
                let matches: Vec<&&cad_db::Layout> = layouts
                    .iter()
                    .filter(|layout| layout.name.eq_ignore_ascii_case(name))
                    .collect();
                match matches.as_slice() {
                    [] => {
                        return Err(format!(
                            "publish.dsd.missing_layout: sheet `{}` names layout `{name}`, \
                             which this drawing does not have; nothing was written",
                            sheet.sheet_name
                        ))
                    }
                    [layout] => {
                        if layout.id == LayoutId(0) {
                            return Err(format!(
                                "publish.dsd.model_space: sheet `{}` selects the reserved model \
                                 row; nothing was written",
                                sheet.sheet_name
                            ));
                        }
                        layout.id
                    }
                    _ => {
                        return Err(format!(
                            "publish.dsd.ambiguous_layout: sheet `{}` names layout `{name}`, \
                             which matches more than one layout; use the exact spelling; nothing \
                             was written",
                            sheet.sheet_name
                        ))
                    }
                }
            }
        };
        if selected.contains(&id) {
            return Err(format!(
                "publish.dsd.duplicate_layout: sheet `{}` selects a layout that is already \
                 selected by an earlier sheet; each layout can appear once; nothing was written",
                sheet.sheet_name
            ));
        }
        let layout = layouts
            .iter()
            .find(|layout| layout.id == id)
            .expect("the resolved layout id came from this drawing's layout table");
        if drawing.layout_entities(id).is_empty() && layout.viewports.is_empty() {
            return Err(format!(
                "publish.dsd.empty_layout: layout `{}` (sheet `{}`) has no paper entity and no \
                 viewport, so it has no page to publish; nothing was written",
                layout.name, sheet.sheet_name
            ));
        }
        selected.push(id);
    }
    Ok(selected)
}

fn skipped_suffix(skipped_empty: &[String]) -> String {
    if skipped_empty.is_empty() {
        String::new()
    } else {
        format!(
            "; skipped {} empty paper layout(s): {}",
            skipped_empty.len(),
            skipped_empty.join(", "),
        )
    }
}

/// The stable refusal for a page batch above [`cad_host::save::MAX_PDF_LAYOUT_PAGES`].
fn page_budget_reason(selected: usize) -> String {
    format!(
        "publish.page_budget: at most {} paper layouts can be rendered to one PDF at once; \
         this selection has {selected}; nothing was written",
        cad_host::save::MAX_PDF_LAYOUT_PAGES
    )
}

/// The stable refusal for a failed write, or the host-less runtime marker.
fn write_reason(path: &str, error: &NamedFileError) -> String {
    match error {
        NamedFileError::Unavailable => {
            "unsupported-runtime: publish (this host has no filesystem for a user-named file; \
             PUBLISH writes nothing)"
                .to_string()
        }
        NamedFileError::Missing(reason) | NamedFileError::Unreadable(reason) => {
            format!("publish.write_failed: {path}: {reason}")
        }
    }
}
