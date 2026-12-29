// file-size-exempt: single function exceeds the limit; splitting requires refactoring its body
//! `AcDbAssoc2dConstraintGroup` → `tables/constraints.json` rows.
//!
//! The importer maps the **dimensional** nodes this build models (line length,
//! two-line angle, circle/arc radius or diameter) onto the shared constraint
//! rows. Geometry relations (`ACPARALLELCONSTRAINT`, …), implied/inactive nodes
//! and nodes whose geometry cannot be resolved are counted and named; they are
//! never guessed into a different relation.
//!
//! Value semantics come from the source's `AcDbAssocValueDependency`:
//! * `Distance` and `RadiusDiameter` values are drawing units;
//! * `Angle` values are radians internally and are stored as degrees;
//! * `RadiusDiameter.mode` is 0/1 for radius/diameter (the AutoCAD internal
//!   spelling); any other mode is a named refusal.
//!
//! The host re-solves the graph after publication; a conflicting or invalid
//! graph is reported (`import.constraint.conflict`) and not installed.

use std::collections::{HashMap, HashSet, VecDeque};

use acadrust::objects::{
    AssocConstraintNode, AssocConstraintNodeData, AssocEvalValue, AssociativeData, ObjectType,
};
use acadrust::types::Handle;
use cad_domain::constraint::{ConstraintKind, ConstraintRow};
use cad_domain::{Diagnostic, EntityId};

/// Extract the driving constraint rows from every constraint group.
pub(crate) fn read_constraints(
    acad: &acadrust::CadDocument,
    entity_by_handle: &HashMap<u64, EntityId>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<ConstraintRow> {
    let mut rows = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut mapped = 0usize;
    let mut unsupported = 0usize;
    let mut unresolved = 0usize;
    let mut skipped = 0usize;
    for object in acad.objects.values() {
        let ObjectType::Associative(associative) = object else {
            continue;
        };
        let AssociativeData::ConstraintGroup(group) = &associative.data else {
            continue;
        };
        let nodes: HashMap<i32, &AssocConstraintNode> = group
            .nodes
            .iter()
            .map(|node| (node.node_id, node))
            .collect();
        for node in &group.nodes {
            match &node.data {
                AssocConstraintNodeData::Distance {
                    is_implied,
                    is_active,
                    value_dependency,
                    direction_type,
                    ..
                } => {
                    if *is_implied || !*is_active {
                        skipped += 1;
                        continue;
                    }
                    let Some(ids) = geometry_entities(acad, node, &nodes, entity_by_handle) else {
                        unresolved += 1;
                        continue;
                    };
                    // An aligned point-to-point distance: the writer attaches one
                    // point node per endpoint and direction_type 0. Only the
                    // unambiguous two-point-node shape is mapped; any other
                    // two-entity Distance node stays unresolved rather than being
                    // guessed into a different relation.
                    if ids.len() == 2
                        && *direction_type == 0
                        && ids.iter().all(|(kind, _)| *kind == Geometry::Point)
                    {
                        let Some(value) = real_value(acad, *value_dependency) else {
                            unresolved += 1;
                            continue;
                        };
                        if !(value.is_finite() && value > 0.0) {
                            unresolved += 1;
                            continue;
                        }
                        push_row(
                            &mut rows,
                            &mut seen,
                            ConstraintRow {
                                kind: ConstraintKind::Distance,
                                entities: ids.iter().map(|(_, id)| id.0).collect(),
                                value: Some(value),
                                fixed: Vec::new(),
                            },
                            &mut mapped,
                        );
                        continue;
                    }
                    if ids.len() != 1 {
                        unresolved += 1;
                        continue;
                    }
                    let Some(value) = real_value(acad, *value_dependency) else {
                        unresolved += 1;
                        continue;
                    };
                    let (kind, valid) = match (*direction_type, ids[0].0) {
                        (0, Geometry::Line) => (ConstraintKind::Length, value > 0.0),
                        (1, Geometry::Line) => (ConstraintKind::HorizontalDistance, value > 0.0),
                        (2, Geometry::Line) => (ConstraintKind::VerticalDistance, value > 0.0),
                        (1, Geometry::Point) => (ConstraintKind::CoordinateX, true),
                        (2, Geometry::Point) => (ConstraintKind::CoordinateY, true),
                        (3, Geometry::Point) => (ConstraintKind::CoordinateXEnd, true),
                        (4, Geometry::Point) => (ConstraintKind::CoordinateYEnd, true),
                        (5, Geometry::Point) => (ConstraintKind::CoordinateXPoint, true),
                        (6, Geometry::Point) => (ConstraintKind::CoordinateYPoint, true),
                        _ => {
                            unresolved += 1;
                            continue;
                        }
                    };
                    if !value.is_finite() || !valid {
                        unresolved += 1;
                        continue;
                    }
                    push_row(
                        &mut rows,
                        &mut seen,
                        ConstraintRow {
                            kind,
                            entities: vec![ids[0].1 .0],
                            value: Some(value),
                            fixed: Vec::new(),
                        },
                        &mut mapped,
                    );
                }
                AssocConstraintNodeData::Angle {
                    is_implied,
                    is_active,
                    value_dependency,
                    ..
                } => {
                    if *is_implied || !*is_active {
                        skipped += 1;
                        continue;
                    }
                    let Some(ids) = geometry_entities(acad, node, &nodes, entity_by_handle) else {
                        unresolved += 1;
                        continue;
                    };
                    if ids.len() != 2 || ids.iter().any(|(kind, _)| *kind != Geometry::Line) {
                        unresolved += 1;
                        continue;
                    }
                    let Some(radians) = real_value(acad, *value_dependency) else {
                        unresolved += 1;
                        continue;
                    };
                    let degrees = radians.to_degrees();
                    if !(degrees.is_finite() && degrees > 0.0 && degrees < 180.0) {
                        unresolved += 1;
                        continue;
                    }
                    push_row(
                        &mut rows,
                        &mut seen,
                        ConstraintRow {
                            kind: ConstraintKind::Angular,
                            entities: vec![ids[0].1 .0, ids[1].1 .0],
                            value: Some(degrees),
                            fixed: Vec::new(),
                        },
                        &mut mapped,
                    );
                }
                AssocConstraintNodeData::RadiusDiameter {
                    is_implied,
                    is_active,
                    value_dependency,
                    mode,
                    ..
                } => {
                    if *is_implied || !*is_active {
                        skipped += 1;
                        continue;
                    }
                    let Some(ids) = geometry_entities(acad, node, &nodes, entity_by_handle) else {
                        unresolved += 1;
                        continue;
                    };
                    if ids.len() != 1 || !ids[0].0.is_radial() {
                        unresolved += 1;
                        continue;
                    }
                    let Some(value) = real_value(acad, *value_dependency) else {
                        unresolved += 1;
                        continue;
                    };
                    let kind = match mode {
                        0 => ConstraintKind::Radius,
                        1 => ConstraintKind::Diameter,
                        _ => {
                            unsupported += 1;
                            continue;
                        }
                    };
                    if !(value.is_finite() && value > 0.0) {
                        unresolved += 1;
                        continue;
                    }
                    push_row(
                        &mut rows,
                        &mut seen,
                        ConstraintRow {
                            kind,
                            entities: vec![ids[0].1 .0],
                            value: Some(value),
                            fixed: Vec::new(),
                        },
                        &mut mapped,
                    );
                }
                AssocConstraintNodeData::Parallel {
                    is_implied,
                    is_active,
                    ..
                } => {
                    if *is_implied || !*is_active {
                        skipped += 1;
                        continue;
                    }
                    let Some(ids) = geometry_entities(acad, node, &nodes, entity_by_handle) else {
                        unresolved += 1;
                        continue;
                    };
                    let class = node.class_name.to_ascii_uppercase();
                    let kind = match class.as_str() {
                        "ACPARALLELCONSTRAINT" => ConstraintKind::Parallel,
                        "ACHORIZONTALCONSTRAINT" => ConstraintKind::Horizontal,
                        "ACVERTICALCONSTRAINT" => ConstraintKind::Vertical,
                        _ => {
                            unsupported += 1;
                            continue;
                        }
                    };
                    let needed = if kind == ConstraintKind::Parallel {
                        2
                    } else {
                        1
                    };
                    if ids.len() != needed {
                        unresolved += 1;
                        continue;
                    }
                    push_row(
                        &mut rows,
                        &mut seen,
                        ConstraintRow {
                            kind,
                            entities: ids.iter().map(|(_, id)| id.0).collect(),
                            value: None,
                            fixed: Vec::new(),
                        },
                        &mut mapped,
                    );
                }
                AssocConstraintNodeData::Geometrical {
                    is_implied,
                    is_active,
                    ..
                } => {
                    if *is_implied || !*is_active {
                        skipped += 1;
                        continue;
                    }
                    let class = node.class_name.to_ascii_uppercase();
                    let kind = match class.as_str() {
                        "ACPERPENDICULARCONSTRAINT" => ConstraintKind::Perpendicular,
                        "ACPOINTCOINCIDENCECONSTRAINT" => ConstraintKind::Coincident,
                        "ACEQUALLENGTHCONSTRAINT" => ConstraintKind::Equal,
                        "ACCONCENTRICCONSTRAINT" => ConstraintKind::Concentric,
                        "ACTANGENTCONSTRAINT" => ConstraintKind::Tangent,
                        "ACMIDPOINTCONSTRAINT" => ConstraintKind::Midpoint,
                        "ACSYMMETRICCONSTRAINT" => ConstraintKind::Symmetric,
                        "ACFIXEDCONSTRAINT" => ConstraintKind::Fix,
                        "ACPOINTCURVECONSTRAINT" => ConstraintKind::Pierce,
                        _ => {
                            unsupported += 1;
                            continue;
                        }
                    };
                    let Some(ids) = geometry_entities(acad, node, &nodes, entity_by_handle) else {
                        unresolved += 1;
                        continue;
                    };
                    // FIX references one whole geometry row; its target values
                    // are the source entity's own geometry (`ACFixConstraint`
                    // stores no separate value dependency).
                    if kind == ConstraintKind::Fix {
                        if ids.len() != 1 {
                            unresolved += 1;
                            continue;
                        }
                        let Some(fixed) = fixed_values(acad, ids[0].0, ids[0].1, entity_by_handle)
                        else {
                            unresolved += 1;
                            continue;
                        };
                        push_row(
                            &mut rows,
                            &mut seen,
                            ConstraintRow {
                                kind,
                                entities: vec![ids[0].1 .0],
                                value: None,
                                fixed,
                            },
                            &mut mapped,
                        );
                        continue;
                    }
                    // PIERCE is one POINT and one LINE/CIRCLE/ARC/ELLIPSE
                    // (`ACPointCurveConstraint` is the source class for a point
                    // on a curve; ARC arrives as `Geometry::Arc` and ELLIPSE as
                    // `Geometry::Ellipse`). The row is normalized
                    // point-first; a source point node attached to a line
                    // endpoint, or any other shape, is not guessed into the
                    // relation and stays unresolved.
                    if kind == ConstraintKind::Pierce {
                        let points = ids
                            .iter()
                            .filter(|(geometry, _)| *geometry == Geometry::Point)
                            .count();
                        let curves = ids
                            .iter()
                            .filter(|(geometry, _)| {
                                matches!(
                                    geometry,
                                    Geometry::Line
                                        | Geometry::Circle
                                        | Geometry::Arc
                                        | Geometry::Ellipse
                                )
                            })
                            .count();
                        if ids.len() != 2 || points != 1 || curves != 1 {
                            unresolved += 1;
                            continue;
                        }
                        let point_id = ids
                            .iter()
                            .find(|(geometry, _)| *geometry == Geometry::Point)
                            .map(|(_, id)| *id)
                            .expect("one point was counted");
                        let curve_id = ids
                            .iter()
                            .find(|(geometry, _)| {
                                matches!(
                                    geometry,
                                    Geometry::Line
                                        | Geometry::Circle
                                        | Geometry::Arc
                                        | Geometry::Ellipse
                                )
                            })
                            .map(|(_, id)| *id)
                            .expect("one curve was counted");
                        push_row(
                            &mut rows,
                            &mut seen,
                            ConstraintRow {
                                kind,
                                entities: vec![point_id.0, curve_id.0],
                                value: None,
                                fixed: Vec::new(),
                            },
                            &mut mapped,
                        );
                        continue;
                    }
                    let expected = if kind == ConstraintKind::Symmetric {
                        3
                    } else {
                        2
                    };
                    if ids.len() != expected {
                        unresolved += 1;
                        continue;
                    }
                    // CONCENTRIC only exists between two circular entities; a
                    // different geometry shape is not guessed into it.
                    if kind == ConstraintKind::Concentric
                        && ids.iter().any(|(geometry, _)| !geometry.is_radial())
                    {
                        unresolved += 1;
                        continue;
                    }
                    // TANGENT is one LINE and one CIRCLE/ARC/ELLIPSE curve; the
                    // order is not significant, so the row may name either
                    // first. ARC arrives as `Geometry::Arc` and ELLIPSE as
                    // `Geometry::Ellipse` (both source nodes are already mapped
                    // by `geometry_dependency`).
                    if kind == ConstraintKind::Tangent
                        && !(ids.len() == 2
                            && ids
                                .iter()
                                .filter(|(geometry, _)| *geometry == Geometry::Line)
                                .count()
                                == 1
                            && ids
                                .iter()
                                .filter(|(geometry, _)| {
                                    geometry.is_radial() || *geometry == Geometry::Ellipse
                                })
                                .count()
                                == 1)
                    {
                        unresolved += 1;
                        continue;
                    }
                    // MIDPOINT is one POINT and one LINE or one ARC; SYMMETRIC is either
                    // two POINTs and one LINE (the symmetry axis), three LINEs
                    // (the first two mirrored about the third), or two
                    // CIRCLE/ARC geometry nodes and one LINE (the axis). ARC
                    // source nodes arrive as `Geometry::Arc` (see
                    // `geometry_dependency`), so the midpoint-on-ARC form is
                    // distinguishable from a CIRCLE (which has no midpoint).
                    // A different shape is not guessed into either relation.
                    let count = |geometry: Geometry| {
                        ids.iter().filter(|(shape, _)| *shape == geometry).count()
                    };
                    if kind == ConstraintKind::Midpoint
                        && !(ids.len() == 2
                            && count(Geometry::Point) == 1
                            && (count(Geometry::Line) == 1 || count(Geometry::Arc) == 1))
                    {
                        unresolved += 1;
                        continue;
                    }
                    if kind == ConstraintKind::Symmetric {
                        let two_points_one_line = ids.len() == 3
                            && count(Geometry::Point) == 2
                            && count(Geometry::Line) == 1;
                        let three_lines = ids.len() == 3 && count(Geometry::Line) == 3;
                        let two_radials_one_line = ids.len() == 3
                            && ids
                                .iter()
                                .filter(|(geometry, _)| geometry.is_radial())
                                .count()
                                == 2
                            && count(Geometry::Line) == 1;
                        if !two_points_one_line && !three_lines && !two_radials_one_line {
                            unresolved += 1;
                            continue;
                        }
                    }
                    // Normalize the row order to the shared convention
                    // (`midpoint` = [point, line or arc]; `symmetric` =
                    // [point1, point2, line], [line1, line2, axis] or
                    // [radial1, radial2, axis]), keeping the source order of
                    // the two symmetric entities. For the radial form the two
                    // CIRCLE/ARC nodes keep their appearance order and the
                    // unique LINE node is always the axis, matching the
                    // application-layer normalization.
                    let mut points: Vec<u128> = ids
                        .iter()
                        .filter(|(shape, _)| *shape == Geometry::Point)
                        .map(|(_, id)| id.0)
                        .collect();
                    let mut lines: Vec<u128> = ids
                        .iter()
                        .filter(|(shape, _)| *shape == Geometry::Line)
                        .map(|(_, id)| id.0)
                        .collect();
                    let mut radials: Vec<u128> = ids
                        .iter()
                        .filter(|(shape, _)| shape.is_radial())
                        .map(|(_, id)| id.0)
                        .collect();
                    let row_entities: Vec<u128> = match kind {
                        ConstraintKind::Midpoint => {
                            let point = points.remove(0);
                            if let Some(line) = lines.pop() {
                                vec![point, line]
                            } else {
                                vec![point, radials.remove(0)]
                            }
                        }
                        ConstraintKind::Symmetric => {
                            if lines.len() == 3 {
                                vec![lines.remove(0), lines.remove(0), lines.remove(0)]
                            } else if radials.len() == 2 {
                                vec![radials.remove(0), radials.remove(0), lines.remove(0)]
                            } else {
                                vec![points.remove(0), points.remove(0), lines.remove(0)]
                            }
                        }
                        _ => ids.iter().map(|(_, id)| id.0).collect(),
                    };
                    push_row(
                        &mut rows,
                        &mut seen,
                        ConstraintRow {
                            kind,
                            entities: row_entities,
                            value: None,
                            fixed: Vec::new(),
                        },
                        &mut mapped,
                    );
                }
                AssocConstraintNodeData::Composite { .. } => {
                    unsupported += 1;
                }
                _ => {}
            }
        }
    }
    if mapped > 0 {
        diagnostics.push(Diagnostic {
            object: None,
            code: "constraint.imported".into(),
            message: format!("{mapped} driving constraint node(s) mapped from the source"),
        });
    }
    if unsupported > 0 {
        diagnostics.push(Diagnostic {
            object: None,
            code: "import.constraint.node_unsupported".into(),
            message: format!(
                "{unsupported} constraint node(s) have no mapped relation in this build"
            ),
        });
    }
    if unresolved > 0 {
        diagnostics.push(Diagnostic {
            object: None,
            code: "import.constraint.node_unresolved".into(),
            message: format!(
                "{unresolved} constraint node(s) were skipped (geometry/value not resolvable)"
            ),
        });
    }
    if skipped > 0 {
        diagnostics.push(Diagnostic {
            object: None,
            code: "import.constraint.implied_skipped".into(),
            message: format!("{skipped} implied/inactive constraint node(s) were skipped"),
        });
    }
    rows
}

fn push_row(
    rows: &mut Vec<ConstraintRow>,
    seen: &mut HashSet<String>,
    row: ConstraintRow,
    mapped: &mut usize,
) {
    let key = format!(
        "{:?}:{:?}:{:?}:{:?}",
        row.kind, row.entities, row.value, row.fixed
    );
    if seen.insert(key) {
        rows.push(row);
        *mapped += 1;
    }
}

/// The locked target values of one `ACFIXEDCONSTRAINT` from the source
/// geometry: LINE `[x1, y1, x2, y2]`, POINT `[x, y]`, CIRCLE/ARC
/// `[cx, cy, r]`. `None` when the source entity is missing, not fixable or
/// carries non-finite values.
fn fixed_values(
    acad: &acadrust::CadDocument,
    geometry: Geometry,
    id: EntityId,
    entity_by_handle: &HashMap<u64, EntityId>,
) -> Option<Vec<f64>> {
    let handle = entity_by_handle
        .iter()
        .find(|(_, mapped)| **mapped == id)
        .map(|(handle, _)| Handle::new(*handle))?;
    let fixed = match (geometry, acad.get_entity(handle)?) {
        (Geometry::Line, acadrust::EntityType::Line(line)) => {
            vec![line.start.x, line.start.y, line.end.x, line.end.y]
        }
        (Geometry::Point, acadrust::EntityType::Point(point)) => {
            vec![point.location.x, point.location.y]
        }
        (Geometry::Circle, acadrust::EntityType::Circle(circle)) => {
            vec![circle.center.x, circle.center.y, circle.radius]
        }
        (Geometry::Circle, acadrust::EntityType::Arc(arc)) => {
            vec![arc.center.x, arc.center.y, arc.radius]
        }
        (Geometry::Arc, acadrust::EntityType::Arc(arc)) => {
            vec![arc.center.x, arc.center.y, arc.radius]
        }
        _ => return None,
    };
    if fixed.iter().any(|value| !value.is_finite()) {
        return None;
    }
    if fixed.len() == 3 && fixed[2] <= 0.0 {
        return None;
    }
    Some(fixed)
}

/// The imported entities named by a constraint's directly connected geometry
/// nodes. Geometry nodes are leaves: their connections are not followed from
/// the geometric object itself (a point node still resolves through its
/// geometry dependency).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Geometry {
    Line,
    Circle,
    Arc,
    Ellipse,
    Point,
}
impl Geometry {
    /// A CIRCLE or ARC geometry node: both drive a center/radius relation.
    fn is_radial(self) -> bool {
        matches!(self, Self::Circle | Self::Arc)
    }
}

fn geometry_entities(
    acad: &acadrust::CadDocument,
    constraint: &AssocConstraintNode,
    nodes: &HashMap<i32, &AssocConstraintNode>,
    entity_by_handle: &HashMap<u64, EntityId>,
) -> Option<Vec<(Geometry, EntityId)>> {
    let mut ids: Vec<(Geometry, EntityId)> = Vec::new();
    let mut queue: VecDeque<i32> = constraint.connections.iter().copied().collect();
    let mut seen: HashSet<i32> = HashSet::new();
    while let Some(id) = queue.pop_front() {
        if !seen.insert(id) {
            continue;
        }
        let node = nodes.get(&id)?;
        if let Some((kind, dependency)) = geometry_dependency(&node.data) {
            let handle = entity_handle(acad, dependency)?;
            let id = entity_by_handle.get(&handle.value()).copied()?;
            if !ids.contains(&(kind, id)) {
                ids.push((kind, id));
            }
            continue;
        }
        for connection in &node.connections {
            queue.push_back(*connection);
        }
    }
    if ids.is_empty() {
        None
    } else {
        Some(ids)
    }
}

fn geometry_dependency(data: &AssocConstraintNodeData) -> Option<(Geometry, Handle)> {
    match data {
        AssocConstraintNodeData::Line {
            geometry_dependency,
            ..
        }
        | AssocConstraintNodeData::BoundedLine {
            geometry_dependency,
            ..
        } => Some((Geometry::Line, *geometry_dependency)),
        AssocConstraintNodeData::Circle {
            geometry_dependency,
            ..
        } => Some((Geometry::Circle, *geometry_dependency)),
        AssocConstraintNodeData::Arc {
            geometry_dependency,
            ..
        } => Some((Geometry::Arc, *geometry_dependency)),
        AssocConstraintNodeData::Ellipse {
            geometry_dependency,
            ..
        }
        | AssocConstraintNodeData::BoundedEllipse {
            geometry_dependency,
            ..
        } => Some((Geometry::Ellipse, *geometry_dependency)),
        AssocConstraintNodeData::Point {
            geometry_dependency,
            ..
        }
        | AssocConstraintNodeData::ImplicitPoint {
            geometry_dependency,
            ..
        } => Some((Geometry::Point, *geometry_dependency)),
        _ => None,
    }
}

fn entity_handle(acad: &acadrust::CadDocument, dependency: Handle) -> Option<Handle> {
    let ObjectType::Associative(object) = acad.objects.get(&dependency)? else {
        return None;
    };
    let AssociativeData::GeomDependency(geometry) = &object.data else {
        return None;
    };
    let handle = geometry.dependency.dependent_on;
    (!handle.is_null()).then_some(handle)
}

fn real_value(acad: &acadrust::CadDocument, dependency: Handle) -> Option<f64> {
    let ObjectType::Associative(object) = acad.objects.get(&dependency)? else {
        return None;
    };
    let AssociativeData::ValueDependency(value) = &object.data else {
        return None;
    };
    match value.value.value {
        AssocEvalValue::Real(value) => Some(value),
        _ => None,
    }
}
