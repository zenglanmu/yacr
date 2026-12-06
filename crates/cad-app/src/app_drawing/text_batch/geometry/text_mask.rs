#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_drawing::draw2_batch::solid_mesh;

impl Application {
    /// `TEXTMASK`: insert a wipeout or 2D SOLID mask behind each selected text.
    ///
    /// The documented offset factor (default **0.35**) grows the estimated text
    /// box by `factor × height` on every side. `Wipeout` stores an
    /// `AcDbWipeout` and `Solid` stores a filled two-triangle mesh (`AcDbSolid`,
    /// the same representation the `SOLID` command uses); `3dface` stays a named
    /// `Unsupported` refusal because this build has no 3DFACE entity model.
    /// The text and its new mask are grouped in the existing session group store
    /// (`GROUP`), so a group-aware move/copy/erase sees them together; the DWG
    /// itself still has no association record. Re-running TEXTMASK deletes the
    /// previous `*TEXTMASK-*` group mask for each selected text and creates the
    /// new one in the same transaction.
    pub(crate) fn text_mask(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let options = match utility_payload(command) {
            Some(UtilityPayload::TextMask(options)) => *options,
            Some(_) => {
                return Err(refusal(
                    "textmask.invalid_payload",
                    "TEXTMASK does not accept another utility command's payload",
                ));
            }
            None => match command.payload {
                CommandPayload::None => TextMaskOptions::default(),
                _ => {
                    return Err(refusal(
                        "textmask.invalid_payload",
                        "TEXTMASK takes no payload or a TextMask utility payload; the current \
                         selection is the input",
                    ));
                }
            },
        };
        if options.kind == TextMaskKind::Face3d {
            return Err(CadError::Unsupported(
                "textmask.mask_type: the `3dface` mask type has no entity model in this build \
                 (there is no 3DFACE entity); use `wipeout` (`AcDbWipeout`) or `solid` \
                 (a 2D `AcDbSolid`)"
                    .into(),
            ));
        }
        if !options.offset_factor.is_finite() || options.offset_factor < 0.0 {
            return Err(refusal(
                "textmask.invalid_offset",
                format!(
                    "the mask offset factor must be finite and non-negative, got {}",
                    options.offset_factor
                ),
            ));
        }
        let references = session.selection.refs().to_vec();
        if references.is_empty() {
            return Err(refusal(
                "textmask.needs_selection",
                "TEXTMASK needs at least one selected Text/MText entity",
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
        let mut sources: Vec<(SelectionRef, DbEntity)> = Vec::with_capacity(references.len());
        let mut seen = std::collections::BTreeSet::new();
        for reference in &references {
            let entity = resolve_model_entity(&candidate, document_id, reference, "textmask")?;
            require_text("textmask", &entity)?;
            if seen.insert(entity.id) {
                sources.push((reference.clone(), entity));
            }
        }
        // Previous TEXTMASK groups/masks belonging to these texts only.
        let mut old_groups = std::collections::BTreeSet::new();
        let mut old_masks: Vec<DbEntity> = Vec::new();
        let mut old_seen = std::collections::BTreeSet::new();
        for (reference, _) in &sources {
            for group in textmask_groups_for(session, reference) {
                old_groups.insert(group.name.clone());
                for member in &group.members {
                    if member.entity == reference.entity
                        || member.document != document_id
                        || !member.instance.0.is_empty()
                        || member.sub_element.is_some()
                    {
                        continue;
                    }
                    if let Some(entity) = candidate.entity(member.entity).cloned() {
                        // The session group is the association authority: a
                        // TEXTMASK pair's non-text member is the mask, whether
                        // that is an `AcDbWipeout` (`Mask`) or the 2D SOLID
                        // (`AcDbSolid` mesh) created by `MASK SOLID`.
                        if old_seen.insert(entity.id) {
                            old_masks.push(entity);
                        }
                    }
                }
            }
        }
        let remaining_groups = session
            .textmask_groups
            .len()
            .saturating_sub(old_groups.len());
        if remaining_groups + sources.len() > session.textmask_groups.cap() {
            return Err(CadError::Unsupported(format!(
                "textmask.group_cap: grouping {} text/mask pair(s) would exceed the session group \
                 capacity of {} (currently {remaining_groups} other group(s) retained)",
                sources.len(),
                session.textmask_groups.cap()
            )));
        }
        let names = allocate_textmask_names(session, &old_groups, sources.len());
        let mut entities = Vec::with_capacity(sources.len());
        for (_, source) in &sources {
            let bounds = estimate_text_bounds(source, "textmask")?;
            if bounds.width() <= 0.0 || bounds.height() <= 0.0 {
                return Err(refusal(
                    "textmask.degenerate",
                    format!(
                        "the estimated bounds of text {} enclose no area",
                        source.id.0
                    ),
                ));
            }
            let pad = options.offset_factor
                * match &source.geometry {
                    SemanticGeometry::Text { height, .. } => *height,
                    _ => 0.0,
                };
            if !pad.is_finite() {
                return Err(refusal(
                    "textmask.degenerate",
                    format!("the offset for text {} is not finite", source.id.0),
                ));
            }
            let expanded = EstimatedTextBounds {
                min_x: bounds.min_x - pad,
                min_y: bounds.min_y - pad,
                max_x: bounds.max_x + pad,
                max_y: bounds.max_y + pad,
                z: bounds.z,
            };
            if ![
                expanded.min_x,
                expanded.min_y,
                expanded.max_x,
                expanded.max_y,
            ]
            .iter()
            .all(|value| value.is_finite())
            {
                return Err(refusal(
                    "textmask.degenerate",
                    format!("the offset bounds of text {} are not finite", source.id.0),
                ));
            }
            if expanded.width() <= 0.0 || expanded.height() <= 0.0 {
                return Err(refusal(
                    "textmask.degenerate",
                    format!("the offset bounds of text {} enclose no area", source.id.0),
                ));
            }
            let corners = expanded.corners();
            let (geometry, type_key) = if options.kind == TextMaskKind::Solid {
                // The same filled two-triangle representation `SOLID` stores.
                (SemanticGeometry::Mesh(solid_mesh(&corners)?), "AcDbSolid")
            } else {
                (
                    SemanticGeometry::Mask {
                        boundary: corners,
                        inverted: false,
                    },
                    "AcDbWipeout",
                )
            };
            let entity_id = candidate.allocate_entity_id();
            entities.push(DbEntity {
                object: cad_db::DbObject {
                    id: ObjectId(entity_id.0),
                    type_key: type_key.to_string(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: entity_id,
                layer: source.layer,
                space: SpaceId::Model,
                geometry,
                // Just below its own text. Ties with another row are resolved by
                // the renderer's existing order/id rule; unrelated rows are never
                // renumbered.
                draw_order: source.draw_order.saturating_sub(1),
            });
        }
        let delete_states: Vec<_> = old_masks
            .iter()
            .map(|mask| candidate.entity_display_state(mask.id))
            .collect();
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("text mask", transaction)?;
            for mask in &old_masks {
                staged.delete_entity(mask.id)?;
            }
            for entity in &entities {
                staged.insert_entity(entity.clone())?;
            }
            staged.commit()?
        };
        let mut patches: Vec<DrawingPatch> = old_masks
            .iter()
            .zip(delete_states)
            .map(|(mask, state)| drawing_patch_deleted(mask.id, mask.clone(), state))
            .collect();
        let mut objects = Vec::with_capacity(entities.len());
        for entity in &entities {
            let stored = candidate.entity(entity.id).cloned().ok_or_else(|| {
                CadError::Invariant("TEXTMASK: an inserted mask vanished after commit".into())
            })?;
            patches.push(drawing_patch(entity.id, None, Some(stored)));
            objects.push(ObjectId(entity.id.0));
        }
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "text mask".into(),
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
        for name in &old_groups {
            session.textmask_groups.remove(name);
        }
        for (((reference, _), mask_id), name) in sources.iter().zip(&objects).zip(&names) {
            session.textmask_groups.create(
                name,
                vec![
                    reference.clone(),
                    SelectionRef {
                        document: document_id,
                        entity: EntityId(mask_id.0),
                        instance: InstancePath::default(),
                        sub_element: None,
                    },
                ],
            );
        }
        let count = objects.len();
        let class = if options.kind == TextMaskKind::Solid {
            "AcDbSolid"
        } else {
            "AcDbWipeout"
        };
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![
                Diagnostic {
                    object: None,
                    code: "drawing.textmask".into(),
                    message: format!(
                        "TEXTMASK: inserted {count} {class} mask(s) behind the selected text \
                         with offset factor {} and created {count} session group(s)",
                        options.offset_factor
                    ),
                },
                Diagnostic {
                    object: None,
                    code: "textmask.estimated_bounds".into(),
                    message: "TEXTMASK: the mask boundary is the declared estimate (height x \
                              char_count and height, rotation ignored) expanded by the offset \
                              factor; the text and mask are grouped in the session group store \
                              (`*TEXTMASK-*`), but the DWG stores no association record"
                        .into(),
                },
            ],
            measurement: None,
            point_report: None,
        })
    }
}
