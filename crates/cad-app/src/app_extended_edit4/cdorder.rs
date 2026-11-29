#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `CDORDER`: rewrite the selection's draw order by colour index ascending,
    /// **per draw-order scope**.
    ///
    /// A scope is one [`SpaceId`] value — model space, one paper layout, or one
    /// block definition — because that is the only grouping every consumer of
    /// `draw_order` performs (`HATCHTOBACK` and `DRAWORDER` already plan per
    /// scope). With no selection the command reorders **every** scope in the
    /// document; with a selection it reorders only the scopes the selected rows
    /// live in. Candidates keep the exact set of draw-order slots they already
    /// occupy and are sorted only *among* themselves, so a non-selected row can
    /// never end up underneath a reordered one by accident.
    ///
    /// All scopes are planned before the transaction opens and staged in **one**
    /// transaction / one undo step. Nothing to do is `cdorder.unchanged` with no
    /// transaction and no revision bump.
    pub(crate) fn cdorder(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        require_none_payload(command, "CDORDER")?;
        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| invalid("cdorder", "not_addressable", "document not open"))?
            .drawing
            .clone();

        // No selection is "every row in the document" (model space, every paper
        // layout and every block definition); a selection is resolved without the
        // model-space restriction, so paper-space rows are addressable. A
        // block-instance member/sub-element stays a named refusal because it has no
        // directly addressable row of its own.
        let selected: Vec<DbEntity> = if session.selection.refs().is_empty() {
            drawing.entities().cloned().collect()
        } else {
            resolve_direct(session, &drawing, command, "cdorder", false)?
        };
        if selected.is_empty() {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "cdorder.unchanged".into(),
                    message: "CDORDER: there is no entity to reorder".into(),
                }],
                measurement: None,
                point_report: None,
            });
        }

        // One scope per `SpaceId`, iterated in the stable model → layout → block
        // order the scope model defines. `SpaceId` is neither `Ord` nor `Hash`, so
        // sorting the mapped scope keys is the honest dedup.
        let mut scopes: Vec<DrawOrderScope> = selected
            .iter()
            .map(|entity| DrawOrderScope::of(&entity.space))
            .collect();
        scopes.sort_unstable();
        scopes.dedup();

        let mut planned: Vec<(DbEntity, i64)> = Vec::new();
        let mut reports: Vec<String> = Vec::with_capacity(scopes.len());
        for scope in &scopes {
            let mut candidates: Vec<DbEntity> = selected
                .iter()
                .filter(|entity| DrawOrderScope::of(&entity.space) == *scope)
                .cloned()
                .collect();
            // Keep the exact set of draw-order slots the candidates occupy,
            // sorting only *among* them.
            let mut slots: Vec<i64> = candidates.iter().map(|entity| entity.draw_order).collect();
            slots.sort_unstable();
            candidates.sort_by_key(|entity| {
                (
                    color_index(&drawing, entity),
                    entity.draw_order,
                    entity.id.0,
                )
            });
            let mut moved = 0usize;
            for (entity, order) in candidates.into_iter().zip(slots) {
                if entity.draw_order == order {
                    continue;
                }
                moved += 1;
                planned.push((entity, order));
            }
            let label = scope.label(&drawing);
            reports.push(if moved == 0 {
                format!("{label}: already ordered")
            } else {
                format!("{label}: {moved} moved")
            });
        }
        if planned.is_empty() {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "cdorder.unchanged".into(),
                    message: "CDORDER: every entity already has the colour-index order".into(),
                }],
                measurement: None,
                point_report: None,
            });
        }

        let mut candidate = drawing.as_ref().clone();
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("cdorder", transaction)?;
            for (before, order) in &planned {
                let mut after = before.clone();
                after.draw_order = *order;
                staged.update_entity(after)?;
            }
            staged.commit()?
        };
        let mut patches = Vec::with_capacity(planned.len());
        let mut objects = Vec::with_capacity(planned.len());
        for (before, _) in planned {
            let after = candidate.entity(before.id).cloned().ok_or_else(|| {
                CadError::Invariant("CDORDER: entity vanished after commit".into())
            })?;
            objects.push(ObjectId(before.id.0));
            patches.push(drawing_patch(before.id, Some(before), Some(after)));
        }
        let count = objects.len();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "cdorder".into(),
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
                code: "cdorder.applied".into(),
                message: format!(
                    "CDORDER: rewrote the draw order of {count} entity/entities by colour index \
                     within their own scope — {}",
                    reports.join("; ")
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// Insert a batch of new model-space entities in one transaction / undo step.
    pub(crate) fn insert_products(
        &mut self,
        command: &Command,
        products: Vec<NewProduct>,
        label: &str,
    ) -> CadResult<CommandOutcome> {
        if products.is_empty() {
            return Err(invalid(label, "empty", "nothing to insert"));
        }
        let document_id = command.document;
        let document = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| invalid(label, "not_addressable", "document not open"))?;
        let mut candidate = document.drawing.as_ref().clone();
        let drawing = &mut candidate;
        let base_order = drawing
            .entities()
            .filter(|entity| entity.space == SpaceId::Model)
            .map(|entity| entity.draw_order)
            .max()
            .map(|order| order.saturating_add(1))
            .unwrap_or(0);
        let mut entities = Vec::with_capacity(products.len());
        for (index, product) in products.into_iter().enumerate() {
            if drawing.layer(product.layer).is_none() {
                return Err(invalid(
                    label,
                    "layer_missing",
                    format!("layer {} does not exist", product.layer.0),
                ));
            }
            let new_id = drawing.allocate_entity_id();
            entities.push(DbEntity {
                object: cad_db::DbObject {
                    id: ObjectId(new_id.0),
                    type_key: product.type_key,
                    revision: Revision(0),
                    source_handle: None,
                },
                id: new_id,
                layer: product.layer,
                space: SpaceId::Model,
                geometry: product.geometry,
                draw_order: base_order + index as i64,
            });
        }

        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = drawing.begin_drawing_transaction(label, transaction)?;
            for entity in &entities {
                staged.insert_entity(entity.clone())?;
            }
            staged.commit()?
        };
        let patches: Vec<DrawingPatch> = entities
            .iter()
            .map(|entity| drawing_patch(entity.id, None, Some(entity.clone())))
            .collect();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: label.into(),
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
            objects: entities
                .iter()
                .map(|entity| ObjectId(entity.id.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: Vec::new(),
            measurement: None,
            point_report: None,
        })
    }
}
/// Resolve the selection to directly addressable entities in this document.
///
/// A block-instance member or sub-element has no directly addressable identity,
/// so the whole command is refused by name instead of silently editing the
/// member's block definition. When `require_model_space` is set, paper-space
/// rows are refused too.
pub(crate) fn resolve_direct(
    session: &SessionState,
    drawing: &DrawingDatabase,
    command: &Command,
    prefix: &str,
    require_model_space: bool,
) -> CadResult<Vec<DbEntity>> {
    let references = session.selection.refs();
    if references.is_empty() {
        return Err(invalid(
            prefix,
            "selection",
            format!("{} needs at least one selected object", prefix),
        ));
    }
    let mut seen: Vec<EntityId> = Vec::new();
    let mut entities = Vec::with_capacity(references.len());
    for reference in references {
        if reference.document != command.document {
            return Err(invalid(
                prefix,
                "not_addressable",
                format!("entity {} belongs to another document", reference.entity.0),
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(unsupported(
                prefix,
                "not_addressable",
                format!(
                    "entity {} is referenced through a block instance or a sub-element",
                    reference.entity.0
                ),
            ));
        }
        if seen.contains(&reference.entity) {
            continue;
        }
        seen.push(reference.entity);
        let entity = drawing.entity(reference.entity).cloned().ok_or_else(|| {
            invalid(
                prefix,
                "not_addressable",
                format!("entity {} does not exist", reference.entity.0),
            )
        })?;
        if require_model_space && entity.space != SpaceId::Model {
            return Err(unsupported(
                prefix,
                "not_addressable",
                format!("entity {} is not in model space", entity.id.0),
            ));
        }
        if matches!(entity.space, SpaceId::Block(_)) {
            return Err(unsupported(
                prefix,
                "not_addressable",
                format!("entity {} is a block-definition member", entity.id.0),
            ));
        }
        entities.push(entity);
    }
    Ok(entities)
}
/// Reject a non-empty payload: these commands take the selection as the input.
pub(crate) fn require_none_payload(command: &Command, name: &str) -> CadResult<()> {
    if matches!(command.payload, CommandPayload::None) {
        Ok(())
    } else {
        Err(invalid(
            &name.to_ascii_lowercase().replace(' ', "_"),
            "payload",
            format!("{name} takes no payload; the current selection is the input"),
        ))
    }
}
/// The midpoint line between two parallel 3D lines.
pub(crate) fn midway_parallel_line(
    a: (Point3, Point3),
    b: (Point3, Point3),
) -> CadResult<SemanticGeometry> {
    let (a0, a1) = a;
    let (b0, b1) = b;
    let da = sub(a1, a0);
    let db = sub(b1, b0);
    let la = length(da);
    let lb = length(db);
    if la <= PARALLEL_TOLERANCE || lb <= PARALLEL_TOLERANCE {
        return Err(invalid(
            "centerline",
            "degenerate",
            "a selected LINE has zero length",
        ));
    }
    let ua = scale(da, 1.0 / la);
    let mut ub = scale(db, 1.0 / lb);
    if dot(ua, ub) < 0.0 {
        ub = scale(ub, -1.0);
    }
    if length(cross(ua, ub)) > PARALLEL_TOLERANCE {
        return Err(unsupported(
            "centerline",
            "not_parallel",
            "the two selected LINEs are not parallel within tolerance",
        ));
    }
    // Offset from line A to line B, perpendicular to A, then halved.
    let to_b = sub(b0, a0);
    let along = dot(to_b, ua);
    let offset = sub(to_b, scale(ua, along));
    let half = scale(offset, 0.5);

    let ta0: f64 = 0.0;
    let ta1: f64 = la;
    let tb0 = along;
    let tb1 = along + dot(db, ua);
    let start_t = ta0.min(ta1).max(tb0.min(tb1));
    let end_t = ta0.max(ta1).min(tb0.max(tb1));
    if end_t <= start_t + PARALLEL_TOLERANCE {
        return Err(invalid(
            "centerline",
            "no_overlap",
            "the two selected LINEs have no overlapping projection",
        ));
    }
    Ok(SemanticGeometry::Line {
        start: point_add(scale(ua, start_t), point_add(a0, half)),
        end: point_add(scale(ua, end_t), point_add(a0, half)),
    })
}
pub(crate) fn point_add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}
