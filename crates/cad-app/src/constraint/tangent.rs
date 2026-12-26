#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `GEOMCONSTRAINT TANGENT` on exactly one LINE and one CIRCLE/ARC/ELLIPSE.
    ///
    /// The persisted row is normalized line-first (`[line_id, curve_id]`) no
    /// matter which entity was selected first; its `value` stores the side the
    /// circle/arc center (or the ELLIPSE center) currently lies on relative to
    /// the line (`+1` on the left of `line.start -> line.end`, `-1` on the
    /// right, a zero signed distance counts as `+1`). Repeating the same pair
    /// refreshes the stored side from the current geometry and keeps one
    /// relation. A tilted/degenerate ELLIPSE is refused by
    /// `constraint.tangent_entities`; the ELLIPSE is a constant support curve,
    /// so only the LINE endpoints are written back.
    pub(crate) fn apply_tangent_constraint(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "constraint.selection_required",
                "TANGENT needs two selected entities (one LINE and one CIRCLE, ARC or ELLIPSE)",
            ));
        }
        let selected = self.selection_tangent_entities(command.document, &refs)?;
        if selected.len() != 2 {
            return Err(invalid(
                "constraint.tangent_entities",
                format!(
                    "TANGENT needs exactly two entities (one LINE and one CIRCLE, ARC or \
                     ELLIPSE), got {}",
                    selected.len()
                ),
            ));
        }
        let line = selected
            .iter()
            .find(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }));
        let curve = selected.iter().find(|entity| {
            matches!(
                entity.geometry,
                SemanticGeometry::Circle { .. }
                    | SemanticGeometry::Arc { .. }
                    | SemanticGeometry::Ellipse { .. }
            )
        });
        let (Some(line), Some(curve)) = (line, curve) else {
            return Err(invalid(
                "constraint.tangent_entities",
                "TANGENT needs one LINE and one CIRCLE, ARC or ELLIPSE",
            ));
        };
        // An ELLIPSE is accepted only as the supporting XY ellipse this 2D
        // slice can represent; the refusal uses the tangent-specific code.
        if matches!(curve.geometry, SemanticGeometry::Ellipse { .. }) {
            ellipse_support_with_code(curve, "constraint.tangent_entities")?;
        }
        let relation = ConstraintRelation {
            kind: SketchConstraint::Tangent,
            entities: vec![line.id, curve.id],
            value: Some(tangent_side(line, curve)?),
            fixed: Vec::new(),
        };
        let mut relations = session.constraint_relations.clone();
        // One tangent relation per unordered line/radial pair: re-applying
        // replaces the stored side with the current geometry's side instead of
        // adding a second conflicting row.
        relations.retain(|existing| {
            !(existing.kind == SketchConstraint::Tangent
                && existing.entities.len() == 2
                && relation
                    .entities
                    .iter()
                    .all(|id| existing.entities.contains(id)))
        });
        relations.push(relation);
        self.solve_relations(session, command, relations, "TANGENT")
    }

    /// Resolve selected refs into distinct model-space LINE/CIRCLE/ARC/ELLIPSE
    /// rows.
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
                    "TANGENT reads whole top-level LINE/CIRCLE/ARC/ELLIPSE rows, not block \
                     members or sub-elements",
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
                | SemanticGeometry::Arc { .. }
                | SemanticGeometry::Ellipse { .. } => entities.push(entity.clone()),
                _ => {
                    return Err(invalid(
                        "constraint.tangent_entities",
                        format!(
                            "entity {} is {}; TANGENT needs one LINE and one CIRCLE, ARC or \
                             ELLIPSE",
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

/// The side of the line/curve tangency at the current geometry: `+1` when the
/// circle/arc/ELLIPSE center is on the left of `line.start -> line.end` (or
/// exactly on the line), `-1` when it is on the right. This is the same
/// signed-distance sign the solver uses for `Constraint::Tangent` and
/// `Constraint::TangentEllipse`.
fn tangent_side(line: &DbEntity, curve: &DbEntity) -> CadResult<f64> {
    let SemanticGeometry::Line { start, end } = &line.geometry else {
        return Err(invalid(
            "constraint.tangent_entities",
            "TANGENT needs one LINE and one CIRCLE, ARC or ELLIPSE",
        ));
    };
    let center = match &curve.geometry {
        SemanticGeometry::Circle { center, .. }
        | SemanticGeometry::Arc { center, .. }
        | SemanticGeometry::Ellipse { center, .. } => center,
        _ => {
            return Err(invalid(
                "constraint.tangent_entities",
                "TANGENT needs one LINE and one CIRCLE, ARC or ELLIPSE",
            ))
        }
    };
    let signed = signed_line_distance([start.x, start.y], [end.x, end.y], [center.x, center.y]);
    Ok(if signed < 0.0 { -1.0 } else { 1.0 })
}
