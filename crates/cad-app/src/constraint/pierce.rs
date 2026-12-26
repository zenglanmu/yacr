#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `GEOMCONSTRAINT PIERCE` on exactly one POINT and one
    /// LINE/CIRCLE/ARC/ELLIPSE.
    ///
    /// The persisted row is normalized point-first (`[point_id, curve_id]`) no
    /// matter which entity was selected first; it stores no value. The point is
    /// driven onto the infinite line through the LINE endpoints, onto the
    /// supporting circle of the CIRCLE, onto the **arc segment** of the ARC
    /// (the sweep is clamped: a point whose angle lies inside the signed sweep
    /// projects radially onto the arc, a point outside lands on the nearer arc
    /// endpoint; `.ymodel` minor 96) or onto the **ELLIPSE ARC SEGMENT** of the
    /// ELLIPSE (the stored `start`/`sweep` are clamped: a point whose nearest
    /// stationary point lies outside the sweep lands on the nearer ellipse arc
    /// endpoint; `.ymodel` minor 97). The ellipse is a solver constant, never
    /// moved. Repeating the same pair is idempotent.
    pub(crate) fn apply_pierce_constraint(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "constraint.selection_required",
                "PIERCE needs two selected entities (one POINT and one LINE, CIRCLE, ARC or \
                 ELLIPSE)",
            ));
        }
        let selected = self.selection_pierce_entities(command.document, &refs)?;
        if selected.len() != 2 {
            return Err(invalid(
                "constraint.pierce_entities",
                format!(
                    "PIERCE needs exactly one POINT and one LINE, CIRCLE, ARC or ELLIPSE, got \
                     {} entities",
                    selected.len()
                ),
            ));
        }
        let points: Vec<&DbEntity> = selected
            .iter()
            .filter(|entity| matches!(entity.geometry, SemanticGeometry::Point(_)))
            .collect();
        let curves: Vec<&DbEntity> = selected
            .iter()
            .filter(|entity| {
                matches!(
                    entity.geometry,
                    SemanticGeometry::Line { .. }
                        | SemanticGeometry::Circle { .. }
                        | SemanticGeometry::Arc { .. }
                        | SemanticGeometry::Ellipse { .. }
                )
            })
            .collect();
        if points.len() != 1 || curves.len() != 1 {
            return Err(invalid(
                "constraint.pierce_entities",
                "PIERCE needs one POINT and one LINE, CIRCLE, ARC or ELLIPSE",
            ));
        }
        let relation = ConstraintRelation {
            kind: SketchConstraint::Pierce,
            entities: vec![points[0].id, curves[0].id],
            value: None,
            fixed: Vec::new(),
        };
        let mut relations = session.constraint_relations.clone();
        if !relations.contains(&relation) {
            relations.push(relation);
        }
        self.solve_relations(session, command, relations, "PIERCE")
    }

    /// Resolve selected refs into distinct model-space
    /// POINT/LINE/CIRCLE/ARC/ELLIPSE rows.
    ///
    /// Like CONCENTRIC/TANGENT/MIDPOINT/SYMMETRIC, construction markers and
    /// hidden state do not block the relation; the selection must be whole
    /// top-level rows of this document in model space. Any other geometry is
    /// refused by the pierce-specific code so the pair rule is stated in one
    /// place.
    fn selection_pierce_entities(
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
                    "PIERCE reads whole top-level POINT/LINE/CIRCLE/ARC/ELLIPSE rows, not \
                     block members or sub-elements",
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
                SemanticGeometry::Point(_)
                | SemanticGeometry::Line { .. }
                | SemanticGeometry::Circle { .. }
                | SemanticGeometry::Arc { .. } => entities.push(entity.clone()),
                SemanticGeometry::Ellipse { .. } => {
                    // Refuse a tilted or degenerate ellipse (including a
                    // non-finite start/sweep) at selection time (before any
                    // relation is staged); the solver model build repeats this
                    // check for loaded rows.
                    ellipse_support(entity)?;
                    entities.push(entity.clone());
                }
                _ => {
                    return Err(invalid(
                        "constraint.pierce_entities",
                        format!(
                            "entity {} is {}; PIERCE needs one POINT and one LINE, CIRCLE, ARC \
                             or ELLIPSE",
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
