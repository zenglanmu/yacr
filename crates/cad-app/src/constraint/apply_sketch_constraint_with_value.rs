#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    pub(crate) fn apply_sketch_constraint_with_value(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        kind: SketchConstraint,
        requested: Option<f64>,
        label: &str,
    ) -> CadResult<CommandOutcome> {
        if let Some(value) = requested {
            if kind == SketchConstraint::Angle {
                if !(value.is_finite() && value > 0.0 && value < 180.0) {
                    return Err(invalid(
                        "constraint.angle_invalid",
                        format!(
                            "a driving angle must be finite and in (0, 180) degrees, got {value}"
                        ),
                    ));
                }
            } else if !(value.is_finite() && value > 0.0) {
                return Err(invalid(
                    "constraint.value_invalid",
                    format!("a driving length must be finite and positive, got {value}"),
                ));
            }
        }
        let refs = session.selection.refs().to_vec();
        let selected = self.selection_lines(command.document, &refs)?;
        if selected.is_empty() {
            return Err(invalid(
                "constraint.selection_required",
                format!("{} needs at least one selected line", kind.token()),
            ));
        }
        if kind.needs_two() && selected.len() != 2 {
            return Err(invalid(
                "constraint.needs_two_lines",
                format!("{} needs exactly two selected lines", kind.token()),
            ));
        }
        if kind == SketchConstraint::Length && selected.len() != 1 {
            return Err(invalid(
                "constraint.needs_one_line",
                "LENGTH needs exactly one selected line",
            ));
        }

        let mut relations = session.constraint_relations.clone();
        let added: Vec<ConstraintRelation> = if kind == SketchConstraint::Angle {
            let value = requested.ok_or_else(|| {
                invalid(
                    "constraint.angle_requires_value",
                    "ANGULAR needs a driving angle in degrees",
                )
            })?;
            let first = selected[0].entity.id;
            let second = selected[1].entity.id;
            // One driving angle per unordered line pair: re-dimensioning the same
            // corner replaces the value instead of adding a conflicting row.
            relations.retain(|relation| {
                !(relation.kind == SketchConstraint::Angle
                    && relation.entities.len() == 2
                    && relation.entities.contains(&first)
                    && relation.entities.contains(&second))
            });
            vec![ConstraintRelation {
                kind,
                entities: vec![first, second],
                value: Some(value),
                fixed: Vec::new(),
            }]
        } else if kind.needs_two() {
            vec![ConstraintRelation {
                kind,
                entities: vec![selected[0].entity.id, selected[1].entity.id],
                value: None,
                fixed: Vec::new(),
            }]
        } else if kind == SketchConstraint::Length {
            let current = line_length(&selected[0].entity);
            let value = match (requested, current) {
                (Some(value), _) => value,
                (None, Some(value)) => value,
                (None, None) => {
                    return Err(invalid(
                        "constraint.degenerate_line",
                        "LENGTH cannot lock a degenerate line",
                    ))
                }
            };
            // One driving dimension per line: a second DIMCONSTRAINT replaces the
            // previous value instead of adding a conflicting duplicate row.
            relations.retain(|relation| {
                !(relation.kind == SketchConstraint::Length
                    && relation.entities == vec![selected[0].entity.id])
            });
            vec![ConstraintRelation {
                kind,
                entities: vec![selected[0].entity.id],
                value: Some(value),
                fixed: Vec::new(),
            }]
        } else {
            selected
                .iter()
                .map(|line| ConstraintRelation {
                    kind,
                    entities: vec![line.entity.id],
                    value: None,
                    fixed: Vec::new(),
                })
                .collect()
        };
        for relation in added {
            if !relations.contains(&relation) {
                relations.push(relation);
            }
        }

        self.solve_relations(session, command, relations, label)
    }

    /// Solve every session relation over the union of its line/circle entities
    /// and publish the solved geometry in one transaction / one undo step.
    pub(crate) fn solve_relations(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        relations: Vec<ConstraintRelation>,
        label: &str,
    ) -> CadResult<CommandOutcome> {
        let mut ids: Vec<EntityId> = Vec::new();
        for relation in &relations {
            for id in &relation.entities {
                if !ids.contains(id) {
                    ids.push(*id);
                }
            }
        }
        let model = self.constraint_model(command.document, &ids)?;
        let constraints = relation_constraints(&relations, &model)?;
        let solution = cad_constraint::solve_with_radii(
            &model.points,
            &model.radii,
            &constraints,
            SolveOptions::default(),
        )
        .map_err(|error| invalid("constraint.solve_invalid", format!("{error:?}")))?;
        if !matches!(
            solution.status,
            SolveStatus::Solved | SolveStatus::UnderConstrained
        ) {
            return Err(invalid(
                "constraint.conflict",
                format!(
                    "{} did not converge (residual {:.3e}); neither the geometry nor the relation \
                     set was changed",
                    label, solution.residual
                ),
            ));
        }

        let document_id = command.document;
        let mut candidate = {
            let document = self
                .workspace
                .documents
                .get(&document_id)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            document.drawing.as_ref().clone()
        };
        let transaction = crate::app_drawing::next_transaction_id();
        let mut patches = Vec::with_capacity(model.lines.len() + model.radials.len());
        let mut objects = Vec::with_capacity(patches.capacity());
        {
            let drawing = &mut candidate;
            let mut staged = drawing.begin_drawing_transaction("constraint", transaction)?;
            for line in &model.lines {
                let before = line.entity.clone();
                let SemanticGeometry::Line { start, end } = &before.geometry else {
                    return Err(invalid(
                        "constraint.not_a_line",
                        format!("entity {} is no longer a line", before.id.0),
                    ));
                };
                let mut after = before.clone();
                after.geometry = SemanticGeometry::Line {
                    start: Point3 {
                        x: solution.points[line.start][0],
                        y: solution.points[line.start][1],
                        z: start.z,
                    },
                    end: Point3 {
                        x: solution.points[line.end][0],
                        y: solution.points[line.end][1],
                        z: end.z,
                    },
                };
                staged.update_entity(after)?;
                objects.push(ObjectId(before.id.0));
                patches.push((before.id, before));
            }
            for point in &model.point_entities {
                let before = point.entity.clone();
                let SemanticGeometry::Point(position) = &before.geometry else {
                    return Err(invalid(
                        "constraint.not_a_point",
                        format!("entity {} is no longer a POINT", before.id.0),
                    ));
                };
                let mut after = before.clone();
                after.geometry = SemanticGeometry::Point(Point3 {
                    x: solution.points[point.point][0],
                    y: solution.points[point.point][1],
                    z: position.z,
                });
                staged.update_entity(after)?;
                objects.push(ObjectId(before.id.0));
                patches.push((before.id, before));
            }
            for radial in &model.radials {
                let before = radial.entity.clone();
                let radius = solution.radii[radial.radius];
                if !(radius.is_finite() && radius > 0.0) {
                    return Err(invalid(
                        "constraint.radius_invalid",
                        format!(
                            "solved radius {radius} for entity {} is invalid",
                            before.id.0
                        ),
                    ));
                }
                let center = Point3 {
                    x: solution.points[radial.center][0],
                    y: solution.points[radial.center][1],
                    z: match &before.geometry {
                        SemanticGeometry::Circle { center, .. }
                        | SemanticGeometry::Arc { center, .. } => center.z,
                        _ => 0.0,
                    },
                };
                let mut after = before.clone();
                after.geometry = match &before.geometry {
                    SemanticGeometry::Circle { normal, .. } => SemanticGeometry::Circle {
                        center,
                        normal: *normal,
                        radius,
                    },
                    SemanticGeometry::Arc {
                        normal,
                        start,
                        sweep,
                        ..
                    } => SemanticGeometry::Arc {
                        center,
                        normal: *normal,
                        radius,
                        start: *start,
                        sweep: *sweep,
                    },
                    _ => {
                        return Err(invalid(
                            "constraint.not_a_line_or_circle",
                            format!("entity {} is not a CIRCLE/ARC", before.id.0),
                        ))
                    }
                };
                staged.update_entity(after)?;
                objects.push(ObjectId(before.id.0));
                patches.push((before.id, before));
            }
            let change_set = staged.commit()?;
            let mut undo_patches = Vec::with_capacity(patches.len());
            for (id, before) in &patches {
                let after = drawing.entity(*id).cloned().ok_or_else(|| {
                    CadError::Invariant(format!("constraint: entity {} vanished", id.0))
                })?;
                undo_patches.push(drawing_patch(*id, Some(before.clone()), Some(after)));
            }
            self.publish_candidate(
                document_id,
                candidate,
                DrawingUndoRecord {
                    transaction: change_set.transaction,
                    label: format!("constraint {}", label.to_lowercase()),
                    patches: undo_patches,
                    block_patches: Vec::new(),
                    layer_patches: Vec::new(),
                    style_patches: Vec::new(),
                    dim_style_patches: Vec::new(),
                    mleader_style_patches: Vec::new(),
                    layout_patches: Vec::new(),
                    merge_key: None,
                },
            )?;
            // Commit the relation list only after the geometry is durable.
            session.constraint_relations = relations;
            Ok(CommandOutcome {
                objects,
                changes: Some(Arc::new(change_set)),
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "constraint.applied".into(),
                    message: format!(
                        "{}: solved {} point(s), {} line(s) and {} radial(s) against {} \
                         relation(s), residual {:.3e}, {} remaining DOF; the relation set is \
                         saved with the document",
                        label,
                        model.point_entities.len(),
                        model.lines.len(),
                        model.radials.len(),
                        session.constraint_relations.len(),
                        solution.residual,
                        solution.degrees_of_freedom()
                    ),
                }],
                measurement: None,
                point_report: None,
            })
        }
    }

    /// `DELCONSTRAINT`: drop every session relation naming a selected entity.
    ///
    /// Session state only: the solved geometry is untouched (removing a relation
    /// never moves a line back), no revision/ChangeSet/history entry is written,
    /// and the next save persists the shorter relation table. It is not an undo
    /// step; the relation list is not part of the drawing undo record.
    pub(crate) fn delete_sketch_constraints(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(invalid(
                "constraint.delete_takes_no_argument",
                "DELCONSTRAINT deletes the relations of the current selection",
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "constraint.selection_required",
                "DELCONSTRAINT needs a non-empty selection",
            ));
        }
        let targets: Vec<EntityId> = refs
            .iter()
            .filter(|reference| reference.document == session.document)
            .map(|reference| reference.entity)
            .collect();
        let before = session.constraint_relations.len();
        session
            .constraint_relations
            .retain(|relation| !relation.entities.iter().any(|id| targets.contains(id)));
        let removed = before - session.constraint_relations.len();
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "constraint.deleted".into(),
                message: format!(
                    "DELCONSTRAINT removed {removed} relation(s); {} remain, saved with the document",
                    session.constraint_relations.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
