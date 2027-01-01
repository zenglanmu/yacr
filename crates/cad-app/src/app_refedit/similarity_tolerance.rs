#![allow(unused_imports, unused_macros)]
use super::*;

/// Relative tolerance for the placement's similarity test.
pub(crate) const SIMILARITY_TOLERANCE: f64 = 1e-9;
pub(crate) fn invalid(prefix: &str, code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{prefix}.{code}: {detail}"))
}
pub(crate) fn is_finite_transform(transform: &Transform3) -> bool {
    transform
        .matrix
        .iter()
        .flatten()
        .all(|value| value.is_finite())
}
impl Application {
    /// Route one of the four in-place block-edit selectors.
    pub(crate) fn refedit_command(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        match command.id {
            CommandId::RefEdit | CommandId::DashRefEdit => self.refedit_begin(session, command),
            CommandId::RefSet => self.refset(session, command),
            CommandId::RefClose => self.refclose(session, command),
            other => Err(CadError::Invariant(format!(
                "{other:?} is not a REFEDIT command"
            ))),
        }
    }

    /// Drop a session the drawing no longer backs (undo/redo, or a host edit that
    /// removed every extracted clone) and unhide the source reference.
    ///
    /// The session is derived state, so this is a reconciliation, not a write:
    /// no transaction, no revision, no history entry. A session with at least one
    /// surviving clone stays active — the user may still save or discard it.
    pub(crate) fn reconcile_refedit(&self, session: &mut SessionState) {
        let Some(active) = session.refedit.active() else {
            return;
        };
        let Some(document) = self.workspace.documents.get(&session.document) else {
            return;
        };
        let stale = active
            .clone_of
            .keys()
            .all(|id| document.drawing.entity(*id).is_none());
        if !stale {
            return;
        }
        let source = active.source.clone();
        session.hidden_entities.remove(&source);
        session.refedit.clear();
    }

    /// `REFEDIT` / `-REFEDIT`: extract the members of one INSERT and start the
    /// session (one transaction / one undo step).
    fn refedit_begin(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        require_none(command, "refedit")?;
        if session.refedit.is_active() {
            return Err(invalid(
                "refedit",
                "active",
                "an in-place block edit is already active; finish it with REFCLOSE SAVE|DISCARD",
            ));
        }
        // A block-definition edit (`BEDIT`) owns the model-space working copies
        // and the block table row; two edit sessions at once would let one save
        // overwrite the other's definition. Refuse before any write.
        if session.block_edit.is_active() {
            return Err(invalid(
                "refedit",
                "block_edit_active",
                "a block-definition edit is active; finish it with BCLOSE SAVE|DISCARD first",
            ));
        }
        let document_id = command.document;
        let mut candidate = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| invalid("refedit", "selection", "document not open"))?
            .drawing
            .as_ref()
            .clone();

        // --- exactly one directly addressable model-space entity ------------
        let refs = session.selection.refs();
        if refs.len() != 1 {
            return Err(invalid(
                "refedit",
                "selection",
                format!(
                    "REFEDIT needs exactly one selected model-space INSERT, got {}",
                    refs.len()
                ),
            ));
        }
        let reference = refs[0].clone();
        if !reference.instance.0.is_empty() {
            // A block-instance member is a *nested* reference: this session
            // edits exactly one top-level block reference (nesting is preserved
            // as a member, never opened). Refuse by name instead of silently
            // treating it as a top-level pick.
            return Err(invalid(
                "refedit",
                "nested",
                format!(
                    "entity {} is a block-instance member (nesting depth {}); REFEDIT opens one \
                     top-level model-space INSERT and preserves nested references as members",
                    reference.entity.0,
                    reference.instance.0.len()
                ),
            ));
        }
        if reference.document != document_id || reference.sub_element.is_some() {
            return Err(invalid(
                "refedit",
                "selection",
                format!(
                    "entity {} is not a directly addressable model-space object (sub-element)",
                    reference.entity.0
                ),
            ));
        }
        let source = candidate.entity(reference.entity).cloned().ok_or_else(|| {
            invalid(
                "refedit",
                "selection",
                format!("entity {} does not exist", reference.entity.0),
            )
        })?;
        if source.space != SpaceId::Model {
            return Err(invalid(
                "refedit",
                "selection",
                format!("entity {} is not in model space", source.id.0),
            ));
        }

        // --- the placement must be a positive-determinant similarity --------
        let SemanticGeometry::Insert {
            block, transform, ..
        } = &source.geometry
        else {
            return Err(invalid(
                "refedit",
                "not_insert",
                format!(
                    "entity {} is {}; REFEDIT needs a block reference",
                    source.id.0,
                    class_name(&source.geometry)
                ),
            ));
        };
        let block = *block;
        let transform = *transform;
        let determinant = transform.determinant();
        if !is_finite_transform(&transform)
            || !transform.is_uniform_scale(SIMILARITY_TOLERANCE)
            || !determinant.is_finite()
            || determinant <= 0.0
        {
            return Err(invalid(
                "refedit",
                "non_uniform",
                "the block reference placement is not a positive-determinant similarity (uniform \
                 scale > 0, rotation, translation); a mirrored or non-uniformly scaled reference \
                 cannot be edited in place",
            ));
        }
        let definition = candidate.block(block).cloned().ok_or_else(|| {
            invalid(
                "refedit",
                "block_missing",
                format!("block {} is not in the database", block.0),
            )
        })?;
        // An external-reference block's members are the merged copy of another
        // drawing. Editing it in place would rewrite only the local copy and
        // never write back to the referenced file, silently diverging from the
        // source. Refuse by name before any clone or session is created.
        if candidate.is_xref_block(block) {
            let xref_name = candidate
                .external_reference_for_block(block)
                .map(|reference| reference.name.clone())
                .unwrap_or_else(|| "<unknown>".to_string());
            return Err(invalid(
                "refedit",
                "xref_block_unsupported",
                format!(
                    "block {} belongs to external reference '{xref_name}'; REFEDIT cannot edit \
                     an xref in place because this build has no write-back to the referenced \
                     drawing (editing the local merged copy would silently diverge from it)",
                    block.0
                ),
            ));
        }
        let member_ids = match candidate.block_visible_entities(block) {
            Some(visible) => visible,
            None => definition.entities.clone(),
        };

        // --- extract every visible member into model space -------------------
        let base_order = candidate
            .entities()
            .filter(|entity| entity.space == SpaceId::Model)
            .map(|entity| entity.draw_order)
            .max()
            .map(|order| order.saturating_add(1))
            .unwrap_or(0);
        let mut clones: Vec<DbEntity> = Vec::with_capacity(member_ids.len());
        let mut display: Vec<(EntityId, EntityRenderAttributes)> =
            Vec::with_capacity(member_ids.len());
        let mut clone_of: BTreeMap<EntityId, EntityId> = BTreeMap::new();
        let mut members: Vec<RefEditMember> = Vec::with_capacity(member_ids.len());
        for (index, member) in member_ids.iter().enumerate() {
            let child = candidate.entity(*member).cloned().ok_or_else(|| {
                invalid(
                    "refedit",
                    "clone_failed",
                    format!("block member {} is not in the database", member.0),
                )
            })?;
            let geometry = place_in_model_space(&child.geometry, &transform)?;
            let type_key = class_name(&geometry).to_string();
            let attributes = candidate.entity_render_attributes(*member);
            let new_id = candidate.allocate_entity_id();
            let clone = DbEntity {
                object: cad_db::DbObject {
                    id: ObjectId(new_id.0),
                    type_key,
                    revision: Revision(0),
                    source_handle: None,
                },
                id: new_id,
                layer: child.layer,
                space: SpaceId::Model,
                geometry,
                draw_order: base_order + index as i64,
            };
            clone_of.insert(new_id, *member);
            members.push(RefEditMember {
                original: *member,
                display: candidate.entity_display_state(*member),
            });
            display.push((new_id, attributes));
            clones.push(clone);
        }
        if clones.is_empty() {
            return Err(invalid(
                "refedit",
                "clone_failed",
                format!(
                    "block {} has no visible member geometry to extract",
                    block.0
                ),
            ));
        }

        // --- one transaction: the clones and their display attributes -------
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("reference edit", transaction)?;
            for clone in &clones {
                staged.insert_entity(clone.clone())?;
            }
            for (id, attributes) in &display {
                staged.update_entity_display(*id, attributes.clone())?;
            }
            staged.commit()?
        };
        let patches: Vec<DrawingPatch> = clones
            .iter()
            .map(|clone| DrawingPatch {
                id: clone.id,
                before: None,
                after: Some(clone.clone()),
                before_state: None,
                after_state: Some(candidate.entity_display_state(clone.id)),
            })
            .collect();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "reference edit".into(),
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

        // --- publish the session state (never a second drawing authority) ---
        session.hidden_entities.insert(reference.clone());
        let working: BTreeSet<EntityId> = clone_of.keys().copied().collect();
        session.refedit.begin(RefEditActive {
            document: document_id,
            source: reference,
            block,
            insert_transform: transform,
            clone_of,
            working,
            members,
        });
        session.selection = SelectionSet::from_refs(clones.iter().map(|clone| SelectionRef {
            document: document_id,
            entity: clone.id,
            instance: InstancePath::default(),
            sub_element: None,
        }));

        let count = clones.len();
        Ok(CommandOutcome {
            objects: clones.iter().map(|clone| ObjectId(clone.id.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(source.id.0)),
                code: "refedit.begin".into(),
                message: format!(
                    "REFEDIT: extracted {count} member(s) of block {} into model space; the source \
                     reference {} is hidden until REFCLOSE",
                    block.0, source.id.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
/// Place one extracted member geometry in model space.
pub(crate) fn place_in_model_space(
    geometry: &SemanticGeometry,
    transform: &Transform3,
) -> CadResult<SemanticGeometry> {
    match geometry {
        // A nested INSERT is a placement, not baked geometry: compose the
        // source placement onto its own transform (the `NCOPY`/`EXPLODE` rule).
        SemanticGeometry::Insert {
            block,
            transform: nested,
            attributes,
        } => Ok(SemanticGeometry::Insert {
            block: *block,
            transform: transform.matrix_mul(nested),
            attributes: attributes.clone(),
        }),
        other => transform_geometry(other, transform).map_err(|error| {
            invalid(
                "refedit",
                "clone_failed",
                format!(
                    "block member geometry {} cannot be placed under this similarity: {error}",
                    class_name(other)
                ),
            )
        }),
    }
}
/// Inverse-transform one working clone back into block coordinates.
pub(crate) fn place_in_block_space(
    geometry: &SemanticGeometry,
    inverse: &Transform3,
) -> CadResult<SemanticGeometry> {
    match geometry {
        SemanticGeometry::Insert {
            block,
            transform: nested,
            attributes,
        } => Ok(SemanticGeometry::Insert {
            block: *block,
            transform: inverse.matrix_mul(nested),
            attributes: attributes.clone(),
        }),
        other => transform_geometry(other, inverse).map_err(|error| {
            invalid(
                "refedit",
                "clone_failed",
                format!(
                    "working geometry {} cannot be written back into the block: {error}",
                    class_name(other)
                ),
            )
        }),
    }
}
