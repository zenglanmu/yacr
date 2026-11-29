#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// Paint the enabled subset of the first selected entity's display
    /// properties onto the rest of the selection in one transaction.
    pub(crate) fn match_prop(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let settings = match_prop_settings(command)?;

        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .clone();

        // The selection's own order is the contract: first picked = source.
        let references = session.selection.refs();
        if references.len() < 2 {
            return Err(CadError::InvalidInput(format!(
                "matchprop.needs_two: MATCHPROP needs a source (the first selected entity) and \
                 at least one destination, got {} selected",
                references.len()
            )));
        }

        // Preflight **every** ref (source and destinations) before resolving a
        // value or staging anything: one non-addressable ref refuses the whole
        // command, exactly like the single-property write.
        for reference in references {
            ensure_addressable(drawing.as_ref(), command, reference)?;
        }

        let source = drawing
            .entity(references[0].entity)
            .expect("the preflight verified the source resolves")
            .clone();

        // Resolve only the enabled source values, once, against the drawing's
        // own tables.
        let targets = source_targets(&drawing, &source, &settings)?;
        let planned: Vec<&PropertyValue> = targets.iter().map(|(_, target)| target).collect();
        let source_scale = (settings.basic && settings.linetype_scale)
            .then(|| source_linetype_scale(&drawing.entity_render_attributes(source.id)));

        let mut special = SpecialReport::default();
        let mut staged_changes: Vec<StagedChange> = Vec::new();
        for reference in &references[1..] {
            let before = drawing
                .entity(reference.entity)
                .expect("the preflight verified every destination resolves")
                .clone();
            let change = plan_entity(&drawing, before.clone(), &planned);
            let change = apply_linetype_scale(&drawing, before.clone(), change, source_scale);
            if let Some(change) =
                apply_special_groups(&source, &before, change, &settings, &mut special)?
            {
                staged_changes.push(change);
            }
        }

        // Only entities that would actually change are judged by the lock rule;
        // an already-matching destination on a locked layer is a no-op. The
        // display path would accept the write, so this command owns the refusal.
        refuse_locked_changes(&drawing, &staged_changes, source.layer, &settings)?;

        let destinations = references.len() - 1;
        if staged_changes.is_empty() {
            // Nothing to write: no transaction, no ChangeSet, no history entry.
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "matchprop.unchanged".into(),
                    message: format!(
                        "MATCHPROP: all {destinations} destination entities already match source \
                         entity {} on {}{}",
                        source.id.0,
                        settings_label(&settings),
                        special.note()
                    ),
                }],
                measurement: None,
                point_report: None,
            });
        }

        let transaction = next_transaction_id();
        let mut candidate = drawing.as_ref().clone();
        let change_set = {
            let mut staged =
                candidate.begin_drawing_transaction("match entity properties", transaction)?;
            for change in &staged_changes {
                if change.after != change.before {
                    staged.update_entity(change.after.clone())?;
                }
                if let Some(attributes) = &change.after_attributes {
                    staged.update_entity_display(change.id, attributes.clone())?;
                }
            }
            staged.commit()?
        };

        // Read the committed state back so patches carry the exact stored value,
        // never a re-derivation.
        for change in &mut staged_changes {
            change.after = candidate
                .entity(change.id)
                .cloned()
                .ok_or_else(|| CadError::Invariant("edited entity vanished after commit".into()))?;
            if change.after_attributes.is_some() {
                change.after_attributes = Some(candidate.entity_render_attributes(change.id));
            }
        }

        let patches: Vec<DrawingPatch> = staged_changes
            .iter()
            .map(|change| DrawingPatch {
                id: change.id,
                before: Some(change.before.clone()),
                after: Some(change.after.clone()),
                before_state: Some(drawing.entity_display_state(change.id)),
                after_state: Some(candidate.entity_display_state(change.id)),
            })
            .collect();
        let objects: Vec<ObjectId> = staged_changes
            .iter()
            .map(|change| ObjectId(change.id.0))
            .collect();
        let count = objects.len();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: format!("match properties from {}", source.id.0),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;

        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.matchprop".into(),
                message: format!(
                    "MATCHPROP: {count} of {destinations} destination entities now match source \
                     entity {} on {}{}",
                    source.id.0,
                    settings_label(&settings),
                    special.note()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
/// Read the optional typed settings; `None` means all six properties on.
pub(crate) fn match_prop_settings(command: &Command) -> CadResult<MatchPropSettings> {
    match &command.payload {
        CommandPayload::None => Ok(MatchPropSettings::default()),
        CommandPayload::SelectionTool(payload) => match payload.as_ref() {
            SelectionToolPayload::MatchProp(settings) => Ok(*settings),
            _ => Err(CadError::InvalidInput(
                "matchprop.invalid_payload: MATCHPROP accepts only its own settings".into(),
            )),
        },
        _ => Err(CadError::InvalidInput(
            "matchprop.invalid_payload: MATCHPROP takes no payload or its typed settings".into(),
        )),
    }
}
/// Refuse a staged destination that is on, or would move onto, a locked layer.
pub(crate) fn refuse_locked_changes(
    drawing: &DrawingDatabase,
    changes: &[StagedChange],
    source_layer: LayerId,
    settings: &MatchPropSettings,
) -> CadResult<()> {
    for change in changes {
        if drawing.layer_locked(change.before.layer) {
            return Err(locked_layer_refusal(
                drawing,
                change.before.layer,
                change.id,
                "cannot modify entity",
            ));
        }
        if settings.layer
            && change.before.layer != source_layer
            && change.after.layer == source_layer
            && drawing.layer_locked(source_layer)
        {
            return Err(locked_layer_refusal(
                drawing,
                source_layer,
                change.id,
                "cannot move entity onto",
            ));
        }
    }
    Ok(())
}
pub(crate) fn locked_layer_refusal(
    drawing: &DrawingDatabase,
    layer: LayerId,
    entity: EntityId,
    action: &str,
) -> CadError {
    let name = drawing
        .layer(layer)
        .map(|row| row.name.as_str())
        .unwrap_or("<unknown>");
    CadError::InvalidInput(format!(
        "layer.locked: {action} {} on locked layer '{name}' ({}); unlock the layer first",
        entity.0, layer.0
    ))
}
/// Resolve the source's **enabled** writable properties into write targets.
///
/// One resolution per property, against the drawing's own tables, before any
/// entity is staged — so a refusal cannot depend on which destination is
/// processed first (the same ordering guarantee `SETENTITYPROPERTY` documents).
pub(crate) fn source_targets(
    drawing: &DrawingDatabase,
    source: &DbEntity,
    settings: &MatchPropSettings,
) -> CadResult<Vec<(&'static str, PropertyValue)>> {
    let mut targets = Vec::new();
    for key in property_value::SUPPORTED_KEYS {
        if !enabled(settings, key) {
            continue;
        }
        let Some(value) = property_value::property_value(drawing, source, key) else {
            return Err(CadError::Unsupported(format!(
                "matchprop.source_value: source entity {} has no writable {key} value to paint",
                source.id.0
            )));
        };
        let target = property_value::parse(drawing, key, &value)
            .map_err(|error| name_refusal(error, source.id, key, &value))?;
        targets.push((key, target));
    }
    Ok(targets)
}
pub(crate) fn enabled(settings: &MatchPropSettings, key: &str) -> bool {
    if !settings.basic {
        return false;
    }
    match key {
        "layer" => settings.layer,
        "color" => settings.color,
        "linetype" => settings.linetype,
        "lineweight" => settings.lineweight,
        "transparency" => settings.transparency,
        _ => false,
    }
}
/// Apply the enabled Special groups to one destination.
///
/// A group applies only when the **source** is of its class; a destination of
/// another class skips that group and increments the report counter. `None`
/// keeps the existing planned change untouched; a group that changes geometry
/// creates a change when the Basic group had none.
pub(crate) fn apply_special_groups(
    source: &DbEntity,
    before: &DbEntity,
    change: Option<StagedChange>,
    settings: &MatchPropSettings,
    report: &mut SpecialReport,
) -> CadResult<Option<StagedChange>> {
    if !settings.text_style && !settings.dimension_style && !settings.hatch {
        return Ok(change);
    }
    let mut after = change
        .as_ref()
        .map(|change| change.after.clone())
        .unwrap_or_else(|| before.clone());
    let mut geometry_changed = false;

    if settings.text_style {
        if let Some(source_text) = text_style_ref(&source.geometry) {
            if let Some(target_text) = text_style_ref(&before.geometry) {
                if target_text != source_text {
                    if let SemanticGeometry::Text { style, font, .. } = &mut after.geometry {
                        *style = source_text.style;
                        *font = source_text.font.clone();
                        geometry_changed = true;
                    }
                }
            } else {
                report.text_skipped += 1;
            }
        }
    }

    if settings.dimension_style {
        if let Some(source_dimension) = dimension_ref(&source.geometry) {
            if let Some(target_dimension) = dimension_ref(&before.geometry) {
                if target_dimension.style_name() != source_dimension.style_name()
                    || target_dimension.style() != source_dimension.style()
                {
                    let next = target_dimension
                        .with_style(
                            source_dimension.style_name().to_string(),
                            source_dimension.style().clone(),
                        )
                        .map_err(|error| {
                            CadError::Unsupported(format!(
                                "matchprop.special: source entity {} cannot paint its dimension \
                                 style onto entity {}: {error}",
                                source.id.0, before.id.0
                            ))
                        })?;
                    after.geometry = SemanticGeometry::Dimension(Box::new(next));
                    geometry_changed = true;
                }
            } else {
                report.dimension_skipped += 1;
            }
        }
    }

    if settings.hatch {
        if let Some(source_hatch) = hatch_ref(&source.geometry) {
            if let Some(target_hatch) = hatch_ref(&before.geometry) {
                if target_hatch.style() != source_hatch.style()
                    || target_hatch.fill() != source_hatch.fill()
                    || target_hatch.pattern_type() != source_hatch.pattern_type()
                {
                    // The target's own loops/plane (origin and elevation), seeds
                    // and pixel size are kept; only the hatch properties move.
                    let next = target_hatch.with_style_and_fill(
                        source_hatch.style(),
                        source_hatch.fill().clone(),
                        source_hatch.pattern_type(),
                    );
                    after.geometry = SemanticGeometry::Hatch(Box::new(next));
                    geometry_changed = true;
                }
            } else {
                report.hatch_skipped += 1;
            }
        }
    }

    match change {
        Some(mut change) => {
            if geometry_changed {
                change.after = after;
            }
            Ok(Some(change))
        }
        None if geometry_changed => {
            debug_assert!(after != *before, "a special group claims a geometry change");
            Ok(Some(StagedChange {
                id: before.id,
                before: before.clone(),
                after,
                after_attributes: None,
            }))
        }
        None => Ok(None),
    }
}
/// The TEXT/MTEXT style reference and its font key.
#[derive(PartialEq)]
pub(crate) struct TextStyleRef {
    style: StyleId,
    font: Option<String>,
}
pub(crate) fn text_style_ref(geometry: &SemanticGeometry) -> Option<TextStyleRef> {
    match geometry {
        SemanticGeometry::Text { style, font, .. } => Some(TextStyleRef {
            style: *style,
            font: font.clone(),
        }),
        _ => None,
    }
}
pub(crate) fn dimension_ref(geometry: &SemanticGeometry) -> Option<&DimensionGeometry> {
    match geometry {
        SemanticGeometry::Dimension(dimension) => Some(dimension),
        _ => None,
    }
}
pub(crate) fn hatch_ref(geometry: &SemanticGeometry) -> Option<&HatchGeometry> {
    match geometry {
        SemanticGeometry::Hatch(hatch) => Some(hatch),
        _ => None,
    }
}
