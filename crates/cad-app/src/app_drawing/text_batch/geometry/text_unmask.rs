#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `TEXTUNMASK`: delete masks belonging to the selected text.
    ///
    /// A selected text's `*TEXTMASK-*` group names the exact mask to remove, even
    /// when the mask itself is not in the selection. Selected masks continue to
    /// use the declared estimated-bounds heuristic. No unselected, ungrouped mask
    /// is ever scanned. A `*TEXTMASK-*` group of a selected text whose mask row
    /// no longer exists is dropped as a stale association
    /// (`textunmask.stale_group`), so no orphan group survives the command; that
    /// cleanup is session state only and opens no drawing transaction.
    pub(crate) fn text_unmask(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(refusal(
                "textunmask.invalid_payload",
                "TEXTUNMASK takes no payload; the current selection is the input",
            ));
        }
        let references = session.selection.refs().to_vec();
        if references.is_empty() {
            return Err(refusal(
                "textunmask.needs_selection",
                "TEXTUNMASK needs at least one selected Text/MText or mask entity",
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
        let mut diagnostics = Vec::new();
        let mut text_bounds = Vec::new();
        let mut text_refs = Vec::new();
        let mut masks = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for reference in &references {
            let entity =
                match resolve_model_entity(&candidate, document_id, reference, "textunmask") {
                    Ok(entity) => entity,
                    Err(error) => {
                        diagnostics.push(skipped(
                            "textunmask.skipped",
                            reference.entity,
                            &error_detail(error),
                        ));
                        continue;
                    }
                };
            match &entity.geometry {
                SemanticGeometry::Text { .. } => {
                    text_refs.push(reference.clone());
                    match estimate_text_bounds(&entity, "textunmask") {
                        Ok(bounds) => text_bounds.push(bounds),
                        Err(error) => diagnostics.push(skipped(
                            "textunmask.skipped",
                            entity.id,
                            &error_detail(error),
                        )),
                    }
                }
                _ if is_textmask_mask(&entity) => {
                    if seen.insert(entity.id) {
                        masks.push(entity);
                    }
                }
                other => diagnostics.push(skipped(
                    "textunmask.skipped",
                    entity.id,
                    &format!("{} is neither text nor a mask", kind_name(other)),
                )),
            }
        }
        // Group membership is the association authority: only groups created by
        // TEXTMASK are consulted, and only for the selected text refs. A
        // TEXTMASK group always pairs one text with one mask, so a group with no
        // live mask member is a stale association (its mask was erased
        // elsewhere); it is dropped here instead of surviving as an orphan.
        let mut group_names = std::collections::BTreeSet::new();
        let mut stale_groups = std::collections::BTreeSet::new();
        for reference in &text_refs {
            for group in textmask_groups_for(session, reference) {
                group_names.insert(group.name.clone());
                let has_live_mask = group.members.iter().any(|member| {
                    member.document == document_id
                        && candidate
                            .entity(member.entity)
                            .is_some_and(is_textmask_mask)
                });
                if !has_live_mask {
                    stale_groups.insert(group.name.clone());
                }
                for member in &group.members {
                    if member.entity == reference.entity
                        || member.document != document_id
                        || !member.instance.0.is_empty()
                        || member.sub_element.is_some()
                    {
                        continue;
                    }
                    if let Some(entity) = candidate.entity(member.entity).cloned() {
                        if is_textmask_mask(&entity) && seen.insert(entity.id) {
                            masks.push(entity);
                        }
                    }
                }
            }
        }
        for name in &stale_groups {
            session.textmask_groups.remove(name);
        }
        if !stale_groups.is_empty() {
            diagnostics.push(Diagnostic {
                object: None,
                code: "textunmask.stale_group".into(),
                message: format!(
                    "TEXTUNMASK: dropped {} stale *TEXTMASK-* group(s) whose mask no longer \
                     exists ({})",
                    stale_groups.len(),
                    stale_groups.iter().cloned().collect::<Vec<_>>().join(", ")
                ),
            });
        }
        if masks.is_empty() {
            return Ok(unchanged_outcome(
                "textunmask.unchanged",
                "TEXTUNMASK: no grouped or selected mask was found; nothing was written".into(),
                diagnostics,
            ));
        }
        // With text selected, selected masks must lie inside the text bounds; a
        // group member is already the exact mask for its text and bypasses that
        // filter. With no text, every selected mask is deleted.
        let doomed: Vec<DbEntity> = if text_bounds.is_empty() {
            masks
        } else {
            masks
                .into_iter()
                .filter(|mask| {
                    group_names.iter().any(|name| {
                        session.textmask_groups.resolve(name).is_some_and(|group| {
                            group.members.iter().any(|member| {
                                member.entity == mask.id && member.document == document_id
                            })
                        })
                    }) || mask_lies_within_any(mask, &text_bounds)
                })
                .collect()
        };
        if doomed.is_empty() {
            return Ok(unchanged_outcome(
                "textunmask.unchanged",
                "TEXTUNMASK: none of the selected masks lies inside the estimated bounds of the \
                 selected text; nothing was written"
                    .into(),
                diagnostics,
            ));
        }
        let doomed_ids: std::collections::BTreeSet<EntityId> =
            doomed.iter().map(|mask| mask.id).collect();
        let mut groups_to_remove = group_names.clone();
        groups_to_remove.extend(stale_groups.iter().cloned());
        for group in session.textmask_groups.groups() {
            if group.name.starts_with(TEXTMASK_GROUP_PREFIX)
                && group
                    .members
                    .iter()
                    .any(|member| doomed_ids.contains(&member.entity))
            {
                groups_to_remove.insert(group.name.clone());
            }
        }
        let display_states: Vec<_> = doomed
            .iter()
            .map(|mask| candidate.entity_display_state(mask.id))
            .collect();
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("text unmask", transaction)?;
            for mask in &doomed {
                staged.delete_entity(mask.id)?;
            }
            staged.commit()?
        };
        let mut patches = Vec::with_capacity(doomed.len());
        let mut objects = Vec::with_capacity(doomed.len());
        for (mask, state) in doomed.iter().zip(display_states) {
            patches.push(drawing_patch_deleted(mask.id, mask.clone(), state));
            objects.push(ObjectId(mask.id.0));
        }
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "text unmask".into(),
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
        for name in &groups_to_remove {
            session.textmask_groups.remove(name);
        }
        let removed = objects.len();
        let mut all = diagnostics;
        all.push(Diagnostic {
            object: None,
            code: "drawing.textunmask".into(),
            message: format!(
                "TEXTUNMASK: deleted {removed} mask entity(ies) belonging to the selected text \
                 (session groups) and/or selected masks covered by the estimated text bounds"
            ),
        });
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: all,
            measurement: None,
            point_report: None,
        })
    }
}
/// Whether `entity` is one of the two TEXTMASK mask representations.
///
/// `Mask` is the wipeout boundary; an `AcDbSolid` is the 2D SOLID mesh. The
/// session `*TEXTMASK-*` group is still the association authority, but this
/// helper keeps a directly selected/grouped SOLID distinguishable from unrelated
/// meshes in the drawing.
pub(crate) fn is_textmask_mask(entity: &DbEntity) -> bool {
    match &entity.geometry {
        SemanticGeometry::Mask { .. } => true,
        SemanticGeometry::Mesh(_) => entity.object.type_key == "AcDbSolid",
        _ => false,
    }
}

/// Whether every boundary vertex of `mask` lies inside **any** of `boxes`.
pub(crate) fn mask_lies_within_any(mask: &DbEntity, boxes: &[EstimatedTextBounds]) -> bool {
    let points: &[Point3] = match &mask.geometry {
        SemanticGeometry::Mask { boundary, .. } => boundary,
        SemanticGeometry::Mesh(mesh) if mask.object.type_key == "AcDbSolid" => &mesh.vertices,
        _ => return false,
    };
    if points.is_empty() {
        return false;
    }
    boxes.iter().any(|box_| {
        // A small world tolerance so a boundary drawn from the same estimate
        // always matches its text (floating-point re-derivation is not exact).
        let tolerance = 1e-9 * (1.0 + box_.width().abs() + box_.height().abs());
        points.iter().all(|point| {
            point.x >= box_.min_x - tolerance
                && point.x <= box_.max_x + tolerance
                && point.y >= box_.min_y - tolerance
                && point.y <= box_.max_y + tolerance
        })
    })
}
