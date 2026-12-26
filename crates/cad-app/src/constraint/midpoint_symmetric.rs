#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `GEOMCONSTRAINT MIDPOINT` on exactly one POINT and one LINE.
    ///
    /// The persisted row is normalized point-first (`[point_id, line_id]`) no
    /// matter which entity was selected first; it stores no value. Repeating
    /// the same pair is idempotent.
    pub(crate) fn apply_midpoint_constraint(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "constraint.selection_required",
                "MIDPOINT needs two selected entities (one POINT and one LINE)",
            ));
        }
        let selected = self.selection_point_line_entities(
            command.document,
            &refs,
            "constraint.midpoint_entities",
            "MIDPOINT needs one POINT and one LINE",
        )?;
        if selected.len() != 2 {
            return Err(invalid(
                "constraint.midpoint_entities",
                format!(
                    "MIDPOINT needs exactly one POINT and one LINE, got {} entities",
                    selected.len()
                ),
            ));
        }
        let points: Vec<&DbEntity> = selected
            .iter()
            .filter(|entity| matches!(entity.geometry, SemanticGeometry::Point(_)))
            .collect();
        let lines: Vec<&DbEntity> = selected
            .iter()
            .filter(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }))
            .collect();
        if points.len() != 1 || lines.len() != 1 {
            return Err(invalid(
                "constraint.midpoint_entities",
                "MIDPOINT needs one POINT and one LINE",
            ));
        }
        let relation = ConstraintRelation {
            kind: SketchConstraint::Midpoint,
            entities: vec![points[0].id, lines[0].id],
            value: None,
            fixed: Vec::new(),
        };
        let mut relations = session.constraint_relations.clone();
        if !relations.contains(&relation) {
            relations.push(relation);
        }
        self.solve_relations(session, command, relations, "MIDPOINT")
    }

    /// `GEOMCONSTRAINT SYMMETRIC` on either two POINTs and one LINE (the
    /// axis) or three LINEs (the first two mirrored about the third, the axis).
    ///
    /// The persisted row is normalized `[point1_id, point2_id, line_id]` for
    /// the point form, or `[line1_id, line2_id, axis_id]` for the line form:
    /// the axis is always last, and the two mirrored entities keep the order
    /// in which they were selected. It stores no value. Repeating the same
    /// pair about the same axis (in either mirrored order) is idempotent.
    pub(crate) fn apply_symmetric_constraint(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "constraint.selection_required",
                "SYMMETRIC needs three selected entities (two POINTs and one LINE of symmetry, \
                 or two LINEs and one axis LINE)",
            ));
        }
        let selected = self.selection_point_line_entities(
            command.document,
            &refs,
            "constraint.symmetric_entities",
            "SYMMETRIC needs two POINT entities and one LINE, or two LINE entities and one \
             axis LINE",
        )?;
        if selected.len() != 3 {
            return Err(invalid(
                "constraint.symmetric_entities",
                format!(
                    "SYMMETRIC needs exactly two POINTs and one LINE, or two LINEs and one \
                     axis LINE, got {} entities",
                    selected.len()
                ),
            ));
        }
        let points: Vec<&DbEntity> = selected
            .iter()
            .filter(|entity| matches!(entity.geometry, SemanticGeometry::Point(_)))
            .collect();
        let lines: Vec<&DbEntity> = selected
            .iter()
            .filter(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }))
            .collect();
        let point_form = points.len() == 2 && lines.len() == 1;
        let line_form = points.is_empty() && lines.len() == 3;
        if !point_form && !line_form {
            return Err(invalid(
                "constraint.symmetric_entities",
                "SYMMETRIC needs two POINT entities and one LINE, or two LINE entities and one \
                 axis LINE",
            ));
        }
        let entities = if point_form {
            vec![points[0].id, points[1].id, lines[0].id]
        } else {
            lines.iter().map(|line| line.id).collect()
        };
        let relation = ConstraintRelation {
            kind: SketchConstraint::Symmetric,
            entities,
            value: None,
            fixed: Vec::new(),
        };
        let mut relations = session.constraint_relations.clone();
        let duplicate = relations.iter().any(|existing| {
            existing.kind == SketchConstraint::Symmetric
                && existing.entities.len() == 3
                && existing.entities[2] == relation.entities[2]
                && existing.entities[..2].contains(&relation.entities[0])
                && existing.entities[..2].contains(&relation.entities[1])
        });
        if !duplicate {
            relations.push(relation);
        }
        self.solve_relations(session, command, relations, "SYMMETRIC")
    }

    /// Resolve selected refs into distinct model-space POINT/LINE rows.
    ///
    /// Like CONCENTRIC/TANGENT, construction markers and hidden state do not
    /// block the relation; the selection must be whole top-level rows of this
    /// document in model space. Any other geometry is refused with the
    /// caller's kind-specific code and rule sentence.
    fn selection_point_line_entities(
        &self,
        document: DocumentId,
        refs: &[SelectionRef],
        code: &str,
        rule: &str,
    ) -> CadResult<Vec<DbEntity>> {
        let drawing = self
            .workspace
            .documents
            .get(&document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .as_ref();
        let mut entities: Vec<DbEntity> = Vec::new();
        for reference in refs {
            if reference.document != document {
                return Err(invalid(
                    "constraint.foreign_document",
                    "a constraint reference belongs to another document",
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(invalid(
                    "constraint.not_addressable",
                    "the relation reads whole top-level POINT/LINE rows, not block members or \
                     sub-elements",
                ));
            }
            if entities.iter().any(|entity| entity.id == reference.entity) {
                continue;
            }
            let entity = drawing.entity(reference.entity).ok_or_else(|| {
                invalid(
                    "constraint.selection_changed",
                    format!("entity {} no longer exists", reference.entity.0),
                )
            })?;
            if entity.space != SpaceId::Model {
                return Err(invalid(
                    "constraint.not_model_space",
                    format!("entity {} is not in model space", entity.id.0),
                ));
            }
            match &entity.geometry {
                SemanticGeometry::Point(_) | SemanticGeometry::Line { .. } => {
                    entities.push(entity.clone())
                }
                _ => {
                    return Err(invalid(
                        code,
                        format!(
                            "entity {} is {}; {rule}",
                            entity.id.0,
                            crate::app_extrude::geometry_name(&entity.geometry)
                        ),
                    ))
                }
            }
        }
        Ok(entities)
    }
}
