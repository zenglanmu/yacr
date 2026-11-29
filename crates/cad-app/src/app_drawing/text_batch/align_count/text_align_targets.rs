#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// The selected directly addressable model-space Text/MText targets with one
    /// estimated bounds each (deduplicated by entity id, first appearance wins).
    ///
    /// A non-text or unaddressable target refuses the whole command; an empty
    /// selection is `<prefix>.needs_selection`.
    pub(crate) fn text_align_targets(
        &self,
        session: &SessionState,
        document_id: DocumentId,
        prefix: &str,
    ) -> CadResult<(DrawingDatabase, Vec<(DbEntity, EstimatedTextBounds)>)> {
        let references = session.selection.refs().to_vec();
        if references.is_empty() {
            return Err(refusal(
                &format!("{prefix}.needs_selection"),
                "TEXTALIGN needs at least two selected Text/MText entities",
            ));
        }
        let candidate = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .as_ref()
            .clone();
        let mut targets = Vec::with_capacity(references.len());
        let mut seen = std::collections::BTreeSet::new();
        for reference in &references {
            let entity = resolve_model_entity(&candidate, document_id, reference, prefix)?;
            require_text(prefix, &entity)?;
            if seen.insert(entity.id) {
                let bounds = estimate_text_bounds(&entity, prefix)?;
                targets.push((entity, bounds));
            }
        }
        Ok((candidate, targets))
    }

    /// `TCOUNT <start> <step> [prefix] [suffix]`: number the selected text in
    /// reading order.
    pub(crate) fn text_count(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::TextCount(request) = &command.payload else {
            return Err(refusal(
                "tcount.invalid_payload",
                "TCOUNT needs a TextCount { start, step, prefix, suffix } payload",
            ));
        };
        if request.step <= 0 {
            return Err(refusal(
                "tcount.invalid_step",
                format!(
                    "TCOUNT step must be strictly positive, got {}",
                    request.step
                ),
            ));
        }
        let references = session.selection.refs().to_vec();
        if references.is_empty() {
            return Err(refusal(
                "tcount.needs_selection",
                "TCOUNT needs at least one selected Text/MText entity",
            ));
        }
        let document_id = command.document;
        let candidate = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .as_ref()
            .clone();
        let mut sources = Vec::with_capacity(references.len());
        let mut seen = std::collections::BTreeSet::new();
        for reference in &references {
            let entity = resolve_model_entity(&candidate, document_id, reference, "tcount")?;
            require_text("tcount", &entity)?;
            if seen.insert(entity.id) {
                sources.push(entity);
            }
        }
        // Deterministic reading order: top-to-bottom (descending Y) then
        // left-to-right (ascending X), stable — the TXT2MTXT sort.
        sources.sort_by(|first, second| {
            let (
                SemanticGeometry::Text { position: a, .. },
                SemanticGeometry::Text { position: b, .. },
            ) = (&first.geometry, &second.geometry)
            else {
                return std::cmp::Ordering::Equal;
            };
            b.y.total_cmp(&a.y).then_with(|| a.x.total_cmp(&b.x))
        });
        let mut planned: Vec<(DbEntity, DbEntity)> = Vec::new();
        for (index, before) in sources.into_iter().enumerate() {
            let number = i64::try_from(index)
                .ok()
                .and_then(|index| index.checked_mul(request.step))
                .and_then(|offset| request.start.checked_add(offset))
                .ok_or_else(|| {
                    refusal(
                        "tcount.overflow",
                        "the requested start/step/index numbering overflows i64",
                    )
                })?;
            let replacement = format!("{}{}{}", request.prefix, number, request.suffix);
            let SemanticGeometry::Text { text, .. } = &before.geometry else {
                return Err(CadError::Invariant("TCOUNT lost its text source".into()));
            };
            if *text == replacement {
                continue;
            }
            let mut after = before.clone();
            if let SemanticGeometry::Text { text, .. } = &mut after.geometry {
                *text = replacement;
            }
            planned.push((before, after));
        }
        if planned.is_empty() {
            return Ok(unchanged_outcome(
                "tcount.unchanged",
                "TCOUNT: every selected text already carries its number; nothing was written"
                    .into(),
                Vec::new(),
            ));
        }
        let (objects, change_set) = commit_text_updates(
            self,
            document_id,
            candidate,
            &planned,
            "text count",
            "text count",
        )?;
        Ok(CommandOutcome {
            objects,
            changes: Some(change_set),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.tcount".into(),
                message: format!(
                    "TCOUNT: replaced {} text entities with start {} step {} in reading order \
                     (AutoCAD per-item dialog modes are NOT implemented)",
                    planned.len(),
                    request.start,
                    request.step
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
/// The deterministic reading order DISTRIBUTE and SETSPACING share: top-to-
/// bottom (then left-to-right) for Y, left-to-right (then top-to-bottom) for X;
/// ties break on the entity id so selection order never matters.
pub(crate) fn reading_order(
    targets: &[(DbEntity, EstimatedTextBounds)],
    axis: TextAlignAxis,
) -> Vec<usize> {
    let mut order: Vec<usize> = (0..targets.len()).collect();
    match axis {
        TextAlignAxis::Y => order.sort_by(|&left, &right| {
            let (left_entity, left_bounds) = &targets[left];
            let (right_entity, right_bounds) = &targets[right];
            right_bounds
                .max_y
                .total_cmp(&left_bounds.max_y)
                .then_with(|| left_bounds.min_x.total_cmp(&right_bounds.min_x))
                .then_with(|| left_entity.id.0.cmp(&right_entity.id.0))
        }),
        TextAlignAxis::X => order.sort_by(|&left, &right| {
            let (left_entity, left_bounds) = &targets[left];
            let (right_entity, right_bounds) = &targets[right];
            left_bounds
                .min_x
                .total_cmp(&right_bounds.min_x)
                .then_with(|| right_bounds.max_y.total_cmp(&left_bounds.max_y))
                .then_with(|| left_entity.id.0.cmp(&right_entity.id.0))
        }),
    }
    order
}
/// Shift one estimated box by `delta` on `axis` (0 = X, 1 = Y).
pub(crate) fn shift_bounds(
    bounds: EstimatedTextBounds,
    delta: f64,
    axis: TextAlignAxis,
) -> EstimatedTextBounds {
    match axis {
        TextAlignAxis::X => EstimatedTextBounds {
            min_x: bounds.min_x + delta,
            max_x: bounds.max_x + delta,
            ..bounds
        },
        TextAlignAxis::Y => EstimatedTextBounds {
            min_y: bounds.min_y + delta,
            max_y: bounds.max_y + delta,
            ..bounds
        },
    }
}
/// The vertical line a text's own stored justification pins: `Top` → the top
/// edge, `Middle` → the centre, `Baseline`/`Bottom` → the bottom edge.
pub(crate) fn vertical_anchor(entity: &DbEntity, bounds: &EstimatedTextBounds) -> CadResult<f64> {
    let SemanticGeometry::Text { v_align, .. } = &entity.geometry else {
        return Err(CadError::Invariant(
            "TEXTALIGN lost its text target while reading its vertical justification".into(),
        ));
    };
    Ok(match v_align {
        TextAlignV::Top => bounds.max_y,
        TextAlignV::Middle => bounds.center().1,
        TextAlignV::Baseline | TextAlignV::Bottom => bounds.min_y,
    })
}
/// The horizontal line a text's own stored justification pins: `Left` → the
/// left edge, `Center` → the centre, `Right` → the right edge.
pub(crate) fn horizontal_anchor(entity: &DbEntity, bounds: &EstimatedTextBounds) -> CadResult<f64> {
    let SemanticGeometry::Text { h_align, .. } = &entity.geometry else {
        return Err(CadError::Invariant(
            "TEXTALIGN lost its text target while reading its horizontal justification".into(),
        ));
    };
    Ok(match h_align {
        TextAlignH::Left => bounds.min_x,
        TextAlignH::Center => bounds.center().0,
        TextAlignH::Right => bounds.max_x,
    })
}
pub(crate) fn current_mode_name(axis: TextAlignAxis) -> &'static str {
    match axis {
        TextAlignAxis::Y => "CURRENTVERTICAL",
        TextAlignAxis::X => "CURRENTHORIZONTAL",
    }
}
/// The horizontal anchor `(current, target)` a mode aligns, or `None` when the
/// mode leaves X untouched.
///
/// `min_x`/`max_x` are the extremes of the selection's union estimated box.
pub(crate) fn align_x(
    edge: TextAlignEdge,
    bounds: &EstimatedTextBounds,
    min_x: f64,
    max_x: f64,
) -> Option<(f64, f64)> {
    match edge {
        TextAlignEdge::Left
        | TextAlignEdge::TopLeft
        | TextAlignEdge::MiddleLeft
        | TextAlignEdge::BottomLeft => Some((bounds.min_x, min_x)),
        TextAlignEdge::Right
        | TextAlignEdge::TopRight
        | TextAlignEdge::MiddleRight
        | TextAlignEdge::BottomRight => Some((bounds.max_x, max_x)),
        TextAlignEdge::Center
        | TextAlignEdge::TopCenter
        | TextAlignEdge::MiddleCenter
        | TextAlignEdge::BottomCenter => Some((bounds.center().0, (min_x + max_x) * 0.5)),
        TextAlignEdge::Top | TextAlignEdge::Middle | TextAlignEdge::Bottom => None,
    }
}
/// The vertical anchor `(current, target)` a mode aligns, or `None` when the
/// mode leaves Y untouched.
pub(crate) fn align_y(
    edge: TextAlignEdge,
    bounds: &EstimatedTextBounds,
    min_y: f64,
    max_y: f64,
) -> Option<(f64, f64)> {
    match edge {
        TextAlignEdge::Top
        | TextAlignEdge::TopLeft
        | TextAlignEdge::TopCenter
        | TextAlignEdge::TopRight => Some((bounds.max_y, max_y)),
        TextAlignEdge::Bottom
        | TextAlignEdge::BottomLeft
        | TextAlignEdge::BottomCenter
        | TextAlignEdge::BottomRight => Some((bounds.min_y, min_y)),
        TextAlignEdge::Middle
        | TextAlignEdge::MiddleLeft
        | TextAlignEdge::MiddleCenter
        | TextAlignEdge::MiddleRight => Some((bounds.center().1, (min_y + max_y) * 0.5)),
        TextAlignEdge::Left | TextAlignEdge::Right | TextAlignEdge::Center => None,
    }
}
