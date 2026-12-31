// `INTERFERE`: the real pairwise interference command over the current
// selection, sharing [`Application::check_interference_pair`]'s exact engine,
// four-pair budget and named candidate reasons with `INTERFERENCECHECK`.
//
// Bare `INTERFERE` reports only. With the session flag
// [`crate::ToolParameter::InterfereCreate`] set (AutoCAD's "Create interference
// solids? [Yes/No]" answer, default No), every overlapping exact pair whose
// intersection encloses positive volume also yields one new exact
// `AcDb3dSolid`; all created bodies are committed in **one** transaction / one
// undo step. A new solid inherits the pair's **first** selected entity (in
// selection order) for its layer, space and display attributes (colour,
// linetype, lineweight, transparency); non-overlapping pairs create nothing.
//
// Pair-level restrictions keep the existing `interference.*` semantics: a mesh,
// non-closed body, missing exact B-Rep, missing modeler, busy kernel or kernel
// refusal is reported as a named candidate (never guessed or created), and at
// most four overlapping pairs take the exact boolean path per command.
use cad_db::DbObject;
use cad_domain::{EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId};
use cad_history::{DrawingPatch, DrawingUndoRecord};

impl Application {
    /// `INTERFERE`: report the exact interference of two to eight selected
    /// closed bodies; optionally create one intersection solid per pair.
    pub(crate) fn interfere(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(&command.payload, CommandPayload::None) {
            return Err(invalid(
                "interference.invalid_payload",
                "INTERFERE takes no payload; select 2 to 8 whole bodies (the create answer is \
                 the session interfereCreate flag)",
            ));
        }
        let create = session
            .tool_parameter(ToolParameter::InterfereCreate)
            .flag()
            .unwrap_or(false);
        let references = session.selection.refs().to_vec();
        if references.len() < 2 || references.len() > INTERFERENCE_MAX_ENTITIES {
            return Err(invalid(
                "interference.selection",
                format!(
                    "INTERFERE needs between 2 and {} selected bodies, got {}",
                    INTERFERENCE_MAX_ENTITIES,
                    references.len()
                ),
            ));
        }
        let drawing = self.drawing(command.document)?.clone();
        let mut rows: Vec<(EntityId, Point3, Point3)> = Vec::with_capacity(references.len());
        for reference in &references {
            if reference.document != command.document {
                return Err(invalid(
                    "interference.foreign_document",
                    "a selected body belongs to another document",
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(invalid(
                    "interference.not_addressable",
                    "INTERFERE reads whole body rows, never a block member or face/edge",
                ));
            }
            let entity = drawing.entity(reference.entity).ok_or_else(|| {
                invalid(
                    "interference.missing",
                    format!("entity {} does not exist any more", reference.entity.0),
                )
            })?;
            let (min, max) = entity_bounds(entity).ok_or_else(|| {
                invalid(
                    "interference.not_solid",
                    format!(
                        "entity {} is not a body or mesh with a finite display box",
                        entity.id.0
                    ),
                )
            })?;
            rows.push((entity.id, min, max));
        }
        for (i, row) in rows.iter().enumerate() {
            for other in &rows[i + 1..] {
                if row.0 == other.0 {
                    let message = if rows.len() == 2 {
                        "select two different bodies"
                    } else {
                        "select each body once"
                    };
                    return Err(invalid("interference.same_entity", message));
                }
            }
        }

        let mut diagnostics: Vec<Diagnostic> = Vec::with_capacity(rows.len() + 8);
        let mut created: Vec<CreatedIntersection> = Vec::new();
        {
            let mut context = PairContext {
                drawing: &drawing,
                stamp: TaskStamp::new(command.document, session.generation),
                command: "INTERFERE",
                exact_pairs_used: 0,
                diagnostics: &mut diagnostics,
                create: create.then_some(&mut created),
            };
            for (i, a) in rows.iter().enumerate() {
                for b in &rows[i + 1..] {
                    self.check_interference_pair(&mut context, a, b)?;
                }
            }
        }

        if !create || created.is_empty() {
            if create {
                diagnostics.push(Diagnostic {
                    object: None,
                    code: "interference.create_none".into(),
                    message: "INTERFERE: no pair produced an exact intersection with positive \
                              volume; no entity is created"
                        .into(),
                });
            }
            return Ok(CommandOutcome {
                objects: if create {
                    Vec::new()
                } else {
                    rows.iter().map(|(id, _, _)| ObjectId(id.0)).collect()
                },
                changes: None,
                diagnostics,
                measurement: None,
                point_report: None,
            });
        }

        // Convert every intersection body before opening the transaction: a
        // tessellation refusal leaves the drawing, revision and history untouched.
        let mut prepared: Vec<(EntityId, EntityId, cad_domain::Body3d)> =
            Vec::with_capacity(created.len());
        for item in created {
            crate::app_drawing::solids::validate_boolean_result(&item.brep)?;
            let body = crate::app_drawing::solids::solid_body(
                item.brep,
                self.solid_tessellator.as_deref(),
            )?;
            prepared.push((item.first, item.second, body));
        }

        let document_id = command.document;
        let mut candidate = drawing;
        let base_order = candidate
            .entities()
            .filter(|entity| entity.space == SpaceId::Model)
            .map(|entity| entity.draw_order)
            .max()
            .map(|order| order.saturating_add(1))
            .unwrap_or(0);
        // Allocate ids and build every row **before** the transaction borrows the
        // candidate drawing (the staged transaction holds the mutable borrow).
        let mut staged_rows: Vec<(DbEntity, cad_db::EntityDisplayState, EntityId, EntityId)> =
            Vec::with_capacity(prepared.len());
        let mut new_rows: Vec<(EntityId, EntityId, EntityId, LayerId)> = Vec::new();
        for (index, (first_id, second_id, body)) in prepared.into_iter().enumerate() {
            let first = candidate.entity(first_id).cloned().ok_or_else(|| {
                invalid(
                    "interference.missing",
                    format!("entity {} vanished before the commit", first_id.0),
                )
            })?;
            let display_state = candidate.entity_display_state(first_id);
            let new_id = candidate.allocate_entity_id();
            let entity = DbEntity {
                object: DbObject {
                    id: ObjectId(new_id.0),
                    type_key: crate::app_drawing::solids::SOLID_TYPE_KEY.to_string(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: new_id,
                layer: first.layer,
                space: first.space.clone(),
                geometry: SemanticGeometry::Body3d(Box::new(body)),
                draw_order: base_order + index as i64,
            };
            new_rows.push((new_id, first_id, second_id, first.layer));
            staged_rows.push((entity, display_state, first_id, second_id));
        }
        let transaction = crate::app_drawing::next_transaction_id();
        let change_set = {
            let mut staged =
                candidate.begin_drawing_transaction("interfere solids", transaction)?;
            for (entity, display_state, _, _) in &staged_rows {
                staged.insert_entity(entity.clone())?;
                staged.update_entity_display_state(entity.id, display_state)?;
            }
            staged.commit()?
        };

        // Read the committed rows back for the undo patches and outcomes.
        let mut patches: Vec<DrawingPatch> = Vec::with_capacity(new_rows.len());
        let mut created_ids: Vec<ObjectId> = Vec::with_capacity(new_rows.len());
        for (id, first_id, second_id, layer) in &new_rows {
            let stored = candidate.entity(*id).cloned().ok_or_else(|| {
                CadError::Invariant(format!("INTERFERE: entity {} vanished after commit", id.0))
            })?;
            let state = candidate.entity_display_state(*id);
            patches.push(DrawingPatch {
                id: *id,
                before: None,
                after: Some(stored),
                before_state: None,
                after_state: Some(state),
            });
            created_ids.push(ObjectId(id.0));
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "interference.created".into(),
                message: format!(
                    "INTERFERE: created intersection solid {} for entities {} and {} on layer {}",
                    id.0, first_id.0, second_id.0, layer.0
                ),
            });
        }
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "interfere solids".into(),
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
            objects: created_ids,
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
