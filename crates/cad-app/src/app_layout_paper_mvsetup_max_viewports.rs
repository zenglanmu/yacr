#![allow(unused_imports, unused_macros)]
use super::*;

/// The most viewports one `MVSETUP` grid may create.
///
/// AutoCAD's `MAXACTVP` default is 64 active viewports per layout; a larger grid
/// is refused by name instead of allocating an unbounded vector.
pub(crate) const MVSETUP_MAX_VIEWPORTS: u32 = 64;
/// The typed argument tokens of one command (see the module docs).
pub(crate) fn argument_tokens<'a>(command: &'a Command, name: &str) -> CadResult<&'a [String]> {
    match &command.payload {
        CommandPayload::LayerWalk(tokens) => Ok(tokens.as_slice()),
        _ => Err(CadError::InvalidInput(format!(
            "{}.invalid_argument: {name} needs its typed argument tokens, and the request \
             carried a different payload",
            name.to_ascii_lowercase()
        ))),
    }
}
/// Refuse a Viewer session before a drawing write.
pub(crate) fn require_work(session: &SessionState) -> CadResult<()> {
    if session.app_mode() == AppMode::Viewer {
        Err(CadError::PermissionDenied)
    } else {
        Ok(())
    }
}
/// The viewport a paper-space write applies to (see the module docs).
///
/// Refuses `{prefix}.no_viewport` when the layout has no viewport at all and
/// `{prefix}.invalid_viewport` for an index the layout does not contain.
pub(crate) fn target_viewport_index(
    session: &SessionState,
    layout_id: LayoutId,
    explicit: Option<usize>,
    viewports: &[PaperViewport],
    prefix: &str,
) -> CadResult<usize> {
    if viewports.is_empty() {
        return Err(CadError::Unsupported(format!(
            "{prefix}.no_viewport: layout {} has no viewport to operate on",
            layout_id.0
        )));
    }
    let index = explicit.unwrap_or_else(|| {
        session
            .maximized_viewport()
            .filter(|viewport| viewport.layout == layout_id)
            .map(|viewport| viewport.index)
            .unwrap_or(0)
    });
    if index >= viewports.len() {
        return Err(CadError::InvalidInput(format!(
            "{prefix}.invalid_viewport: layout {} has {} viewport(s); index {index} is out of \
             range",
            layout_id.0,
            viewports.len()
        )));
    }
    Ok(index)
}
impl Application {
    /// `MVSETUP <rows> <cols> <scale>`: create a scaled viewport grid.
    pub(crate) fn mv_setup(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        require_work(session)?;
        let tokens = argument_tokens(command, "MVSETUP")?;
        let [rows, cols, scale] = tokens else {
            return Err(CadError::InvalidInput(
                "mvsetup.invalid_argument: MVSETUP needs `<rows> <cols> <scale>` (for example \
                 `MVSETUP 2 2 1:100`); the align/create/scale-viewports/options/title-block \
                 prompts of the reference wizard are NOT IMPLEMENTED"
                    .into(),
            ));
        };
        let rows = parse_grid_count(rows, "rows")?;
        let cols = parse_grid_count(cols, "columns")?;
        let total = rows.checked_mul(cols).ok_or_else(|| {
            CadError::InvalidInput("mvsetup.invalid_grid: MVSETUP rows x columns overflows".into())
        })?;
        if total > MVSETUP_MAX_VIEWPORTS {
            return Err(CadError::InvalidInput(format!(
                "mvsetup.invalid_grid: MVSETUP would create {total} viewports; at most \
                 {MVSETUP_MAX_VIEWPORTS} (the MAXACTVP default) are supported"
            )));
        }
        let layout_id = require_paper_space(session, "mvsetup")?;
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let (scale_name, factor) = resolve_viewport_scale(&drawing, scale).map_err(|error| {
            CadError::InvalidInput(format!(
                "mvsetup.invalid_scale: MVSETUP could not resolve the scale {:?}: {}",
                scale.trim(),
                error_detail(error)
            ))
        })?;
        if !factor.is_finite() || factor <= 0.0 {
            return Err(CadError::InvalidInput(format!(
                "mvsetup.invalid_scale: resolved scale {:?} has the non-finite or non-positive \
                 factor {factor}",
                scale_name
            )));
        }
        // `factor` is paper/drawing, so the stored paper→model diagonal is its
        // reciprocal (model units per paper unit) — the same convention
        // `VPSCALE` writes.
        let model_per_paper = 1.0 / factor;
        if !model_per_paper.is_finite() || model_per_paper <= 0.0 {
            return Err(CadError::InvalidInput(format!(
                "mvsetup.invalid_scale: scale {:?} gives the unusable model-per-paper factor \
                 {model_per_paper}",
                scale_name
            )));
        }
        let mut viewports = grid_viewports(&drawing, layout_id, rows, cols, total);
        for viewport in &mut viewports {
            let centre = clip_center(&viewport.clip).ok_or_else(|| {
                CadError::Invariant(format!(
                    "MVSETUP: the generated grid cell of layout {} has no finite paper rectangle",
                    layout_id.0
                ))
            })?;
            // Keep the model origin at the cell centre: translation =
            // -scale * paper_centre (the `grid_viewports` convention with a
            // non-unit scale).
            viewport.model_to_paper.matrix[0][0] = model_per_paper;
            viewport.model_to_paper.matrix[1][1] = model_per_paper;
            viewport.model_to_paper.matrix[0][3] = -model_per_paper * centre.x;
            viewport.model_to_paper.matrix[1][3] = -model_per_paper * centre.y;
        }
        let old_viewports = layout_viewports(&drawing, layout_id)?;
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
            "mvsetup",
            &new_indices,
        )?;
        Ok(CommandOutcome {
            objects: frame_ids.iter().map(|id| ObjectId(id.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "mvsetup.applied".into(),
                message: format!(
                    "MVSETUP: created a {rows} x {cols} grid of {total} viewport(s) in layout {} \
                     at scale {:?} (stored model units per paper unit = {model_per_paper}); the \
                     cells are equal and cover the sheet from its origin, and this is not a \
                     Standard viewport configuration",
                    layout_id.0, scale_name
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `PSBSCALE`: scale the selected paper-space block references and the
    /// annotation text of the selected MULTILEADER/TABLE objects.
    pub(crate) fn psb_scale(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        require_work(session)?;
        require_none_payload(command, "PSBSCALE")?;
        let layout_id = require_paper_space(session, "psbscale")?;
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let (index, factor) = paper_factor(&drawing, session, layout_id, "psbscale")?;
        let sources = paper_selection(&drawing, session, command, layout_id, "psbscale")?;
        let mut planned = Vec::with_capacity(sources.len());
        for before in sources {
            let scaled = match &before.geometry {
                // Post-multiplying by a uniform scale keeps the insertion point
                // (the transform's translation) fixed and scales the block's
                // local extents — "scale the reference about its insertion
                // point".
                SemanticGeometry::Insert {
                    block, transform, ..
                } => SemanticGeometry::Insert {
                    block: *block,
                    transform: transform.matrix_mul(&Transform3::scale(factor)),
                    attributes: Vec::new(),
                },
                // A multileader or a table is a compound annotation object: its
                // own text is what the paper-space factor applies to, exactly
                // like PSTSCALE. Standalone TEXT/MTEXT stays PSTSCALE's
                // (non-overlapping) domain.
                SemanticGeometry::MultiLeader(_) | SemanticGeometry::Table(_) => {
                    scaled_annotation_text(&before.geometry, factor, "psbscale")?.ok_or_else(
                        || {
                            CadError::Invariant(format!(
                                "PSBSCALE: entity {} carries scalable text but the scale table \
                                 returned none",
                                before.id.0
                            ))
                        },
                    )?
                }
                other => {
                    return Err(CadError::Unsupported(format!(
                        "psbscale.not_block: PSBSCALE scales block references and the text of \
                         MULTILEADER/TABLE objects; entity {} is {} — use PSTSCALE for \
                         standalone TEXT/MTEXT",
                        before.id.0,
                        class_name(other)
                    )))
                }
            };
            let mut after = before.clone();
            after.geometry = scaled;
            if after.geometry != before.geometry {
                planned.push((before, after));
            }
        }
        if planned.is_empty() {
            return Ok(unchanged_outcome(
                "psbscale.unchanged",
                format!(
                    "PSBSCALE: the paper-space factor of layout {} viewport {index} is {factor}; \
                     no selected block reference would change and nothing was written",
                    layout_id.0
                ),
            ));
        }
        let count = planned.len();
        let (objects, change_set) =
            commit_entity_updates(self, document_id, drawing, &planned, "psbscale")?;
        Ok(CommandOutcome {
            objects,
            changes: Some(change_set),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "psbscale.applied".into(),
                message: format!(
                    "PSBSCALE: scaled {count} paper-space block reference/annotation object(s) by \
                     the paper/model factor {factor} of layout {} viewport {index} (insertion \
                     points and grid geometry unchanged)",
                    layout_id.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `PSTSCALE`: scale the selected paper-space text heights.
    pub(crate) fn pst_scale(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        require_work(session)?;
        require_none_payload(command, "PSTSCALE")?;
        let layout_id = require_paper_space(session, "pstscale")?;
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let (index, factor) = paper_factor(&drawing, session, layout_id, "pstscale")?;
        let sources = paper_selection(&drawing, session, command, layout_id, "pstscale")?;
        let mut planned = Vec::with_capacity(sources.len());
        for before in sources {
            let scaled = match scaled_annotation_text(&before.geometry, factor, "pstscale")? {
                Some(geometry) => geometry,
                None => {
                    return Err(CadError::Unsupported(format!(
                        "pstscale.not_text: PSTSCALE scales Text, MText, MULTILEADER text and \
                         TABLE cell text; entity {} is {}",
                        before.id.0,
                        class_name(&before.geometry)
                    )))
                }
            };
            let mut after = before.clone();
            after.geometry = scaled;
            if after.geometry != before.geometry {
                planned.push((before, after));
            }
        }
        if planned.is_empty() {
            return Ok(unchanged_outcome(
                "pstscale.unchanged",
                format!(
                    "PSTSCALE: the paper-space factor of layout {} viewport {index} is {factor}; \
                     no selected text would change and nothing was written",
                    layout_id.0
                ),
            ));
        }
        let count = planned.len();
        let (objects, change_set) =
            commit_entity_updates(self, document_id, drawing, &planned, "pstscale")?;
        Ok(CommandOutcome {
            objects,
            changes: Some(change_set),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "pstscale.applied".into(),
                message: format!(
                    "PSTSCALE: scaled the height of {count} paper-space text entity/entities by \
                     the paper/model factor {factor} of layout {} viewport {index}",
                    layout_id.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
/// Parse one `MVSETUP` grid count: a positive integer, never a silent clamp.
pub(crate) fn parse_grid_count(token: &str, label: &str) -> CadResult<u32> {
    let value = token.trim().parse::<u32>().map_err(|_| {
        CadError::InvalidInput(format!(
            "mvsetup.invalid_grid: {:?} is not a whole {label} count",
            token.trim()
        ))
    })?;
    if value == 0 {
        return Err(CadError::InvalidInput(format!(
            "mvsetup.invalid_grid: MVSETUP needs {label} >= 1"
        )));
    }
    Ok(value)
}
/// The active viewport index and its **paper units per model unit** factor.
///
/// `paper_per_model` is the direction the two paper-space scale commands need:
/// the drawing scale `1:100` means one paper unit is 100 model units, so a
/// model-space-sized quantity becomes `0.01` of it on the sheet. It is read from
/// the same [`cad_representation::viewport_transform`] the display uses, so a
/// viewport this build cannot resolve exactly is refused by name rather than
/// guessed at.
pub(crate) fn paper_factor(
    drawing: &DrawingDatabase,
    session: &SessionState,
    layout_id: LayoutId,
    prefix: &str,
) -> CadResult<(usize, f64)> {
    let viewports = layout_viewports(drawing, layout_id)?;
    let index = target_viewport_index(session, layout_id, None, &viewports, prefix)?;
    match viewport_transform(&viewports[index]) {
        ViewportState::Supported(transform) => {
            let factor = transform.paper_per_model;
            if !factor.is_finite() || factor <= 0.0 {
                return Err(CadError::InvalidInput(format!(
                    "{prefix}.invalid_viewport: layout {} viewport {index} has the unusable \
                     paper/model factor {factor}",
                    layout_id.0
                )));
            }
            Ok((index, factor))
        }
        ViewportState::Unsupported(reason) => Err(CadError::Unsupported(format!(
            "{prefix}.unsupported_viewport: layout {} viewport {index} cannot be resolved: \
             {reason}",
            layout_id.0
        ))),
    }
}
