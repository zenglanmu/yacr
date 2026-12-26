#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `GEOMCONSTRAINT MIDPOINT` on exactly one POINT and one LINE or ARC.
    ///
    /// The persisted row is normalized point-first (`[point_id, curve_id]`) no
    /// matter which entity was selected first; it stores no value. A LINE
    /// drives the point to the segment midpoint; an ARC drives it to the arc's
    /// mid-sweep point (`center + radius * e`, `e` from `start + sweep / 2`).
    /// A CIRCLE has no midpoint. Repeating the same pair is idempotent.
    pub(crate) fn apply_midpoint_constraint(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "constraint.selection_required",
                "MIDPOINT needs two selected entities (one POINT and one LINE or ARC)",
            ));
        }
        let selected = self.selection_sketch_entities(
            command.document,
            &refs,
            "constraint.midpoint_entities",
            "MIDPOINT needs one POINT and one LINE or ARC",
        )?;
        if selected.len() != 2 {
            return Err(invalid(
                "constraint.midpoint_entities",
                format!(
                    "MIDPOINT needs exactly one POINT and one LINE or ARC, got {} entities",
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
        let arcs: Vec<&DbEntity> = selected
            .iter()
            .filter(|entity| matches!(entity.geometry, SemanticGeometry::Arc { .. }))
            .collect();
        let valid = points.len() == 1
            && ((lines.len() == 1 && arcs.is_empty()) || (lines.is_empty() && arcs.len() == 1));
        if !valid {
            return Err(invalid(
                "constraint.midpoint_entities",
                "MIDPOINT needs one POINT and one LINE or ARC",
            ));
        }
        let curve = if let Some(line) = lines.first() {
            *line
        } else {
            let arc = arcs[0];
            // Refuse a degenerate ARC (bad radius/angles or zero sweep) before
            // staging the relation; the same check repeats in the solve mapping.
            arc_midpoint_direction(arc, "constraint.midpoint_entities")?;
            arc
        };
        let relation = ConstraintRelation {
            kind: SketchConstraint::Midpoint,
            entities: vec![points[0].id, curve.id],
            value: None,
            fixed: Vec::new(),
        };
        let mut relations = session.constraint_relations.clone();
        if !relations.contains(&relation) {
            relations.push(relation);
        }
        self.solve_relations(session, command, relations, "MIDPOINT")
    }

    /// `GEOMCONSTRAINT SYMMETRIC` on two POINTs and one LINE (the axis), three
    /// LINEs (the first two mirrored about the third, the axis), or two
    /// CIRCLE/ARC entities and one LINE (the axis).
    ///
    /// The persisted row is normalized `[point1_id, point2_id, line_id]` for
    /// the point form, `[line1_id, line2_id, axis_id]` for the line form, or
    /// `[radial1_id, radial2_id, axis_id]` for the circle/arc form: the axis
    /// is always last, and the two mirrored entities keep the order in which
    /// they were selected. It stores no value. Repeating the same pair about
    /// the same axis (in either mirrored order) is idempotent.
    ///
    /// For the circle/arc form the selection order is semantic: the first two
    /// selected entities must be the CIRCLE/ARC rows and the third the axis
    /// LINE (the same third-is-axis convention as the three-LINE form).
    pub(crate) fn apply_symmetric_constraint(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "constraint.selection_required",
                "SYMMETRIC needs three selected entities (two POINTs and one LINE, two LINEs \
                 and one axis LINE, or two CIRCLE/ARC entities and one axis LINE)",
            ));
        }
        let selected = self.selection_sketch_entities(
            command.document,
            &refs,
            "constraint.symmetric_entities",
            "SYMMETRIC needs two POINT entities and one LINE, two LINE entities and one axis \
             LINE, or two CIRCLE/ARC entities and one axis LINE",
        )?;
        if selected.len() != 3 {
            return Err(invalid(
                "constraint.symmetric_entities",
                format!(
                    "SYMMETRIC needs exactly two POINTs and one LINE, two LINEs and one axis \
                     LINE, or two CIRCLE/ARC entities and one axis LINE, got {} entities",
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
        let radials: Vec<&DbEntity> = selected
            .iter()
            .filter(|entity| {
                matches!(
                    entity.geometry,
                    SemanticGeometry::Circle { .. } | SemanticGeometry::Arc { .. }
                )
            })
            .collect();
        let point_form = points.len() == 2 && lines.len() == 1 && radials.is_empty();
        let line_form = points.is_empty() && lines.len() == 3 && radials.is_empty();
        let radial_form = points.is_empty()
            && radials.len() == 2
            && lines.len() == 1
            && matches!(
                selected[0].geometry,
                SemanticGeometry::Circle { .. } | SemanticGeometry::Arc { .. }
            )
            && matches!(
                selected[1].geometry,
                SemanticGeometry::Circle { .. } | SemanticGeometry::Arc { .. }
            )
            && matches!(selected[2].geometry, SemanticGeometry::Line { .. });
        if !point_form && !line_form && !radial_form {
            return Err(invalid(
                "constraint.symmetric_entities",
                "SYMMETRIC needs two POINT entities and one LINE, two LINE entities and one axis \
                 LINE, or two CIRCLE/ARC entities and one axis LINE",
            ));
        }
        let entities = if point_form {
            vec![points[0].id, points[1].id, lines[0].id]
        } else if radial_form {
            vec![selected[0].id, selected[1].id, selected[2].id]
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

    /// Resolve selected refs into distinct model-space POINT/LINE/CIRCLE/ARC
    /// rows.
    ///
    /// Like CONCENTRIC/TANGENT, construction markers and hidden state do not
    /// block the relation; the selection must be whole top-level rows of this
    /// document in model space. Any other geometry is refused with the
    /// caller's kind-specific code and rule sentence.
    fn selection_sketch_entities(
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
                    "the relation reads whole top-level POINT/LINE/CIRCLE/ARC rows, not block \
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
                SemanticGeometry::Point(_)
                | SemanticGeometry::Line { .. }
                | SemanticGeometry::Circle { .. }
                | SemanticGeometry::Arc { .. } => entities.push(entity.clone()),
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

/// Unit direction from an ARC's center to its mid-sweep point, in the model
/// XY plane.
///
/// The ARC stores `start` and `sweep` in radians and its center/radius in
/// model space. Following the existing CIRCLE/ARC constraint mapping
/// (`build_model` reads the center/radius in model XY and keeps the plane
/// normal opaque), the direction uses the same world-XY convention as the arc
/// tessellation for a +Z normal:
/// `e = (cos(start + sweep / 2), sin(start + sweep / 2))`.
///
/// A CIRCLE has no midpoint; an ARC whose radius is not finite/positive or
/// whose start/sweep is not finite, or whose sweep is zero, has no mid-sweep
/// point. Those are refused with `code` (MIDPOINT passes
/// `constraint.midpoint_entities`). A full-turn ARC still has a stored start
/// and sweep, so its mid-sweep angle is defined.
pub(crate) fn arc_midpoint_direction(entity: &DbEntity, code: &str) -> CadResult<[f64; 2]> {
    let SemanticGeometry::Arc { radius, .. } = &entity.geometry else {
        return Err(invalid(
            code,
            format!(
                "entity {} is not an ARC; MIDPOINT needs one POINT and one LINE or ARC",
                entity.id.0
            ),
        ));
    };
    if !(radius.is_finite() && *radius > 0.0) {
        return Err(invalid(
            code,
            format!(
                "entity {} has a non-positive or non-finite ARC radius {radius}",
                entity.id.0
            ),
        ));
    }
    let (start, sweep) = arc_start_sweep(entity, code)?;
    if sweep.abs() <= 1e-12 {
        return Err(invalid(
            code,
            format!(
                "entity {} has a zero-sweep ARC with no midpoint",
                entity.id.0
            ),
        ));
    }
    let angle = start + sweep * 0.5;
    Ok([angle.cos(), angle.sin()])
}

/// The stored `(start, sweep)` of one ARC, in radians, with the same angle
/// convention as [`arc_midpoint_direction`] (model XY, sine-up: the arc point
/// at angle `t` is `center + radius * (cos t, sin t)` and a negative `sweep`
/// is clockwise).
///
/// Refuses a non-ARC row and a non-finite `start`/`sweep` with `code`. The
/// radius is not inspected here (the solve model already refuses a
/// non-positive/non-finite ARC radius); a zero sweep is a degenerate arc and
/// is left to the caller, because PIERCE treats it as the single point at
/// `center + radius * dir(start)` while MIDPOINT needs a non-zero sweep.
pub(crate) fn arc_start_sweep(entity: &DbEntity, code: &str) -> CadResult<(f64, f64)> {
    let SemanticGeometry::Arc { start, sweep, .. } = &entity.geometry else {
        return Err(invalid(
            code,
            format!("entity {} is not an ARC", entity.id.0),
        ));
    };
    if !(start.is_finite() && sweep.is_finite()) {
        return Err(invalid(
            code,
            format!("entity {} has a non-finite ARC start or sweep", entity.id.0),
        ));
    }
    Ok((*start, *sweep))
}
