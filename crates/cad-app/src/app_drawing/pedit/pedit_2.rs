#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `PEDIT`: apply one typed polyline option (one transaction / one undo step
    /// for a real change).
    pub(crate) fn pedit(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let request = match &command.payload {
            CommandPayload::PeditOption(option) => PeditEditCommand {
                option: v1_option(*option),
                convert: false,
            },
            CommandPayload::PeditEdit(request) => *request,
            CommandPayload::None => {
                return Err(invalid(
                    "needs_option",
                    "PEDIT needs an option: CLOSE, OPEN, JOIN, WIDTH, FIT, SPLINE <0-99>, \
                     DECURVE, LTYPE GEN, REVERSE or UNDO (e.g. `PEDIT FIT`). `Edit vertex` \
                     has no sub-menu channel and is a named refusal",
                ));
            }
            _ => {
                return Err(invalid(
                    "payload",
                    "PEDIT takes a PeditEdit or PeditOption payload; the selection is the input",
                ));
            }
        };
        self.pedit_request(session, command, request)
    }

    /// Execute one already-resolved `PEDIT` option.
    ///
    /// This is the one option executor `PEDIT` and `MPEDIT` share: `MPEDIT`
    /// resolves its selected lines to the same [`PeditEditCommand`] and calls
    /// this method verbatim, so the planners, selection rules, refusals and the
    /// one-transaction write are never duplicated between the two commands.
    pub(crate) fn pedit_request(
        &mut self,
        session: &SessionState,
        command: &Command,
        request: PeditEditCommand,
    ) -> CadResult<CommandOutcome> {
        // `UNDO` is the document undo step; it needs no selection and writes no
        // transaction of its own.
        if matches!(request.option, PeditEditOption::Undo) {
            return self.pedit_undo(command);
        }

        // `LTYPE GEN` is a capability gap independent of the selection: the
        // entity model has no linetype-generation flag, so it is refused by name
        // before any selection rule (a batch via MPEDIT gets the same reason).
        if matches!(request.option, PeditEditOption::LtypeGen { .. }) {
            return Err(unsupported(
                "ltype_gen_unsupported",
                "this build's entity model has no linetype-generation (`plinegen`) flag",
            ));
        }

        let references = session.selection.refs().to_vec();
        // `WIDTH` is the one PEDIT option with a **multi-selection** contract:
        // AutoCAD applies the typed uniform width to every selected polyline.
        // It stages all the updates in one transaction / one undo step, so it is
        // handled before the exactly-one-selection rule below.
        if let PeditEditOption::Width(width) = request.option {
            return self.pedit_width(command, &references, width, request.convert);
        }
        let joining = matches!(request.option, PeditEditOption::Join);
        if joining {
            if references.len() < 2 {
                return Err(invalid(
                    "join.selection",
                    format!(
                        "PEDIT JOIN needs the base polyline plus at least one touching pick, \
                         got {}",
                        references.len()
                    ),
                ));
            }
        } else if references.len() != 1 {
            return Err(invalid(
                "selection",
                format!(
                    "PEDIT edits exactly one polyline, got {} selected (the interactive \
                     Select polyline / Multiple prompt is not implemented)",
                    references.len()
                ),
            ));
        }
        let reference = &references[0];
        if reference.document != command.document {
            return Err(invalid(
                "not_addressable",
                format!(
                    "the selected ref for entity {} belongs to another document",
                    reference.entity.0
                ),
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(unsupported(
                "not_addressable",
                format!(
                    "PEDIT needs a directly addressable model-space polyline; entity {} is \
                     referenced through a block instance or a sub-element",
                    reference.entity.0
                ),
            ));
        }

        let document_id = command.document;
        let document = self
            .workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let mut candidate = document.drawing.as_ref().clone();
        let drawing = &mut candidate;
        let entity = drawing.entity(reference.entity).cloned().ok_or_else(|| {
            invalid(
                "not_addressable",
                format!(
                    "entity {} does not exist in this drawing",
                    reference.entity.0
                ),
            )
        })?;
        if entity.space != SpaceId::Model {
            return Err(unsupported(
                "not_addressable",
                format!(
                    "PEDIT edits model-space polylines only; entity {} is in another space",
                    reference.entity.0
                ),
            ));
        }

        // The `PEDITACCEPT` conversion answer applies to the base entity only;
        // a JOIN pick is converted by the piece builder (LINE/ARC are segments).
        let mut geometry = entity.geometry.clone();
        if !matches!(geometry, SemanticGeometry::Polyline { .. }) {
            let decurve_spline = matches!(request.option, PeditEditOption::Decurve)
                && matches!(geometry, SemanticGeometry::Spline { .. });
            let reverse_spline = matches!(request.option, PeditEditOption::Reverse)
                && matches!(geometry, SemanticGeometry::Spline { .. });
            if request.convert {
                geometry = convert_to_polyline(&geometry)?;
            } else if !decurve_spline && !reverse_spline {
                return Err(unsupported(
                    "not_polyline",
                    format!(
                        "PEDIT needs a POLYLINE selection; {} is not supported (set \
                         `PEDITACCEPT` / pass `convert = true` to turn it into one)",
                        class_name(&geometry)
                    ),
                ));
            }
        }

        // JOIN reads the base geometry through the same `PEDITACCEPT` conversion
        // as every other option (a converted LINE base is a valid polyline base).
        let join_base = DbEntity {
            geometry: geometry.clone(),
            ..entity.clone()
        };
        let plan = match request.option {
            PeditEditOption::Close | PeditEditOption::Open => plan_close_open(
                geometry,
                matches!(request.option, PeditEditOption::Close),
                entity.id,
            ),
            PeditEditOption::Reverse => plan_reverse(geometry, entity.id),
            PeditEditOption::Join => plan_join(drawing, command, &join_base, &references),
            PeditEditOption::Fit => plan_fit(geometry),
            PeditEditOption::Spline { precision } => plan_spline(geometry, precision),
            PeditEditOption::Decurve => plan_decurve(geometry),
            PeditEditOption::Width(_) => {
                unreachable!("WIDTH is handled before the single-entity plan")
            }
            PeditEditOption::LtypeGen { .. } => {
                unreachable!("LTYPE GEN is refused before the single-entity plan")
            }
            PeditEditOption::EditVertex => {
                return Err(unsupported(
                    "edit_vertex_needs_action",
                    "PEDIT EDIT names no sub-menu action; type PEDIT EDIT NEXT <i> | PREVIOUS <i> | \
                     INSERT <segment> <x> <y> [z] | MOVE <vertex> <x> <y> [z] | \
                     STRAIGHTEN <first> <last> | TANGENT <vertex> <deg> | WIDTH",
                ));
            }
            PeditEditOption::Vertex(request) => plan_vertex(geometry, request),
            PeditEditOption::Undo => unreachable!("UNDO is handled before the drawing borrow"),
        }?;

        let (new_geometry, label, deleted) = match plan {
            Plan::Noop { code, message } => return Ok(unchanged(code, message)),
            Plan::Write {
                geometry,
                label,
                deleted,
            } => (geometry, label, deleted),
        };

        let entity_id = entity.id;
        let mut after = entity.clone();
        after.geometry = *new_geometry;
        after.object.type_key = class_name(&after.geometry).to_string();
        let display_states: Vec<_> = deleted
            .iter()
            .map(|extra| drawing.entity_display_state(extra.id))
            .collect();
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = drawing.begin_drawing_transaction("pedit", transaction)?;
            staged.update_entity(after)?;
            for extra in &deleted {
                staged.delete_entity(extra.id)?;
            }
            staged.commit()?
        };
        // Read the committed entity back so the undo patch's `after` is the exact
        // stored value, never a re-derivation.
        let stored = drawing.entity(entity_id).cloned().ok_or_else(|| {
            CadError::Invariant("PEDIT: the polyline vanished after commit".into())
        })?;
        let mut patches = vec![drawing_patch(entity_id, Some(entity), Some(stored))];
        for (extra, state) in deleted.into_iter().zip(display_states) {
            patches.push(drawing_patch_deleted(extra.id, extra, state));
        }
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "pedit".to_string(),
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
            objects: vec![ObjectId(entity_id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(entity_id.0)),
                code: "pedit.applied".into(),
                // Locale-neutral technical diagnostic: English ASCII only.
                message: format!(
                    "PEDIT {}: updated entity {} in one transaction",
                    label, entity_id.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `PEDIT UNDO`: apply the document undo step.
    fn pedit_undo(&mut self, command: &Command) -> CadResult<CommandOutcome> {
        let can_undo = self
            .history
            .get(&command.document)
            .map(|history| history.can_undo())
            .unwrap_or(false);
        if !can_undo {
            return Err(invalid(
                "undo_empty",
                "PEDIT UNDO: the document has no undo step to apply",
            ));
        }
        let mut outcome = self.undo(command)?;
        outcome.diagnostics.push(Diagnostic {
            object: None,
            code: "pedit.undo".into(),
            message: "PEDIT UNDO: applied the document undo step; this build has no in-command \
                      PEDIT option stack"
                .into(),
        });
        Ok(outcome)
    }
}
pub(crate) fn plan_close_open(
    geometry: SemanticGeometry,
    close: bool,
    id: EntityId,
) -> CadResult<Plan> {
    let SemanticGeometry::Polyline {
        points,
        bulges,
        closed,
        width,
    } = geometry
    else {
        return Err(unsupported("not_polyline", "CLOSE/OPEN needs a POLYLINE"));
    };
    if close {
        if closed {
            return Ok(Plan::Noop {
                code: "pedit.already_closed",
                message: format!(
                    "PEDIT CLOSE: entity {} is already closed; nothing was written",
                    id.0
                ),
            });
        }
        if points.len() < 3 {
            return Err(invalid(
                "too_few_vertices",
                format!(
                    "PEDIT CLOSE needs at least three vertices to form a closed ring, got {}",
                    points.len()
                ),
            ));
        }
        Ok(Plan::Write {
            geometry: Box::new(SemanticGeometry::Polyline {
                points,
                bulges,
                closed: true,
                width,
            }),
            label: "CLOSE (closed = true)".into(),
            deleted: Vec::new(),
        })
    } else {
        if !closed {
            return Ok(Plan::Noop {
                code: "pedit.already_open",
                message: format!(
                    "PEDIT OPEN: entity {} is already open; nothing was written",
                    id.0
                ),
            });
        }
        Ok(Plan::Write {
            geometry: Box::new(SemanticGeometry::Polyline {
                points,
                bulges,
                closed: false,
                width,
            }),
            label: "OPEN (closed = false)".into(),
            deleted: Vec::new(),
        })
    }
}
pub(crate) fn plan_reverse(geometry: SemanticGeometry, _id: EntityId) -> CadResult<Plan> {
    if let SemanticGeometry::Spline {
        degree,
        knots,
        control_points,
        weights,
        closed,
    } = &geometry
    {
        return Ok(Plan::Write {
            geometry: Box::new(reverse_spline(
                *degree,
                knots,
                control_points,
                weights,
                *closed,
            )),
            label: "REVERSE (SPLINE control frame)".into(),
            deleted: Vec::new(),
        });
    }
    let reversed =
        super::super::modify_extra::reverse_geometry(&geometry).map_err(|error| match error {
            CadError::InvalidInput(message) => CadError::InvalidInput(refusal("reverse", message)),
            other => other,
        })?;
    Ok(Plan::Write {
        geometry: Box::new(reversed),
        label: "REVERSE (vertex order and bulges reversed)".into(),
        deleted: Vec::new(),
    })
}
