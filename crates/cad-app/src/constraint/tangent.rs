#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `GEOMCONSTRAINT TANGENT` on exactly one LINE and one CIRCLE/ARC.
    ///
    /// The persisted row is normalized line-first (`[line_id, radial_id]`) no
    /// matter which entity was selected first; it stores no side or value, so
    /// the solver recomputes the tangent side from the current geometry on
    /// every solve. Repeating the same pair is idempotent.
    pub(crate) fn apply_tangent_constraint(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "constraint.selection_required",
                "TANGENT needs two selected entities (one LINE and one CIRCLE or ARC)",
            ));
        }
        let selected = self.selection_tangent_entities(command.document, &refs)?;
        if selected.len() != 2 {
            return Err(invalid(
                "constraint.tangent_entities",
                format!(
                    "TANGENT needs exactly two entities (one LINE and one CIRCLE or ARC), got {}",
                    selected.len()
                ),
            ));
        }
        let line = selected
            .iter()
            .find(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }));
        let radial = selected.iter().find(|entity| {
            matches!(
                entity.geometry,
                SemanticGeometry::Circle { .. } | SemanticGeometry::Arc { .. }
            )
        });
        let (Some(line), Some(radial)) = (line, radial) else {
            return Err(invalid(
                "constraint.tangent_entities",
                "TANGENT needs one LINE and one CIRCLE or ARC",
            ));
        };
        let relation = ConstraintRelation {
            kind: SketchConstraint::Tangent,
            entities: vec![line.id, radial.id],
            value: None,
            fixed: Vec::new(),
        };
        let mut relations = session.constraint_relations.clone();
        if !relations.contains(&relation) {
            relations.push(relation);
        }
        self.solve_relations(session, command, relations, "TANGENT")
    }

    /// Resolve selected refs into distinct model-space LINE/CIRCLE/ARC rows.
    ///
    /// Like CONCENTRIC, construction markers and hidden state do not block the
    /// relation; the selection must be whole top-level rows of this document
    /// in model space. Any other geometry is refused by the tangent-specific
    /// code so the pair rule is stated in one place.
    fn selection_tangent_entities(
        &self,
        document: DocumentId,
        refs: &[SelectionRef],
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
                    "TANGENT reads whole top-level LINE/CIRCLE/ARC rows, not block members or \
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
                SemanticGeometry::Line { .. }
                | SemanticGeometry::Circle { .. }
                | SemanticGeometry::Arc { .. } => entities.push(entity.clone()),
                _ => {
                    return Err(invalid(
                        "constraint.tangent_entities",
                        format!(
                            "entity {} is {}; TANGENT needs one LINE and one CIRCLE or ARC",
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
