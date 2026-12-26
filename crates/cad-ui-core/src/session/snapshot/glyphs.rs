//! 2D constraint glyph projection for the status snapshot.
//!
//! Split out of `snapshot.rs` for the code-size gate with the body unchanged.
//! A relation with no resolvable LINE/point/circle anchor is skipped; nothing
//! is invented or clamped onto the viewport edge.

use super::super::status::CadConstraintGlyph;
use super::super::*;

impl CadSession {
    /// Project the session's persisted 2D relations to normalized glyph anchors.
    ///
    /// A relation with no resolvable LINE (stale id, non-line geometry) is
    /// skipped: the table loader refuses malformed rows, and this projector must
    /// never invent a location. A point outside the viewport is skipped too.
    pub(super) fn constraint_glyphs(&self) -> Vec<CadConstraintGlyph> {
        let controller = self.core.controller.borrow();
        let Some(drawing) = controller.drawing() else {
            return Vec::new();
        };
        let Some(viewport) = controller
            .application
            .workspace
            .viewports
            .get(&controller.viewport_id)
        else {
            return Vec::new();
        };
        let size = viewport.logical_size;
        if !(size[0] > 0.0 && size[1] > 0.0) {
            return Vec::new();
        }
        let mut glyphs = Vec::new();
        for relation in &controller.session.constraint_relations {
            if matches!(
                relation.kind,
                cad_app::SketchConstraint::CoordinateXPoint
                    | cad_app::SketchConstraint::CoordinateYPoint
            ) {
                let Some(entity) = drawing.entity(relation.entities[0]) else {
                    continue;
                };
                let cad_domain::SemanticGeometry::Point(position) = &entity.geometry else {
                    continue;
                };
                let Some([x, y]) = viewport.camera.world_to_screen(*position, size) else {
                    continue;
                };
                let fx = x / size[0];
                let fy = y / size[1];
                if !(0.0..=1.0).contains(&fx) || !(0.0..=1.0).contains(&fy) {
                    continue;
                }
                let text = relation
                    .value
                    .filter(|value| value.is_finite())
                    .map(|value| {
                        let label = dimension_label(value);
                        if relation.kind == cad_app::SketchConstraint::CoordinateXPoint {
                            format!("X{label}")
                        } else {
                            format!("Y{label}")
                        }
                    });
                glyphs.push(CadConstraintGlyph {
                    kind: relation.kind.token().to_string(),
                    x: fx,
                    y: fy,
                    text,
                });
                continue;
            }
            if matches!(
                relation.kind,
                cad_app::SketchConstraint::Radius | cad_app::SketchConstraint::Diameter
            ) {
                let Some(entity) = drawing.entity(relation.entities[0]) else {
                    continue;
                };
                let (center, radius) = match &entity.geometry {
                    cad_domain::SemanticGeometry::Circle { center, radius, .. }
                    | cad_domain::SemanticGeometry::Arc { center, radius, .. } => {
                        (*center, *radius)
                    }
                    _ => continue,
                };
                // Put the radial label above the circle: the right side can
                // collide with equal/parallel anchors at the sketch centre.
                let anchor = cad_domain::Point3 {
                    x: center.x,
                    y: center.y + radius * 1.06,
                    z: center.z,
                };
                let Some([x, y]) = viewport.camera.world_to_screen(anchor, size) else {
                    continue;
                };
                let fx = x / size[0];
                let fy = y / size[1];
                if !(0.0..=1.0).contains(&fx) || !(0.0..=1.0).contains(&fy) {
                    continue;
                }
                let text = relation
                    .value
                    .filter(|value| value.is_finite())
                    .map(|value| {
                        let label = dimension_label(value);
                        if relation.kind == cad_app::SketchConstraint::Radius {
                            format!("R{label}")
                        } else {
                            format!("⌀{label}")
                        }
                    });
                glyphs.push(CadConstraintGlyph {
                    kind: relation.kind.token().to_string(),
                    x: fx,
                    y: fy,
                    text,
                });
                continue;
            }
            if relation.kind == cad_app::SketchConstraint::Concentric {
                // The badge belongs midway between the two centers, not on a
                // line anchor: concentric relations name no LINE at all.
                let center = |id: cad_domain::EntityId| -> Option<cad_domain::Point3> {
                    match &drawing.entity(id)?.geometry {
                        cad_domain::SemanticGeometry::Circle { center, .. }
                        | cad_domain::SemanticGeometry::Arc { center, .. } => Some(*center),
                        _ => None,
                    }
                };
                let (Some(first), Some(second)) = (
                    relation.entities.first().and_then(|id| center(*id)),
                    relation.entities.get(1).and_then(|id| center(*id)),
                ) else {
                    continue;
                };
                let anchor = cad_domain::Point3 {
                    x: (first.x + second.x) * 0.5,
                    y: (first.y + second.y) * 0.5,
                    z: (first.z + second.z) * 0.5,
                };
                let Some([x, y]) = viewport.camera.world_to_screen(anchor, size) else {
                    continue;
                };
                let fx = x / size[0];
                let fy = y / size[1];
                if !(0.0..=1.0).contains(&fx) || !(0.0..=1.0).contains(&fy) {
                    continue;
                }
                glyphs.push(CadConstraintGlyph {
                    kind: relation.kind.token().to_string(),
                    x: fx,
                    y: fy,
                    text: None,
                });
                continue;
            }
            if relation.kind == cad_app::SketchConstraint::Distance {
                // An aligned distance has no LINE-only anchor rule: use the
                // nearest endpoints for two LINEs and the midpoint for two
                // POINTs.
                let (Some(first_id), Some(second_id)) =
                    (relation.entities.first(), relation.entities.get(1))
                else {
                    continue;
                };
                let Some(first) = drawing.entity(*first_id) else {
                    continue;
                };
                let Some(second) = drawing.entity(*second_id) else {
                    continue;
                };
                let anchor = match (&first.geometry, &second.geometry) {
                    (
                        cad_domain::SemanticGeometry::Line {
                            start: a0, end: a1, ..
                        },
                        cad_domain::SemanticGeometry::Line {
                            start: b0, end: b1, ..
                        },
                    ) => {
                        let mut best = (*a0, *b0);
                        let mut best_distance = point_distance(*a0, *b0);
                        for (left, right) in [(*a0, *b1), (*a1, *b0), (*a1, *b1)] {
                            let candidate = point_distance(left, right);
                            if candidate < best_distance {
                                best_distance = candidate;
                                best = (left, right);
                            }
                        }
                        cad_domain::Point3 {
                            x: (best.0.x + best.1.x) * 0.5,
                            y: (best.0.y + best.1.y) * 0.5,
                            z: (best.0.z + best.1.z) * 0.5,
                        }
                    }
                    (
                        cad_domain::SemanticGeometry::Point(a),
                        cad_domain::SemanticGeometry::Point(b),
                    ) => cad_domain::Point3 {
                        x: (a.x + b.x) * 0.5,
                        y: (a.y + b.y) * 0.5,
                        z: (a.z + b.z) * 0.5,
                    },
                    _ => continue,
                };
                let Some([x, y]) = viewport.camera.world_to_screen(anchor, size) else {
                    continue;
                };
                let fx = x / size[0];
                let fy = y / size[1];
                if !(0.0..=1.0).contains(&fx) || !(0.0..=1.0).contains(&fy) {
                    continue;
                }
                let text = relation
                    .value
                    .filter(|value| value.is_finite())
                    .map(dimension_label);
                glyphs.push(CadConstraintGlyph {
                    kind: relation.kind.token().to_string(),
                    x: fx,
                    y: fy,
                    text,
                });
                continue;
            }
            if relation.kind == cad_app::SketchConstraint::Fix {
                // A FIX badge sits on the fixed entity's anchor: the LINE
                // midpoint, the POINT location or the CIRCLE/ARC center. No
                // value label is shown because the target lives in the
                // session relation, not in `value`.
                let Some(entity) = relation.entities.first().and_then(|id| drawing.entity(*id))
                else {
                    continue;
                };
                let anchor = match &entity.geometry {
                    cad_domain::SemanticGeometry::Line { start, end } => cad_domain::Point3 {
                        x: (start.x + end.x) * 0.5,
                        y: (start.y + end.y) * 0.5,
                        z: (start.z + end.z) * 0.5,
                    },
                    cad_domain::SemanticGeometry::Point(position) => *position,
                    cad_domain::SemanticGeometry::Circle { center, .. }
                    | cad_domain::SemanticGeometry::Arc { center, .. } => *center,
                    _ => continue,
                };
                let Some([x, y]) = viewport.camera.world_to_screen(anchor, size) else {
                    continue;
                };
                let fx = x / size[0];
                let fy = y / size[1];
                if !(0.0..=1.0).contains(&fx) || !(0.0..=1.0).contains(&fy) {
                    continue;
                }
                glyphs.push(CadConstraintGlyph {
                    kind: relation.kind.token().to_string(),
                    x: fx,
                    y: fy,
                    text: None,
                });
                continue;
            }
            if relation.kind == cad_app::SketchConstraint::Pierce {
                // A PIERCE badge sits on the POINT entity, the point that
                // pierces the curve. The relation row is normalized
                // `[point, curve]`, but the point is found by geometry so a
                // legacy unordered row still anchors on the POINT.
                let Some(position) = relation.entities.iter().find_map(|id| {
                    let entity = drawing.entity(*id)?;
                    match &entity.geometry {
                        cad_domain::SemanticGeometry::Point(position) => Some(*position),
                        _ => None,
                    }
                }) else {
                    continue;
                };
                let Some([x, y]) = viewport.camera.world_to_screen(position, size) else {
                    continue;
                };
                let fx = x / size[0];
                let fy = y / size[1];
                if !(0.0..=1.0).contains(&fx) || !(0.0..=1.0).contains(&fy) {
                    continue;
                }
                glyphs.push(CadConstraintGlyph {
                    kind: relation.kind.token().to_string(),
                    x: fx,
                    y: fy,
                    text: None,
                });
                continue;
            }
            let mut lines = Vec::new();
            for id in &relation.entities {
                let Some(entity) = drawing.entity(*id) else {
                    continue;
                };
                let cad_domain::SemanticGeometry::Line { start, end } = &entity.geometry else {
                    continue;
                };
                lines.push((*start, *end));
            }
            if lines.is_empty() {
                continue;
            }
            let kind = relation.kind.token();
            // A coincidence belongs at the joint, not at either line's centre:
            // choose the nearest endpoint pair. Other relations average the
            // line anchors; a horizontal glyph sits a quarter along the line so
            // the top one stays clear of the floating view toolbar.
            let anchor = if matches!(kind, "COORDX" | "COORDY" | "COORDXEND" | "COORDYEND")
                && lines.len() == 1
            {
                if matches!(kind, "COORDXEND" | "COORDYEND") {
                    lines[0].1
                } else {
                    lines[0].0
                }
            } else if kind == "ANGULAR" && lines.len() == 2 {
                // An angle dimension belongs at its vertex. Put the label a
                // third of the way from the intersection toward the middle of
                // the two segments so it stays inside the corner and off the
                // coincident badge that may already sit on the vertex.
                let midpoints = lines
                    .iter()
                    .map(|(start, end)| cad_domain::Point3 {
                        x: (start.x + end.x) * 0.5,
                        y: (start.y + end.y) * 0.5,
                        z: (start.z + end.z) * 0.5,
                    })
                    .collect::<Vec<_>>();
                let center = cad_domain::Point3 {
                    x: (midpoints[0].x + midpoints[1].x) * 0.5,
                    y: (midpoints[0].y + midpoints[1].y) * 0.5,
                    z: (midpoints[0].z + midpoints[1].z) * 0.5,
                };
                match line_intersection(lines[0], lines[1]) {
                    Some(vertex) => cad_domain::Point3 {
                        x: vertex.x + (center.x - vertex.x) * 0.35,
                        y: vertex.y + (center.y - vertex.y) * 0.35,
                        z: vertex.z + (center.z - vertex.z) * 0.35,
                    },
                    None => center,
                }
            } else if kind == "COINCIDENT" && lines.len() == 2 {
                let mut best = (lines[0].0, lines[1].0);
                let mut best_distance = point_distance(best.0, best.1);
                for (left, right) in [
                    (lines[0].0, lines[1].1),
                    (lines[0].1, lines[1].0),
                    (lines[0].1, lines[1].1),
                ] {
                    let candidate = point_distance(left, right);
                    if candidate < best_distance {
                        best_distance = candidate;
                        best = (left, right);
                    }
                }
                cad_domain::Point3 {
                    x: (best.0.x + best.1.x) * 0.5,
                    y: (best.0.y + best.1.y) * 0.5,
                    z: (best.0.z + best.1.z) * 0.5,
                }
            } else {
                let mut sum = cad_domain::Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                };
                for (start, end) in &lines {
                    let t = match kind {
                        "HORIZONTAL" => 0.25,
                        "HDIST" => 1.0 / 3.0,
                        "VDIST" => 2.0 / 3.0,
                        _ => 0.5,
                    };
                    sum.x += start.x + (end.x - start.x) * t;
                    sum.y += start.y + (end.y - start.y) * t;
                    sum.z += start.z + (end.z - start.z) * t;
                }
                cad_domain::Point3 {
                    x: sum.x / lines.len() as f64,
                    y: sum.y / lines.len() as f64,
                    z: sum.z / lines.len() as f64,
                }
            };
            let Some([x, y]) = viewport.camera.world_to_screen(anchor, size) else {
                continue;
            };
            let fx = x / size[0];
            let fy = y / size[1];
            if !(fx.is_finite() && fy.is_finite()) {
                continue;
            }
            // An anchor outside the viewport is skipped, never clamped onto the
            // border: a badge at the edge would claim a relation is visible when
            // its geometry is not.
            if !(0.0..=1.0).contains(&fx) || !(0.0..=1.0).contains(&fy) {
                continue;
            }
            glyphs.push(CadConstraintGlyph {
                kind: kind.to_string(),
                x: fx,
                y: fy,
                text: match kind {
                    "LENGTH" => relation
                        .value
                        .filter(|value| value.is_finite())
                        .map(dimension_label),
                    "ANGULAR" => relation
                        .value
                        .filter(|value| value.is_finite())
                        .map(|value| format!("{}°", dimension_label(value))),
                    "HDIST" => relation
                        .value
                        .filter(|value| value.is_finite())
                        .map(|value| format!("H{}", dimension_label(value))),
                    "VDIST" => relation
                        .value
                        .filter(|value| value.is_finite())
                        .map(|value| format!("V{}", dimension_label(value))),
                    "COORDX" => relation
                        .value
                        .filter(|value| value.is_finite())
                        .map(|value| format!("X{}", dimension_label(value))),
                    "COORDY" => relation
                        .value
                        .filter(|value| value.is_finite())
                        .map(|value| format!("Y{}", dimension_label(value))),
                    "COORDXEND" => relation
                        .value
                        .filter(|value| value.is_finite())
                        .map(|value| format!("X{}", dimension_label(value))),
                    "COORDYEND" => relation
                        .value
                        .filter(|value| value.is_finite())
                        .map(|value| format!("Y{}", dimension_label(value))),
                    _ => None,
                },
            });
            if glyphs.len() >= 64 {
                break;
            }
        }
        glyphs
    }
}

fn point_distance(a: cad_domain::Point3, b: cad_domain::Point3) -> f64 {
    (b.x - a.x).hypot(b.y - a.y)
}

/// A compact drawing-unit label for one driving dimension: two decimals at
/// most, no trailing zeros (`80`, `80.5`, `80.25`).
fn dimension_label(value: f64) -> String {
    let rounded = (value * 100.0).round() / 100.0;
    if (rounded - rounded.round()).abs() < 1e-9 {
        format!("{rounded:.0}")
    } else {
        format!("{rounded:.2}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    }
}

/// The XY intersection of two LINEs, when they are not parallel. The z is taken
/// from the first line: this is a label anchor, not a new geometric entity.
fn line_intersection(
    first: (cad_domain::Point3, cad_domain::Point3),
    second: (cad_domain::Point3, cad_domain::Point3),
) -> Option<cad_domain::Point3> {
    let (a0, a1) = first;
    let (b0, b1) = second;
    let d1 = [a1.x - a0.x, a1.y - a0.y];
    let d2 = [b1.x - b0.x, b1.y - b0.y];
    let denominator = d1[0] * d2[1] - d1[1] * d2[0];
    if denominator.abs() < 1e-9 {
        return None;
    }
    let offset = [b0.x - a0.x, b0.y - a0.y];
    let t = (offset[0] * d2[1] - offset[1] * d2[0]) / denominator;
    Some(cad_domain::Point3 {
        x: a0.x + d1[0] * t,
        y: a0.y + d1[1] * t,
        z: a0.z,
    })
}
