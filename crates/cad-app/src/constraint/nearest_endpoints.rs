#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn nearest_endpoints(
    points: &[[f64; 2]],
    first: &SelectedLine,
    second: &SelectedLine,
) -> (usize, usize) {
    let mut best = (first.start, second.start);
    let mut best_distance = distance(points[first.start], points[second.start]);
    for (left, right) in [
        (first.start, second.end),
        (first.end, second.start),
        (first.end, second.end),
    ] {
        let candidate = distance(points[left], points[right]);
        if candidate < best_distance {
            best_distance = candidate;
            best = (left, right);
        }
    }
    best
}
pub(crate) fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}
/// Signed distance of `center` from the infinite line `a -> b`: positive when
/// the center lies to the left of `a -> b`. A degenerate segment has no side,
/// so the caller's default (`+1`) is returned; the solver then refuses the
/// degenerate direction by name.
pub(crate) fn signed_line_distance(a: [f64; 2], b: [f64; 2], center: [f64; 2]) -> f64 {
    let ux = b[0] - a[0];
    let uy = b[1] - a[1];
    let length = ux.hypot(uy);
    if length <= 1e-12 {
        return 1.0;
    }
    (ux * (center[1] - a[1]) - uy * (center[0] - a[0])) / length
}
pub(crate) fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
/// Encode the session relation set for `tables/constraints.json`.
pub(crate) fn relations_to_table(
    relations: &[ConstraintRelation],
) -> Result<cad_domain::constraint::ConstraintTable, String> {
    let rows = relations
        .iter()
        .map(|relation| cad_domain::constraint::ConstraintRow {
            kind: match relation.kind {
                SketchConstraint::Coincident => cad_domain::constraint::ConstraintKind::Coincident,
                SketchConstraint::Horizontal => cad_domain::constraint::ConstraintKind::Horizontal,
                SketchConstraint::Vertical => cad_domain::constraint::ConstraintKind::Vertical,
                SketchConstraint::Parallel => cad_domain::constraint::ConstraintKind::Parallel,
                SketchConstraint::Perpendicular => {
                    cad_domain::constraint::ConstraintKind::Perpendicular
                }
                SketchConstraint::Equal => cad_domain::constraint::ConstraintKind::Equal,
                SketchConstraint::Length => cad_domain::constraint::ConstraintKind::Length,
                SketchConstraint::Angle => cad_domain::constraint::ConstraintKind::Angular,
                SketchConstraint::Radius => cad_domain::constraint::ConstraintKind::Radius,
                SketchConstraint::Diameter => cad_domain::constraint::ConstraintKind::Diameter,
                SketchConstraint::HorizontalDistance => {
                    cad_domain::constraint::ConstraintKind::HorizontalDistance
                }
                SketchConstraint::VerticalDistance => {
                    cad_domain::constraint::ConstraintKind::VerticalDistance
                }
                SketchConstraint::CoordinateX => {
                    cad_domain::constraint::ConstraintKind::CoordinateX
                }
                SketchConstraint::CoordinateY => {
                    cad_domain::constraint::ConstraintKind::CoordinateY
                }
                SketchConstraint::CoordinateXEnd => {
                    cad_domain::constraint::ConstraintKind::CoordinateXEnd
                }
                SketchConstraint::CoordinateYEnd => {
                    cad_domain::constraint::ConstraintKind::CoordinateYEnd
                }
                SketchConstraint::CoordinateXPoint => {
                    cad_domain::constraint::ConstraintKind::CoordinateXPoint
                }
                SketchConstraint::CoordinateYPoint => {
                    cad_domain::constraint::ConstraintKind::CoordinateYPoint
                }
                SketchConstraint::Concentric => cad_domain::constraint::ConstraintKind::Concentric,
                SketchConstraint::Distance => cad_domain::constraint::ConstraintKind::Distance,
                SketchConstraint::Tangent => cad_domain::constraint::ConstraintKind::Tangent,
                SketchConstraint::Midpoint => cad_domain::constraint::ConstraintKind::Midpoint,
                SketchConstraint::Symmetric => cad_domain::constraint::ConstraintKind::Symmetric,
                SketchConstraint::Fix => cad_domain::constraint::ConstraintKind::Fix,
                SketchConstraint::Pierce => cad_domain::constraint::ConstraintKind::Pierce,
            },
            entities: relation.entities.iter().map(|id| id.0).collect(),
            value: relation.value,
            fixed: relation.fixed.clone(),
        })
        .collect();
    cad_domain::constraint::ConstraintTable::from_rows(rows)
}
/// Decode `tables/constraints.json` into session relations.
pub(crate) fn relations_from_table(
    table: &cad_domain::constraint::ConstraintTable,
) -> Vec<ConstraintRelation> {
    table
        .rows()
        .iter()
        .map(|row| ConstraintRelation {
            kind: match row.kind {
                cad_domain::constraint::ConstraintKind::Coincident => SketchConstraint::Coincident,
                cad_domain::constraint::ConstraintKind::Horizontal => SketchConstraint::Horizontal,
                cad_domain::constraint::ConstraintKind::Vertical => SketchConstraint::Vertical,
                cad_domain::constraint::ConstraintKind::Parallel => SketchConstraint::Parallel,
                cad_domain::constraint::ConstraintKind::Perpendicular => {
                    SketchConstraint::Perpendicular
                }
                cad_domain::constraint::ConstraintKind::Equal => SketchConstraint::Equal,
                cad_domain::constraint::ConstraintKind::Length => SketchConstraint::Length,
                cad_domain::constraint::ConstraintKind::Angular => SketchConstraint::Angle,
                cad_domain::constraint::ConstraintKind::Radius => SketchConstraint::Radius,
                cad_domain::constraint::ConstraintKind::Diameter => SketchConstraint::Diameter,
                cad_domain::constraint::ConstraintKind::HorizontalDistance => {
                    SketchConstraint::HorizontalDistance
                }
                cad_domain::constraint::ConstraintKind::VerticalDistance => {
                    SketchConstraint::VerticalDistance
                }
                cad_domain::constraint::ConstraintKind::CoordinateX => {
                    SketchConstraint::CoordinateX
                }
                cad_domain::constraint::ConstraintKind::CoordinateY => {
                    SketchConstraint::CoordinateY
                }
                cad_domain::constraint::ConstraintKind::CoordinateXEnd => {
                    SketchConstraint::CoordinateXEnd
                }
                cad_domain::constraint::ConstraintKind::CoordinateYEnd => {
                    SketchConstraint::CoordinateYEnd
                }
                cad_domain::constraint::ConstraintKind::CoordinateXPoint => {
                    SketchConstraint::CoordinateXPoint
                }
                cad_domain::constraint::ConstraintKind::CoordinateYPoint => {
                    SketchConstraint::CoordinateYPoint
                }
                cad_domain::constraint::ConstraintKind::Concentric => SketchConstraint::Concentric,
                cad_domain::constraint::ConstraintKind::Distance => SketchConstraint::Distance,
                cad_domain::constraint::ConstraintKind::Tangent => SketchConstraint::Tangent,
                cad_domain::constraint::ConstraintKind::Midpoint => SketchConstraint::Midpoint,
                cad_domain::constraint::ConstraintKind::Symmetric => SketchConstraint::Symmetric,
                cad_domain::constraint::ConstraintKind::Fix => SketchConstraint::Fix,
                cad_domain::constraint::ConstraintKind::Pierce => SketchConstraint::Pierce,
            },
            entities: row.entities.iter().map(|id| EntityId(*id)).collect(),
            value: row.value,
            fixed: row.fixed.clone(),
        })
        .collect()
}
/// Apply an imported constraint graph to a freshly built database.
///
/// The source geometry should already satisfy its driving constraints, but the
/// solver is authoritative: the returned database carries the re-solved lines
/// and radii. A conflict is a named refusal, so the caller can report it and
/// skip the graph instead of publishing geometry that disagrees with the saved
/// values.
pub(crate) fn solve_imported_relations(
    relations: &[ConstraintRelation],
    database: &DrawingDatabase,
) -> CadResult<DrawingDatabase> {
    let mut ids: Vec<EntityId> = Vec::new();
    for relation in relations {
        for id in &relation.entities {
            if !ids.contains(id) {
                ids.push(*id);
            }
        }
    }
    let model = build_model(database, &ids)?;
    let constraints = relation_constraints(relations, &model)?;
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
                "imported constraint graph did not converge (residual {:.3e})",
                solution.residual
            ),
        ));
    }
    let mut candidate = database.clone();
    let transaction = crate::app_drawing::next_transaction_id();
    let mut staged = candidate.begin_drawing_transaction("import constraints", transaction)?;
    for line in &model.lines {
        let before = line.entity.clone();
        let SemanticGeometry::Line { start, end } = &before.geometry else {
            return Err(invalid("constraint.not_a_line", "line row changed"));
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
    }
    for radial in &model.radials {
        let before = radial.entity.clone();
        let radius = solution.radii[radial.radius];
        if !(radius.is_finite() && radius > 0.0) {
            return Err(invalid(
                "constraint.radius_invalid",
                "solved radius is invalid",
            ));
        }
        let center = Point3 {
            x: solution.points[radial.center][0],
            y: solution.points[radial.center][1],
            z: match &before.geometry {
                SemanticGeometry::Circle { center, .. } | SemanticGeometry::Arc { center, .. } => {
                    center.z
                }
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
                    "radial row changed",
                ))
            }
        };
        staged.update_entity(after)?;
    }
    staged.commit()?;
    Ok(candidate)
}
/// Solve the loaded graph and return the remaining RMS residual. A non-finite
/// or conflicting graph is a named load refusal, never a silently unsolved
/// document.
pub(crate) fn loaded_constraint_residual(
    relations: &[ConstraintRelation],
    drawing: &DrawingDatabase,
) -> CadResult<f64> {
    if relations.is_empty() {
        return Ok(0.0);
    }
    let mut ids: Vec<EntityId> = Vec::new();
    for relation in relations {
        for id in &relation.entities {
            if !ids.contains(id) {
                ids.push(*id);
            }
        }
    }
    let model = build_model(drawing, &ids)
        .map_err(|error| CadError::Unsupported(format!("constraint.orphan: {error}")))?;
    let constraints = relation_constraints(relations, &model)?;
    let solution = cad_constraint::solve_with_radii(
        &model.points,
        &model.radii,
        &constraints,
        SolveOptions::default(),
    )
    .map_err(|error| CadError::Unsupported(format!("constraint.load: {error:?}")))?;
    if matches!(
        solution.status,
        SolveStatus::Conflict | SolveStatus::NotConverged
    ) {
        return Err(CadError::Unsupported(format!(
            "constraint.conflict_on_load: residual {:.3e}",
            solution.residual
        )));
    }
    Ok(solution.residual)
}
