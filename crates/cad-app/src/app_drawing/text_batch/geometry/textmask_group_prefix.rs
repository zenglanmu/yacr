#![allow(unused_imports, unused_macros)]
use super::*;

/// The group-name prefix `TEXTMASK` uses for its text/mask pairs.
pub(crate) const TEXTMASK_GROUP_PREFIX: &str = "*TEXTMASK-";
/// The `*TEXTMASK-*` groups that contain `reference`.
pub(crate) fn textmask_groups_for<'a>(
    session: &'a SessionState,
    reference: &SelectionRef,
) -> Vec<&'a crate::EntityGroup> {
    session
        .textmask_groups
        .groups()
        .filter(|group| {
            group.name.starts_with(TEXTMASK_GROUP_PREFIX) && group.members.contains(reference)
        })
        .collect()
}
/// Allocate `count` fresh `*TEXTMASK-<n>` names, avoiding retained groups.
pub(crate) fn allocate_textmask_names(
    session: &SessionState,
    old_groups: &std::collections::BTreeSet<String>,
    count: usize,
) -> Vec<String> {
    let removed: std::collections::BTreeSet<String> = old_groups
        .iter()
        .map(|name| name.to_ascii_lowercase())
        .collect();
    let mut names: Vec<String> = Vec::with_capacity(count);
    let mut index = 1usize;
    while names.len() < count {
        let name = format!("{TEXTMASK_GROUP_PREFIX}{index}");
        index += 1;
        if removed.contains(&name.to_ascii_lowercase())
            || session.textmask_groups.contains(&name)
            || names
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(&name))
        {
            continue;
        }
        names.push(name);
    }
    names
}
impl Application {
    /// `TCIRCLE CIRCLE|SLOT|RECTANGLE`: draw a distance-offset boundary per text.
    pub(crate) fn text_circle(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::TextCircle(request) = &command.payload else {
            return Err(refusal(
                "tcircle.invalid_payload",
                "TCIRCLE needs a TextCircle { shape, offset_factor, size_mode } payload \
                 (type `TCIRCLE CIRCLE|SLOT|RECTANGLE [OFFSET <factor>]`)",
            ));
        };
        if !request.offset_factor.is_finite() || request.offset_factor < 0.0 {
            return Err(refusal(
                "tcircle.invalid_offset",
                format!(
                    "the TCIRCLE offset factor must be finite and non-negative, got {}",
                    request.offset_factor
                ),
            ));
        }
        let references = session.selection.refs().to_vec();
        if references.is_empty() {
            return Err(refusal(
                "tcircle.needs_selection",
                "TCIRCLE needs at least one selected Text/MText entity",
            ));
        }
        let document_id = command.document;
        let mut candidate = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .as_ref()
            .clone();
        let mut sources: Vec<(DbEntity, EstimatedTextBounds)> =
            Vec::with_capacity(references.len());
        let mut seen = std::collections::BTreeSet::new();
        for reference in &references {
            let entity = resolve_model_entity(&candidate, document_id, reference, "tcircle")?;
            require_text("tcircle", &entity)?;
            if seen.insert(entity.id) {
                let bounds = estimate_text_bounds(&entity, "tcircle")?;
                sources.push((entity, bounds));
            }
        }
        // Constant modes use the largest selected text's dimension(s) for every
        // boundary in this run; Variable uses each text's own estimated size.
        let max_width = sources
            .iter()
            .map(|(_, bounds)| bounds.width())
            .fold(f64::NEG_INFINITY, f64::max);
        let max_height = sources
            .iter()
            .map(|(_, bounds)| bounds.height())
            .fold(f64::NEG_INFINITY, f64::max);
        // Build every boundary before opening the transaction.
        let mut base_order = next_model_draw_order(&candidate);
        let mut entities = Vec::with_capacity(sources.len());
        for (source, bounds) in &sources {
            let (base_width, base_height, pad_reference) = match request.size_mode {
                TCircleSizeMode::Variable => (bounds.width(), bounds.height(), bounds.height()),
                TCircleSizeMode::ConstantBoth => (max_width, max_height, max_height),
                TCircleSizeMode::ConstantWidth => (max_width, bounds.height(), max_height),
                TCircleSizeMode::ConstantHeight => (bounds.width(), max_height, max_height),
            };
            let pad = request.offset_factor * pad_reference;
            let width = base_width + 2.0 * pad;
            let height = base_height + 2.0 * pad;
            if !pad.is_finite() || !width.is_finite() || !height.is_finite() {
                return Err(refusal(
                    "tcircle.degenerate",
                    format!("the offset bounds of text {} are not finite", source.id.0),
                ));
            }
            if matches!(
                request.shape,
                TextBoundaryShape::Slot | TextBoundaryShape::Rectangle
            ) && (width <= 0.0 || height <= 0.0)
            {
                return Err(refusal(
                    "tcircle.degenerate",
                    format!("the offset bounds of text {} enclose no area", source.id.0),
                ));
            }
            let (cx, cy) = bounds.center();
            let box_ = EstimatedTextBounds {
                min_x: cx - width * 0.5,
                min_y: cy - height * 0.5,
                max_x: cx + width * 0.5,
                max_y: cy + height * 0.5,
                z: bounds.z,
            };
            let geometry = match request.shape {
                TextBoundaryShape::Circle => {
                    let radius = 0.5 * width.hypot(height);
                    SemanticGeometry::Circle {
                        center: Point3 {
                            x: cx,
                            y: cy,
                            z: bounds.z,
                        },
                        normal: Point3 {
                            x: 0.0,
                            y: 0.0,
                            z: 1.0,
                        },
                        radius,
                    }
                }
                TextBoundaryShape::Slot => {
                    let points = box_.corners();
                    SemanticGeometry::Polyline {
                        bulges: vec![0.0, 1.0, 0.0, 1.0],
                        points,
                        closed: true,
                        width: 0.0,
                    }
                }
                TextBoundaryShape::Rectangle => {
                    let points = box_.corners();
                    SemanticGeometry::Polyline {
                        bulges: vec![0.0; points.len()],
                        points,
                        closed: true,
                        width: 0.0,
                    }
                }
            };
            let entity_id = candidate.allocate_entity_id();
            entities.push(DbEntity {
                object: cad_db::DbObject {
                    id: ObjectId(entity_id.0),
                    type_key: class_name(&geometry).to_string(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: entity_id,
                layer: source.layer,
                space: SpaceId::Model,
                geometry,
                draw_order: base_order,
            });
            base_order = base_order.saturating_add(1);
        }
        let (objects, change_set) = commit_new_rows(
            self,
            document_id,
            candidate,
            entities,
            "text circle",
            "text circle",
        )?;
        let count = objects.len();
        Ok(CommandOutcome {
            objects,
            changes: Some(change_set),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.tcircle".into(),
                message: format!(
                    "TCIRCLE {:?} ({} size, offset factor {}): drew {} boundary entities on the \
                     source layers from the estimated text bounds; the text is retained",
                    request.shape,
                    match request.size_mode {
                        TCircleSizeMode::Variable => "variable",
                        TCircleSizeMode::ConstantBoth => "constant both",
                        TCircleSizeMode::ConstantWidth => "constant width",
                        TCircleSizeMode::ConstantHeight => "constant height",
                    },
                    request.offset_factor,
                    count
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
