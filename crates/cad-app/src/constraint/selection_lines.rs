#![allow(unused_imports, unused_macros)]
// file-size-exempt: single function exceeds the limit; splitting requires refactoring its body
use super::*;

impl Application {
    /// Resolve selected refs into distinct line rows.
    pub(crate) fn selection_lines(
        &self,
        document: DocumentId,
        refs: &[SelectionRef],
    ) -> CadResult<Vec<SelectedLine>> {
        let drawing = self
            .workspace
            .documents
            .get(&document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .as_ref();
        let mut lines: Vec<SelectedLine> = Vec::new();
        for reference in refs {
            if reference.document != document {
                return Err(invalid(
                    "constraint.selection_changed",
                    "the selected row belongs to another document",
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(invalid(
                    "constraint.not_addressable",
                    "GEOMCONSTRAINT reads whole top-level lines, not block members or sub-elements",
                ));
            }
            let entity = drawing.entity(reference.entity).ok_or_else(|| {
                invalid(
                    "constraint.selection_changed",
                    format!("entity {} does not exist any more", reference.entity.0),
                )
            })?;
            if entity.space != SpaceId::Model {
                return Err(invalid(
                    "constraint.not_model_space",
                    format!("entity {} is not in model space", entity.id.0),
                ));
            }
            if lines.iter().any(|line| line.entity.id == entity.id) {
                continue;
            }
            let SemanticGeometry::Line { .. } = &entity.geometry else {
                return Err(invalid(
                    "constraint.not_a_line",
                    format!(
                        "entity {} is {}; this constraint slice supports LINE rows only",
                        entity.id.0,
                        crate::app_extrude::geometry_name(&entity.geometry)
                    ),
                ));
            };
            lines.push(SelectedLine {
                entity: entity.clone(),
                start: 0,
                end: 0,
            });
        }
        Ok(lines)
    }

    /// Build the point/radius model for `ids`, in the same order as the
    /// relations see.
    pub(crate) fn constraint_model(
        &self,
        document: DocumentId,
        ids: &[EntityId],
    ) -> CadResult<SolveModel> {
        let drawing = self
            .workspace
            .documents
            .get(&document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .as_ref();
        build_model(drawing, ids)
    }
}
/// Build the solver model for `ids` from the authoritative drawing.
pub(crate) fn build_model(drawing: &DrawingDatabase, ids: &[EntityId]) -> CadResult<SolveModel> {
    let mut model = SolveModel {
        points: Vec::with_capacity(ids.len() * 2),
        radii: Vec::with_capacity(ids.len()),
        lines: Vec::with_capacity(ids.len()),
        radials: Vec::with_capacity(ids.len()),
        point_entities: Vec::with_capacity(ids.len()),
        ellipses: Vec::with_capacity(ids.len()),
    };
    for id in ids {
        let entity = drawing.entity(*id).ok_or_else(|| {
            invalid(
                "constraint.selection_changed",
                format!("constrained entity {} no longer exists", id.0),
            )
        })?;
        if entity.space != SpaceId::Model {
            return Err(invalid(
                "constraint.not_model_space",
                format!("entity {} is not in model space", id.0),
            ));
        }
        match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                let start_index = model.points.len();
                model.points.push([start.x, start.y]);
                let end_index = model.points.len();
                model.points.push([end.x, end.y]);
                model.lines.push(SelectedLine {
                    entity: entity.clone(),
                    start: start_index,
                    end: end_index,
                });
            }
            SemanticGeometry::Point(position) => {
                let index = model.points.len();
                model.points.push([position.x, position.y]);
                model.point_entities.push(SelectedPoint {
                    entity: entity.clone(),
                    point: index,
                });
            }
            SemanticGeometry::Circle { center, radius, .. }
            | SemanticGeometry::Arc { center, radius, .. } => {
                if !(radius.is_finite() && *radius > 0.0) {
                    return Err(invalid(
                        "constraint.degenerate_radius",
                        format!("entity {} has an invalid radius", id.0),
                    ));
                }
                let center_index = model.points.len();
                model.points.push([center.x, center.y]);
                let radius_index = model.radii.len();
                model.radii.push(*radius);
                model.radials.push(SelectedRadial {
                    entity: entity.clone(),
                    center: center_index,
                    radius: radius_index,
                });
            }
            SemanticGeometry::Ellipse { .. } => {
                // ELLIPSE is a constant curve for PIERCE: it adds no
                // point/radius solver variables, and a tilted or degenerate
                // frame is refused here (and at selection time) by name. The
                // stored start/sweep travel with the frame so PIERCE solves
                // on the ellipse arc segment.
                model.ellipses.push(ellipse_support(entity)?);
            }
            _ => {
                return Err(invalid(
                    "constraint.not_a_line_or_circle",
                    format!(
                        "entity {} is {}; this constraint slice supports LINE/CIRCLE/ARC rows",
                        id.0,
                        crate::app_extrude::geometry_name(&entity.geometry)
                    ),
                ))
            }
        }
    }
    Ok(model)
}
/// Build the solver constraint list from the session relations.
pub(crate) fn relation_constraints(
    relations: &[ConstraintRelation],
    model: &SolveModel,
) -> CadResult<Vec<Constraint>> {
    let points = &model.points;
    let lines = &model.lines;
    let radials = &model.radials;
    let point_entities = &model.point_entities;
    let ellipses = &model.ellipses;
    let mut constraints = Vec::new();
    for relation in relations {
        let slots = |id: EntityId| -> CadResult<&SelectedLine> {
            lines
                .iter()
                .find(|line| line.entity.id == id)
                .ok_or_else(|| {
                    invalid(
                        "constraint.selection_changed",
                        format!("relation target {} is not a line in the solve set", id.0),
                    )
                })
        };
        let point_slots = |id: EntityId| -> CadResult<&SelectedPoint> {
            point_entities
                .iter()
                .find(|point| point.entity.id == id)
                .ok_or_else(|| {
                    invalid(
                        "constraint.selection_changed",
                        format!("relation target {} is not a POINT in the solve set", id.0),
                    )
                })
        };
        let radial_slots = |id: EntityId| -> CadResult<&SelectedRadial> {
            radials
                .iter()
                .find(|radial| radial.entity.id == id)
                .ok_or_else(|| {
                    invalid(
                        "constraint.selection_changed",
                        format!(
                            "relation target {} is not a circle/arc in the solve set",
                            id.0
                        ),
                    )
                })
        };
        match relation.kind {
            SketchConstraint::Horizontal => {
                let line = slots(relation.entities[0])?;
                constraints.push(Constraint::Horizontal {
                    a: line.start,
                    b: line.end,
                });
            }
            SketchConstraint::Vertical => {
                let line = slots(relation.entities[0])?;
                constraints.push(Constraint::Vertical {
                    a: line.start,
                    b: line.end,
                });
            }
            SketchConstraint::Coincident => {
                let first = slots(relation.entities[0])?;
                let second = slots(relation.entities[1])?;
                let (a, b) = nearest_endpoints(points, first, second);
                constraints.push(Constraint::Coincident { a, b });
            }
            // CONCENTRIC is persisted as its own relation but solved by pinning
            // the two radial centers together: no separate solver primitive.
            SketchConstraint::Concentric => {
                let first = radial_slots(relation.entities[0])?;
                let second = radial_slots(relation.entities[1])?;
                constraints.push(Constraint::Coincident {
                    a: first.center,
                    b: second.center,
                });
            }
            // TANGENT: one LINE and one CIRCLE/ARC/ELLIPSE. The persisted row
            // is line-first, but either order resolves to the same pair. A row
            // that stores a side in `value` (`+1` or `-1`) keeps that side; a
            // legacy row with no value passes `None`, and the solver derives
            // the side from the current geometry (the sign of the center's
            // signed distance, `+1` when exactly on the line). An ELLIPSE is a
            // constant support curve: only the line endpoints move.
            SketchConstraint::Tangent => {
                let line_id = relation
                    .entities
                    .iter()
                    .copied()
                    .find(|id| lines.iter().any(|line| line.entity.id == *id));
                let radial_id = relation
                    .entities
                    .iter()
                    .copied()
                    .find(|id| radials.iter().any(|radial| radial.entity.id == *id));
                let ellipse_id = relation
                    .entities
                    .iter()
                    .copied()
                    .find(|id| ellipses.iter().any(|ellipse| ellipse.entity.id == *id));
                let side = match relation.value {
                    Some(side) if side.is_finite() && (side == 1.0 || side == -1.0) => Some(side),
                    Some(side) => {
                        return Err(invalid(
                            "constraint.tangent_side",
                            format!("TANGENT side must be +1 or -1, got {side}"),
                        ))
                    }
                    None => None,
                };
                let Some(line_id) = line_id else {
                    return Err(invalid(
                        "constraint.tangent_entities",
                        "TANGENT needs one LINE and one CIRCLE, ARC or ELLIPSE",
                    ));
                };
                let line = slots(line_id)?;
                match (radial_id, ellipse_id) {
                    (Some(radial_id), None) => {
                        let radial = radial_slots(radial_id)?;
                        constraints.push(Constraint::Tangent {
                            a: line.start,
                            b: line.end,
                            center: radial.center,
                            radius: radial.radius,
                            side,
                        });
                    }
                    (None, Some(ellipse_id)) => {
                        let ellipse = ellipses
                            .iter()
                            .find(|ellipse| ellipse.entity.id == ellipse_id)
                            .ok_or_else(|| {
                                invalid(
                                    "constraint.tangent_entities",
                                    format!(
                                        "relation target {} is not an ELLIPSE in the solve set",
                                        ellipse_id.0
                                    ),
                                )
                            })?;
                        constraints.push(Constraint::TangentEllipse {
                            a: line.start,
                            b: line.end,
                            center: ellipse.center,
                            e1: ellipse.e1,
                            e2: ellipse.e2,
                            major: ellipse.a,
                            minor: ellipse.b,
                            side,
                        });
                    }
                    _ => {
                        return Err(invalid(
                            "constraint.tangent_entities",
                            "TANGENT needs one LINE and one CIRCLE, ARC or ELLIPSE",
                        ))
                    }
                }
            }
            // MIDPOINT: one POINT and one LINE or ARC. The persisted row is
            // normalized point-first, but either order resolves to the same
            // pair: a LINE drives the POINT to the segment midpoint; an ARC
            // drives it to the mid-sweep point `center + radius * e`, where
            // `e` is the constant unit direction at `start + sweep / 2`
            // (model XY, the arc-tessellation convention). A CIRCLE has no
            // midpoint and is refused by name.
            SketchConstraint::Midpoint => {
                let point_id = relation
                    .entities
                    .iter()
                    .copied()
                    .find(|id| point_entities.iter().any(|point| point.entity.id == *id));
                let line_id = relation
                    .entities
                    .iter()
                    .copied()
                    .find(|id| lines.iter().any(|line| line.entity.id == *id));
                let arc_id = relation.entities.iter().copied().find(|id| {
                    radials.iter().any(|radial| {
                        radial.entity.id == *id
                            && matches!(radial.entity.geometry, SemanticGeometry::Arc { .. })
                    })
                });
                let Some(point_id) = point_id else {
                    return Err(invalid(
                        "constraint.midpoint_entities",
                        "MIDPOINT needs one POINT and one LINE or ARC",
                    ));
                };
                let point = point_slots(point_id)?;
                match (line_id, arc_id) {
                    (Some(line_id), None) => {
                        let line = slots(line_id)?;
                        constraints.push(Constraint::Midpoint {
                            point: point.point,
                            a: line.start,
                            b: line.end,
                        });
                    }
                    (None, Some(arc_id)) => {
                        let radial = radial_slots(arc_id)?;
                        let e =
                            arc_midpoint_direction(&radial.entity, "constraint.midpoint_entities")?;
                        constraints.push(Constraint::MidpointArc {
                            point: point.point,
                            center: radial.center,
                            radius: radial.radius,
                            e,
                        });
                    }
                    _ => {
                        return Err(invalid(
                            "constraint.midpoint_entities",
                            "MIDPOINT needs one POINT and one LINE or ARC",
                        ))
                    }
                }
            }
            // SYMMETRIC: two POINTs mirrored about one LINE, two LINEs
            // mirrored about one axis LINE, or two CIRCLE/ARC entities
            // (centers plus radii) mirrored about one axis LINE. The persisted
            // row is normalized `[point1, point2, line]`, `[line1, line2,
            // axis]` or `[radial1, radial2, axis]`; the two mirrored entities
            // are interchangeable, and the axis is always last. A three-LINE
            // row has no point slots, so it becomes two reflection primitives:
            // start-to-start and end-to-end. A two-radial row becomes one
            // `SymmetricRadials` primitive over the two centers and radii.
            SketchConstraint::Symmetric => {
                let line_count = relation
                    .entities
                    .iter()
                    .copied()
                    .filter(|id| lines.iter().any(|line| line.entity.id == *id))
                    .count();
                if relation.entities.len() == 3 && line_count == 3 {
                    let first = slots(relation.entities[0])?;
                    let second = slots(relation.entities[1])?;
                    let axis = slots(relation.entities[2])?;
                    constraints.push(Constraint::SymmetricAboutLine {
                        p1: first.start,
                        p2: second.start,
                        a: axis.start,
                        b: axis.end,
                    });
                    constraints.push(Constraint::SymmetricAboutLine {
                        p1: first.end,
                        p2: second.end,
                        a: axis.start,
                        b: axis.end,
                    });
                    continue;
                }
                let radial_count = relation
                    .entities
                    .iter()
                    .copied()
                    .filter(|id| radials.iter().any(|radial| radial.entity.id == *id))
                    .count();
                if relation.entities.len() == 3 && radial_count == 2 && line_count == 1 {
                    let radial_ids: Vec<EntityId> = relation
                        .entities
                        .iter()
                        .copied()
                        .filter(|id| radials.iter().any(|radial| radial.entity.id == *id))
                        .collect();
                    let first = radial_slots(radial_ids[0])?;
                    let second = radial_slots(radial_ids[1])?;
                    let axis_id = relation
                        .entities
                        .iter()
                        .copied()
                        .find(|id| lines.iter().any(|line| line.entity.id == *id))
                        .ok_or_else(|| {
                            invalid(
                                "constraint.symmetric_entities",
                                "SYMMETRIC needs one axis LINE for two CIRCLE/ARC entities",
                            )
                        })?;
                    let axis = slots(axis_id)?;
                    constraints.push(Constraint::SymmetricRadials {
                        c1: first.center,
                        c2: second.center,
                        r1: first.radius,
                        r2: second.radius,
                        a: axis.start,
                        b: axis.end,
                    });
                    continue;
                }
                let mut point_ids = relation
                    .entities
                    .iter()
                    .copied()
                    .filter(|id| point_entities.iter().any(|point| point.entity.id == *id));
                let first_id = point_ids.next();
                let second_id = point_ids.next();
                let line_id = relation
                    .entities
                    .iter()
                    .copied()
                    .find(|id| lines.iter().any(|line| line.entity.id == *id));
                let (Some(first_id), Some(second_id), Some(line_id)) =
                    (first_id, second_id, line_id)
                else {
                    return Err(invalid(
                        "constraint.symmetric_entities",
                        "SYMMETRIC needs two POINT entities and one LINE, two LINE entities and \
                         one axis LINE, or two CIRCLE/ARC entities and one axis LINE",
                    ));
                };
                let first = point_slots(first_id)?;
                let second = point_slots(second_id)?;
                let line = slots(line_id)?;
                constraints.push(Constraint::SymmetricAboutLine {
                    p1: first.point,
                    p2: second.point,
                    a: line.start,
                    b: line.end,
                });
            }
            // FIX: one LINE, POINT, CIRCLE or ARC locked at the stored target
            // values. A LINE pins both endpoints, a POINT pins its position,
            // and a CIRCLE/ARC pins its center and radius (`Radius` drives the
            // radius variable). The stored array must match the entity type.
            SketchConstraint::Fix => {
                let id = relation.entities[0];
                let fixed = &relation.fixed;
                let finite = fixed.iter().all(|value| value.is_finite());
                if let Some(line) = lines.iter().find(|line| line.entity.id == id) {
                    if fixed.len() != 4 || !finite {
                        return Err(invalid(
                            "constraint.fixed",
                            "FIX LINE relation needs 4 finite values [x1, y1, x2, y2]",
                        ));
                    }
                    constraints.push(Constraint::FixedPoint {
                        point: line.start,
                        x: fixed[0],
                        y: fixed[1],
                    });
                    constraints.push(Constraint::FixedPoint {
                        point: line.end,
                        x: fixed[2],
                        y: fixed[3],
                    });
                } else if let Some(point) =
                    point_entities.iter().find(|point| point.entity.id == id)
                {
                    if fixed.len() != 2 || !finite {
                        return Err(invalid(
                            "constraint.fixed",
                            "FIX POINT relation needs 2 finite values [x, y]",
                        ));
                    }
                    constraints.push(Constraint::FixedPoint {
                        point: point.point,
                        x: fixed[0],
                        y: fixed[1],
                    });
                } else if let Some(radial) = radials.iter().find(|radial| radial.entity.id == id) {
                    if fixed.len() != 3 || !finite || fixed[2] <= 0.0 {
                        return Err(invalid(
                            "constraint.fixed",
                            "FIX CIRCLE/ARC relation needs 3 finite values [cx, cy, r] with r > 0",
                        ));
                    }
                    constraints.push(Constraint::FixedPoint {
                        point: radial.center,
                        x: fixed[0],
                        y: fixed[1],
                    });
                    constraints.push(Constraint::Radius {
                        radius: radial.radius,
                        value: fixed[2],
                    });
                } else {
                    return Err(invalid(
                        "constraint.selection_changed",
                        format!(
                            "FIX relation target {} is not a LINE/POINT/CIRCLE/ARC in the solve set",
                            id.0
                        ),
                    ));
                }
            }
            // PIERCE: one POINT and one LINE/CIRCLE/ARC/ELLIPSE. The persisted
            // row is normalized point-first, but either order resolves to the
            // same pair: a LINE uses the infinite line through its endpoints, a
            // CIRCLE uses its supporting circle, an ARC uses its arc segment
            // (the sweep is clamped: a point outside the sweep lands on the
            // nearer arc endpoint, minor 96; the start/sweep are the arc's own
            // stored constants via `arc_start_sweep`) and an ELLIPSE uses its
            // XY ellipse arc segment (the stored start/sweep are clamped like
            // the ARC segment; the ellipse is a solver constant). A
            // non-point/non-curve or unresolved pair is named rather than
            // guessed.
            SketchConstraint::Pierce => {
                let point_id = relation
                    .entities
                    .iter()
                    .copied()
                    .find(|id| point_entities.iter().any(|point| point.entity.id == *id));
                let line_id = relation
                    .entities
                    .iter()
                    .copied()
                    .find(|id| lines.iter().any(|line| line.entity.id == *id));
                let circle_id = relation.entities.iter().copied().find(|id| {
                    radials.iter().any(|radial| {
                        radial.entity.id == *id
                            && matches!(radial.entity.geometry, SemanticGeometry::Circle { .. })
                    })
                });
                let arc_id = relation.entities.iter().copied().find(|id| {
                    radials.iter().any(|radial| {
                        radial.entity.id == *id
                            && matches!(radial.entity.geometry, SemanticGeometry::Arc { .. })
                    })
                });
                let ellipse_id = relation
                    .entities
                    .iter()
                    .copied()
                    .find(|id| ellipses.iter().any(|ellipse| ellipse.entity.id == *id));
                match (point_id, line_id, circle_id, arc_id, ellipse_id) {
                    (Some(point_id), Some(line_id), None, None, None) => {
                        let point = point_slots(point_id)?;
                        let line = slots(line_id)?;
                        constraints.push(Constraint::PointOnLine {
                            point: point.point,
                            a: line.start,
                            b: line.end,
                        });
                    }
                    (Some(point_id), None, Some(circle_id), None, None) => {
                        let point = point_slots(point_id)?;
                        let radial = radial_slots(circle_id)?;
                        constraints.push(Constraint::PointOnCircle {
                            point: point.point,
                            center: radial.center,
                            radius: radial.radius,
                        });
                    }
                    (Some(point_id), None, None, Some(arc_id), None) => {
                        let point = point_slots(point_id)?;
                        let radial = radial_slots(arc_id)?;
                        let (start, sweep) =
                            arc_start_sweep(&radial.entity, "constraint.pierce_entities")?;
                        constraints.push(Constraint::PointOnArc {
                            point: point.point,
                            center: radial.center,
                            radius: radial.radius,
                            start,
                            sweep,
                        });
                    }
                    (Some(point_id), None, None, None, Some(ellipse_id)) => {
                        let point = point_slots(point_id)?;
                        let ellipse = ellipses
                            .iter()
                            .find(|ellipse| ellipse.entity.id == ellipse_id)
                            .ok_or_else(|| {
                                invalid(
                                    "constraint.pierce_entities",
                                    format!(
                                        "relation target {} is not an ELLIPSE in the solve set",
                                        ellipse_id.0
                                    ),
                                )
                            })?;
                        constraints.push(Constraint::PointOnEllipseArc {
                            point: point.point,
                            center: ellipse.center,
                            e1: ellipse.e1,
                            e2: ellipse.e2,
                            major: ellipse.a,
                            minor: ellipse.b,
                            start: ellipse.start,
                            sweep: ellipse.sweep,
                        });
                    }
                    _ => {
                        return Err(invalid(
                            "constraint.pierce_entities",
                            "PIERCE needs one POINT and one LINE, CIRCLE, ARC or ELLIPSE",
                        ))
                    }
                }
            }
            SketchConstraint::Parallel
            | SketchConstraint::Perpendicular
            | SketchConstraint::Equal => {
                let first = slots(relation.entities[0])?;
                let second = slots(relation.entities[1])?;
                constraints.push(match relation.kind {
                    SketchConstraint::Parallel => Constraint::Parallel {
                        a1: first.start,
                        b1: first.end,
                        a2: second.start,
                        b2: second.end,
                    },
                    SketchConstraint::Perpendicular => Constraint::Perpendicular {
                        a1: first.start,
                        b1: first.end,
                        a2: second.start,
                        b2: second.end,
                    },
                    _ => Constraint::EqualLength {
                        a1: first.start,
                        b1: first.end,
                        a2: second.start,
                        b2: second.end,
                    },
                });
            }
            SketchConstraint::Length => {
                let line = slots(relation.entities[0])?;
                let value = relation
                    .value
                    .unwrap_or_else(|| distance(points[line.start], points[line.end]));
                constraints.push(Constraint::Distance {
                    a: line.start,
                    b: line.end,
                    value,
                });
            }
            // ALIGNED/DISTANCE: the nearest endpoints of two LINEs (the
            // COINCIDENT selection rule) or two POINT entities, driven to the
            // written value.
            SketchConstraint::Distance => {
                let first = relation.entities[0];
                let second = relation.entities[1];
                let (a, b) = match (slots(first), slots(second)) {
                    (Ok(first_line), Ok(second_line)) => {
                        nearest_endpoints(points, first_line, second_line)
                    }
                    _ => (point_slots(first)?.point, point_slots(second)?.point),
                };
                let value = relation.value.ok_or_else(|| {
                    invalid(
                        "constraint.value_invalid",
                        "DISTANCE relation has no driving value",
                    )
                })?;
                if !(value.is_finite() && value > 0.0) {
                    return Err(invalid(
                        "constraint.value_invalid",
                        format!("DISTANCE value must be positive, got {value}"),
                    ));
                }
                constraints.push(Constraint::Distance { a, b, value });
            }
            SketchConstraint::Radius | SketchConstraint::Diameter => {
                let radial = radial_slots(relation.entities[0])?;
                let value = relation.value.ok_or_else(|| {
                    invalid(
                        "constraint.radius_missing",
                        "RADIUS/DIAMETER relation has no driving value",
                    )
                })?;
                if !(value.is_finite() && value > 0.0) {
                    return Err(invalid(
                        "constraint.radius_invalid",
                        format!("RADIUS/DIAMETER value must be positive, got {value}"),
                    ));
                }
                constraints.push(if relation.kind == SketchConstraint::Radius {
                    Constraint::Radius {
                        radius: radial.radius,
                        value,
                    }
                } else {
                    Constraint::Diameter {
                        radius: radial.radius,
                        value,
                    }
                });
            }
            SketchConstraint::HorizontalDistance | SketchConstraint::VerticalDistance => {
                let line = slots(relation.entities[0])?;
                let value = relation.value.ok_or_else(|| {
                    invalid(
                        "constraint.value_invalid",
                        "HDIST/VDIST relation has no driving value",
                    )
                })?;
                if !(value.is_finite() && value > 0.0) {
                    return Err(invalid(
                        "constraint.value_invalid",
                        format!("HDIST/VDIST value must be positive, got {value}"),
                    ));
                }
                let axis = usize::from(relation.kind == SketchConstraint::VerticalDistance);
                let current = points[line.end][axis] - points[line.start][axis];
                let signed = if current < 0.0 { -value } else { value };
                constraints.push(Constraint::AxisDistance {
                    a: line.start,
                    b: line.end,
                    axis,
                    value: signed,
                });
            }
            SketchConstraint::CoordinateXPoint | SketchConstraint::CoordinateYPoint => {
                let point = point_slots(relation.entities[0])?;
                let value = relation.value.ok_or_else(|| {
                    invalid(
                        "constraint.value_invalid",
                        "POINT COORD relation has no driving value",
                    )
                })?;
                if !value.is_finite() {
                    return Err(invalid(
                        "constraint.coordinate_invalid",
                        format!("COORD value must be finite, got {value}"),
                    ));
                }
                constraints.push(Constraint::Coordinate {
                    point: point.point,
                    axis: usize::from(relation.kind == SketchConstraint::CoordinateYPoint),
                    value,
                });
            }
            SketchConstraint::CoordinateX
            | SketchConstraint::CoordinateY
            | SketchConstraint::CoordinateXEnd
            | SketchConstraint::CoordinateYEnd => {
                let line = slots(relation.entities[0])?;
                let value = relation.value.ok_or_else(|| {
                    invalid(
                        "constraint.value_invalid",
                        "COORD relation has no driving value",
                    )
                })?;
                if !value.is_finite() {
                    return Err(invalid(
                        "constraint.coordinate_invalid",
                        format!("COORD value must be finite, got {value}"),
                    ));
                }
                let endpoint = matches!(
                    relation.kind,
                    SketchConstraint::CoordinateXEnd | SketchConstraint::CoordinateYEnd
                );
                let axis = usize::from(matches!(
                    relation.kind,
                    SketchConstraint::CoordinateY | SketchConstraint::CoordinateYEnd
                ));
                constraints.push(Constraint::Coordinate {
                    point: if endpoint { line.end } else { line.start },
                    axis,
                    value,
                });
            }
            SketchConstraint::Angle => {
                let first = slots(relation.entities[0])?;
                let second = slots(relation.entities[1])?;
                let degrees = relation.value.ok_or_else(|| {
                    invalid(
                        "constraint.angle_missing",
                        "ANGULAR relation has no driving angle",
                    )
                })?;
                if !(degrees.is_finite() && degrees > 0.0 && degrees < 180.0) {
                    return Err(invalid(
                        "constraint.angle_invalid",
                        format!("ANGULAR value must be in (0, 180) degrees, got {degrees}"),
                    ));
                }
                constraints.push(Constraint::Angle {
                    a1: first.start,
                    b1: first.end,
                    a2: second.start,
                    b2: second.end,
                    value: degrees.to_radians(),
                });
            }
        }
    }
    Ok(constraints)
}
pub(crate) fn line_length(entity: &DbEntity) -> Option<f64> {
    let SemanticGeometry::Line { start, end } = &entity.geometry else {
        return None;
    };
    let value = (end.x - start.x).hypot(end.y - start.y);
    (value.is_finite() && value > 0.0).then_some(value)
}
