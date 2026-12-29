impl Application {

    /// Resolve selected refs into distinct model-space POINT rows.
    fn selection_points(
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
        let mut points: Vec<DbEntity> = Vec::new();
        for reference in refs {
            if reference.document != document {
                return Err(invalid(
                    "constraint.foreign_document",
                    "a constraint reference belongs to another document",
                ));
            }
            if points.iter().any(|point| point.id == reference.entity) {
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
                SemanticGeometry::Point(_) => points.push(entity.clone()),
                _ => {
                    return Err(invalid(
                        "constraint.not_a_point",
                        format!(
                            "entity {} is {}; COORDXPOINT/COORDYPOINT needs a POINT",
                            entity.id.0,
                            crate::app_extrude::geometry_name(&entity.geometry)
                        ),
                    ))
                }
            }
        }
        Ok(points)
    }

    /// `DIMCONSTRAINT RADIUS|DIAMETER <value>`: one CIRCLE/ARC radial dimension.
    fn apply_radial_dimension(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        kind: SketchConstraint,
        requested: Option<f64>,
        label: &str,
    ) -> CadResult<CommandOutcome> {
        let value = requested.ok_or_else(|| {
            invalid(
                "constraint.radius_requires_value",
                format!("{} needs a positive driving value", kind.token()),
            )
        })?;
        if !(value.is_finite() && value > 0.0) {
            return Err(invalid(
                "constraint.radius_invalid",
                format!("a driving radius/diameter must be finite and positive, got {value}"),
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "constraint.selection_required",
                format!("{} needs one selected CIRCLE/ARC", kind.token()),
            ));
        }
        let selected = self.selection_radials(command.document, &refs)?;
        if selected.len() != 1 {
            return Err(invalid(
                "constraint.needs_one_entity",
                format!(
                    "{} needs exactly one CIRCLE/ARC, got {}",
                    kind.token(),
                    selected.len()
                ),
            ));
        }
        let id = selected[0].id;
        let mut relations = session.constraint_relations.clone();
        // A circle has one radial dimension: radius and diameter are two
        // spellings of the same drive, so either replaces the other.
        relations.retain(|relation| {
            !(matches!(
                relation.kind,
                SketchConstraint::Radius | SketchConstraint::Diameter
            ) && relation.entities == vec![id])
        });
        relations.push(ConstraintRelation {
            kind,
            entities: vec![id],
            value: Some(value),
            fixed: Vec::new(),
        });
        self.solve_relations(session, command, relations, label)
    }

    /// Resolve selected refs into distinct model-space CIRCLE/ARC rows.
    fn selection_radials(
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
        let mut radials: Vec<DbEntity> = Vec::new();
        for reference in refs {
            if reference.document != document {
                return Err(invalid(
                    "constraint.foreign_document",
                    "a constraint reference belongs to another document",
                ));
            }
            if radials.iter().any(|radial| radial.id == reference.entity) {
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
                SemanticGeometry::Circle { .. } | SemanticGeometry::Arc { .. } => {
                    radials.push(entity.clone());
                }
                _ => {
                    return Err(invalid(
                        "constraint.not_a_circle",
                        format!(
                            "entity {} is {}; RADIUS/DIAMETER needs a CIRCLE/ARC",
                            entity.id.0,
                            crate::app_extrude::geometry_name(&entity.geometry)
                        ),
                    ))
                }
            }
        }
        Ok(radials)
    }
}
