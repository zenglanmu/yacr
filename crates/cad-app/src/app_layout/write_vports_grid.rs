#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// Write one `VPORTS` viewport list.
    ///
    /// Both the historical `<rows> <cols>` form (`configuration == None`) and a
    /// standard configuration (`Some`) resolve to the same equal-cell grid built
    /// by [`grid_viewports`], so they share this one validated write: one
    /// `set_layout_viewports` call, one revision and one undo step. The paper
    /// space check runs **before** the candidate is cloned or the transaction id
    /// is allocated, so a model-space request writes nothing.
    pub(crate) fn write_vports_grid(
        &mut self,
        session: &SessionState,
        command: &Command,
        rows: u32,
        cols: u32,
        configuration: Option<StandardViewportConfiguration>,
    ) -> CadResult<CommandOutcome> {
        if rows < 1 || cols < 1 {
            return Err(CadError::InvalidInput(
                "vports.invalid_grid: VPORTS needs rows and columns >= 1".into(),
            ));
        }
        let total = rows.checked_mul(cols).ok_or_else(|| {
            CadError::InvalidInput("vports.invalid_grid: VPORTS rows x columns overflows".into())
        })?;
        let layout_id = require_paper_space(session, "vports")?;
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let old_viewports = layout_viewports(&drawing, layout_id)?;
        let viewports = grid_viewports(&drawing, layout_id, rows, cols, total);
        let new_indices: Vec<usize> = (0..viewports.len()).collect();
        let transaction = next_transaction_id();
        let (change_set, frame_ids) = self.publish_layout_viewports_with_frames(
            document_id,
            drawing,
            layout_id,
            &old_viewports,
            viewports,
            session,
            transaction,
            "vports",
            &new_indices,
        )?;
        let message = match configuration {
            Some(configuration) => format!(
                "VPORTS: created the {} standard viewport configuration ({rows} x {cols} equal \
                 cells, {total} viewport(s)) in layout {} as a declared simple layout (model \
                 origin at each cell centre)",
                configuration.name(),
                layout_id.0
            ),
            None => format!(
                "VPORTS: created a {rows} x {cols} grid of {total} viewports in layout {} as a \
                 declared simple layout (equal cells, model origin at each cell centre); this is \
                 the explicit grid form, not a Standard viewport configuration",
                layout_id.0
            ),
        };
        Ok(CommandOutcome {
            objects: frame_ids.iter().map(|id| ObjectId(id.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "vports.created".into(),
                message,
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `VPSCALE <scale>`: apply a scale to the targeted viewport.
    ///
    /// `explicit` is the payload's zero-based viewport index; `None` means the
    /// session `CVPORT` current viewport of the active layout. The explicit index
    /// always wins and a stale marker refuses by name
    /// (`vpscale.current_viewport_out_of_range`), never silently retargeting the
    /// first viewport.
    ///
    /// Both forms store the documented **`1 / factor`** paper→model diagonal
    /// (`factor` is the paper/drawing ratio of the resolved scale) on the X and Y
    /// axes and keep the model point shown at the clip centre: the translation is
    /// recomputed as `anchor - new_scale * paper_center`, so the visible model
    /// window is preserved. One validated `set_layout_viewports` write, one
    /// revision, one undo step; the `CVPORT` marker itself is not written.
    pub(crate) fn vp_scale(
        &mut self,
        session: &SessionState,
        command: &Command,
        name: &str,
        explicit: Option<usize>,
    ) -> CadResult<CommandOutcome> {
        let layout_id = require_paper_space(session, "vpscale")?;
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let (scale_name, factor) = resolve_viewport_scale(&drawing, name)?;
        if !factor.is_finite() || factor <= 0.0 {
            return Err(CadError::InvalidInput(format!(
                "vpscale.invalid_factor: resolved scale {:?} has a non-finite or non-positive \
                 factor {factor}",
                scale_name
            )));
        }
        let mut viewports = layout_viewports(&drawing, layout_id)?;
        if viewports.is_empty() {
            return Err(CadError::Unsupported(format!(
                "vpscale.no_viewport: layout {} has no viewport to scale",
                layout_id.0
            )));
        }
        let index = crate::session_state::target_viewport(
            layout_id,
            explicit,
            session.viewport_marker(layout_id),
            viewports.len(),
            "vpscale",
        )?;
        let viewport = &mut viewports[index];
        if viewport.locked {
            return Err(CadError::Unsupported(format!(
                "vpscale.viewport_locked: layout {} viewport {index} is display-locked; unlock \
                 it with MVIEW UNLOCK (or the viewport_locked property) before changing its \
                 scale; nothing was changed",
                layout_id.0
            )));
        }
        // `factor` is paper/drawing, so the stored paper→model diagonal is its
        // reciprocal (model units per paper unit).
        let new_scale = 1.0 / factor;
        let center = clip_center(&viewport.clip).ok_or_else(|| {
            CadError::InvalidInput(format!(
                "vpscale.invalid_viewport: the clip of layout {} viewport {index} has no finite \
                 paper rectangle",
                layout_id.0
            ))
        })?;
        let old_scale = viewport.model_to_paper.matrix[0][0];
        let old_scale_y = viewport.model_to_paper.matrix[1][1];
        if !old_scale.is_finite()
            || !old_scale_y.is_finite()
            || old_scale <= 0.0
            || old_scale_y <= 0.0
        {
            return Err(CadError::InvalidInput(format!(
                "vpscale.invalid_viewport: layout {} viewport {index} has a non-finite or \
                 non-positive model_to_paper scale",
                layout_id.0
            )));
        }
        // Preserve the model point shown at the clip centre:
        // anchor = translation + scale * paper_center.
        let old_tx = viewport.model_to_paper.matrix[0][3];
        let old_ty = viewport.model_to_paper.matrix[1][3];
        let anchor_x = old_tx + old_scale * center.x;
        let anchor_y = old_ty + old_scale_y * center.y;
        viewport.model_to_paper.matrix[0][0] = new_scale;
        viewport.model_to_paper.matrix[1][1] = new_scale;
        viewport.model_to_paper.matrix[0][3] = anchor_x - new_scale * center.x;
        viewport.model_to_paper.matrix[1][3] = anchor_y - new_scale * center.y;
        let before = layout_row(&drawing, layout_id);
        let transaction = next_transaction_id();
        let mut candidate = drawing;
        let change_set =
            candidate.set_layout_viewports(layout_id, viewports, transaction, "vpscale")?;
        let after = layout_row(&candidate, layout_id);
        self.publish_layout_record(
            document_id,
            candidate,
            transaction,
            "vpscale",
            vec![layout_patch(layout_id, before, after)],
        )?;
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "vpscale.applied".into(),
                message: format!(
                    "VPSCALE: applied scale {:?} (paper/drawing factor {factor}) to viewport \
                     {index} of layout {}; stored model units per paper unit = {new_scale}; the \
                     target came from {} and the CVPORT marker itself was not written",
                    scale_name,
                    layout_id.0,
                    if explicit.is_some() {
                        "the explicit payload index, which overrides CVPORT"
                    } else {
                        "the session CVPORT current viewport"
                    }
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// Create one layout row and record it as one undo step.
    ///
    /// The `LAYOUT NEW` create path (the wizard uses its own combined
    /// create-plus-page-setup batch so both land in one revision).
    pub(crate) fn create_layout_with_name(
        &mut self,
        command: &Command,
        name: &str,
        label: &str,
        diagnostic_code: &str,
    ) -> CadResult<CommandOutcome> {
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        if find_layout_named(&drawing, name, None).is_some() {
            return Err(CadError::InvalidInput(format!(
                "layout.duplicate_name: a layout named {:?} already exists",
                name
            )));
        }
        let transaction = next_transaction_id();
        let mut candidate = drawing;
        let (id, change_set) = candidate.create_layout(name, transaction, label)?;
        let after = layout_row(&candidate, id);
        self.publish_layout_record(
            document_id,
            candidate,
            transaction,
            label,
            vec![layout_patch(id, None, after)],
        )?;
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: diagnostic_code.into(),
                message: format!("LAYOUT: created layout {} ({:?})", id.0, name),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// Apply one typed `PAGESETUP`/`PSETUPIN` write.
    ///
    /// Both forms store the result through
    /// [`cad_db::DrawingDatabase::set_plot_settings`] (one revision) and record
    /// exactly one [`cad_db::LayoutPatch`], so the previous plot row is restored
    /// exactly by UNDO and re-applied by REDO.
    pub(crate) fn page_setup_write(
        &mut self,
        command: &Command,
        payload: &LayoutPayload,
    ) -> CadResult<CommandOutcome> {
        match payload {
            LayoutPayload::PageSetup {
                layout,
                paper,
                scale,
                rotation,
                plot_type,
            } => {
                let document_id = command.document;
                let drawing = self.drawing(document_id)?.clone();
                let (id, resolved, _) = resolve_layout_name(&drawing, layout)?;
                let mut record = authored_plot_record(id, paper, *scale, *rotation, "pagesetup")?;
                // The typed grammar writes paper/scale/rotation only: the stored
                // read-only device and plot-style names are not part of it, so
                // keep them instead of silently dropping imported names.
                if let Some(existing) = drawing.plot_settings(id) {
                    record.device_name = existing.device_name.clone();
                    record.plot_style_sheet = existing.plot_style_sheet.clone();
                    // The stored margins (imported or authored) are not part of
                    // the grammar, so the write preserves them; a new record
                    // keeps the documented zero default from the builder.
                    record.margins = existing.margins;
                    // Without an explicit `AREA` the record keeps its stored
                    // plot area; a new record uses the builder's `Layout`.
                    if plot_type.is_none() {
                        record.plot_type = existing.plot_type;
                    }
                }
                if let Some(kind) = plot_type {
                    record.plot_type = *kind;
                }
                // Authoring the values by hand makes the layout its own page
                // setup, so any previous named-setup binding is cleared.
                record.page_setup_name = None;
                let before = layout_row(&drawing, id);
                let transaction = next_transaction_id();
                let mut candidate = drawing;
                let change_set =
                    candidate.set_plot_settings(id, record.clone(), transaction, "pagesetup")?;
                let after = layout_row(&candidate, id);
                self.publish_layout_record(
                    document_id,
                    candidate,
                    transaction,
                    "pagesetup",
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
                            "PAGESETUP: applied authored page setup '{}' ({} x {} {:?} after \
                             rotation) scale {}:{} rotation {}° to layout {} ({:?})",
                            record.paper_size_name,
                            width,
                            height,
                            record.paper_units,
                            record.scale_numerator,
                            record.scale_denominator,
                            record.rotation.to_degrees(),
                            id.0,
                            resolved
                        ),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            LayoutPayload::PageSetupIn { source, target } => {
                let document_id = command.document;
                let drawing = self.drawing(document_id)?.clone();
                let (source_id, source_name, _) = resolve_layout_name(&drawing, source)?;
                let (target_id, target_name, _) = resolve_layout_name(&drawing, target)?;
                // Only a stored record is importable. The A4 fallback is a
                // documented convenience for readers and is never promoted to a
                // real page setup.
                let mut record = drawing.plot_settings(source_id).cloned().ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "psetupin.no_source: layout {} ({:?}) stores no PLOTSETTINGS record to \
                         import; the default page is not synthesized",
                        source_id.0, source_name
                    ))
                })?;
                record.layout = target_id;
                record.provenance = cad_db::PlotProvenance::Authored;
                let before = layout_row(&drawing, target_id);
                let transaction = next_transaction_id();
                let mut candidate = drawing;
                let change_set =
                    candidate.set_plot_settings(target_id, record, transaction, "psetupin")?;
                let after = layout_row(&candidate, target_id);
                self.publish_layout_record(
                    document_id,
                    candidate,
                    transaction,
                    "psetupin",
                    vec![layout_patch(target_id, before, after)],
                )?;
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: Some(Arc::new(change_set)),
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "psetupin.applied".into(),
                        message: format!(
                            "PSETUPIN: copied the stored page setup of layout {} ({:?}) to \
                             layout {} ({:?}) as an authored record",
                            source_id.0, source_name, target_id.0, target_name
                        ),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            // Cross-drawing page-setup import is host-owned: the file read and
            // archive decode need the host's platform file seam and installed
            // `DocumentArchive`. Reaching the application layer means the
            // carrier has no such lane, so this is a named refusal rather than
            // an empty success or a source path read here.
            LayoutPayload::PageSetupImportList { .. } | LayoutPayload::PageSetupImport { .. } => {
                Err(CadError::Unsupported(
                    "psetupin.host_required: importing page setups from a .ymodel archive needs \
                     the host file/archive lane; nothing was changed"
                        .into(),
                ))
            }
            _ => Err(CadError::InvalidInput(
                "pagesetup.invalid_payload: PAGESETUP/PSETUPIN need a \
                 Layout(PageSetup|PageSetupIn) payload"
                    .into(),
            )),
        }
    }

    pub(crate) fn drawing(&self, document: DocumentId) -> CadResult<&DrawingDatabase> {
        self.workspace
            .documents
            .get(&document)
            .map(|document| document.drawing.as_ref())
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))
    }

    /// The authoritative paper-layout rows, in `LayoutId` order.
    pub(crate) fn layout_rows(&self, document: DocumentId) -> CadResult<Vec<LayoutSummary>> {
        Ok(
            crate::render_scene::layout_descriptors(self.drawing(document)?)
                .into_iter()
                .map(|descriptor| (descriptor.id, descriptor.name, descriptor.viewport_count))
                .collect(),
        )
    }
}
/// Require an active paper layout for a viewport-scoped command, returning it.
pub(crate) fn require_paper_space(session: &SessionState, prefix: &str) -> CadResult<LayoutId> {
    match &session.active_space {
        SpaceId::Paper(layout_id) => Ok(*layout_id),
        _ => Err(CadError::Unsupported(format!(
            "{prefix}.paper_space_required: the command needs an active paper layout"
        ))),
    }
}
/// The viewports of `layout_id`, cloned so a candidate can be edited independently.
pub(crate) fn layout_viewports(
    drawing: &DrawingDatabase,
    layout_id: LayoutId,
) -> CadResult<Vec<PaperViewport>> {
    drawing
        .layout(layout_id)
        .map(|layout| layout.viewports.clone())
        .ok_or_else(|| {
            CadError::InvalidInput(format!(
                "layout.unknown_id: this drawing has no layout with id {}",
                layout_id.0
            ))
        })
}
