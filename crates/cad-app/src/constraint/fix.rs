#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `GEOMCONSTRAINT FIX` on exactly one LINE, POINT, CIRCLE or ARC.
    ///
    /// The persisted row stores the entity's geometry at the moment the
    /// relation is created (`[x1, y1, x2, y2]` for a LINE, `[x, y]` for a
    /// POINT, `[cx, cy, r]` for a CIRCLE/ARC). Solving pins those exact
    /// values, so a later constraint sees a fixed entity instead of moving it.
    /// Re-FIXing the same entity replaces the stored targets instead of adding
    /// a second conflicting row.
    pub(crate) fn apply_fix_constraint(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "constraint.selection_required",
                "FIX needs one selected LINE, POINT, CIRCLE or ARC",
            ));
        }
        let selected = self.selection_fix_entities(command.document, &refs)?;
        if selected.len() != 1 {
            return Err(invalid(
                "constraint.fix_one_entity",
                format!(
                    "FIX fixes exactly one LINE, POINT, CIRCLE or ARC, got {} entities",
                    selected.len()
                ),
            ));
        }
        let entity = &selected[0];
        let fixed = fix_targets(entity)?;
        let id = entity.id;
        let mut relations = session.constraint_relations.clone();
        relations.retain(|relation| {
            !(relation.kind == SketchConstraint::Fix && relation.entities == vec![id])
        });
        relations.push(ConstraintRelation {
            kind: SketchConstraint::Fix,
            entities: vec![id],
            value: None,
            fixed,
        });
        self.solve_relations(session, command, relations, "FIX")
    }

    /// Resolve selected refs into distinct model-space LINE/POINT/CIRCLE/ARC
    /// rows.
    ///
    /// Like CONCENTRIC/TANGENT/MIDPOINT, construction markers and hidden state
    /// do not block the relation; the selection must be whole top-level rows of
    /// this document in model space. Any other geometry is refused with the
    /// FIX-specific code so the one-entity rule is stated in one place.
    fn selection_fix_entities(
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
                    "FIX reads whole top-level LINE/POINT/CIRCLE/ARC rows, not block members \
                     or sub-elements",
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
                | SemanticGeometry::Point(_)
                | SemanticGeometry::Circle { .. }
                | SemanticGeometry::Arc { .. } => entities.push(entity.clone()),
                _ => {
                    return Err(invalid(
                        "constraint.fix_one_entity",
                        format!(
                            "entity {} is {}; FIX fixes exactly one LINE, POINT, CIRCLE or ARC",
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

/// The locked target values for one fixable entity, in the shared row shape.
fn fix_targets(entity: &DbEntity) -> CadResult<Vec<f64>> {
    let fixed = match &entity.geometry {
        SemanticGeometry::Line { start, end } => vec![start.x, start.y, end.x, end.y],
        SemanticGeometry::Point(position) => vec![position.x, position.y],
        SemanticGeometry::Circle { center, radius, .. }
        | SemanticGeometry::Arc { center, radius, .. } => {
            if !(radius.is_finite() && *radius > 0.0) {
                return Err(invalid(
                    "constraint.degenerate_radius",
                    format!("entity {} has an invalid radius", entity.id.0),
                ));
            }
            vec![center.x, center.y, *radius]
        }
        other => {
            return Err(invalid(
                "constraint.fix_one_entity",
                format!(
                    "entity {} is {}; FIX fixes exactly one LINE, POINT, CIRCLE or ARC",
                    entity.id.0,
                    crate::app_extrude::geometry_name(other)
                ),
            ))
        }
    };
    if fixed.iter().any(|value| !value.is_finite()) {
        return Err(invalid(
            "constraint.fixed",
            format!(
                "entity {} has non-finite geometry and cannot be fixed",
                entity.id.0
            ),
        ));
    }
    Ok(fixed)
}
