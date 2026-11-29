#![allow(unused_imports, unused_macros)]
use super::*;

/// Plan the four linear-family modes.
#[allow(clippy::too_many_arguments)]
pub(crate) fn linear_plan(
    request: &QDimCommand,
    lines: &[(EntityId, Point3, Point3)],
    mut dimension_origins: Vec<Point3>,
    direction_hint: Option<Point3>,
    _style: &cad_domain::DimensionStyleValues,
    spacing: f64,
    increment: f64,
    _skipped: &mut Vec<Diagnostic>,
) -> CadResult<Vec<DimensionDefinition>> {
    let mut origins: Vec<Point3> = match request.snap {
        QDimSnap::Endpoints => {
            let mut points = Vec::new();
            for (_, start, end) in lines {
                points.push(*start);
                points.push(*end);
            }
            points.append(&mut dimension_origins);
            points
        }
        QDimSnap::Intersections => {
            if lines.len() < 2 {
                return Err(invalid(
                    "qdim.no_intersections",
                    "QDIM SETTINGS INTERSECTIONS needs at least two selected LINEs",
                ));
            }
            let mut points = Vec::new();
            for first in 0..lines.len() {
                for second in (first + 1)..lines.len() {
                    if let Some(point) = segment_intersection(
                        lines[first].1,
                        lines[first].2,
                        lines[second].1,
                        lines[second].2,
                    ) {
                        points.push(point);
                    }
                }
            }
            if points.is_empty() {
                return Err(invalid(
                    "qdim.no_intersections",
                    "QDIM SETTINGS INTERSECTIONS found no intersection between the selected LINEs",
                ));
            }
            points
        }
    };
    if origins.is_empty() {
        return Err(invalid(
            "qdim.no_targets",
            "QDIM found no extension-line origins in the selection",
        ));
    }
    let plane_z = origins[0].z;
    let z_tolerance = 1e-9 * (1.0 + origins.iter().map(|point| point.z.abs()).sum::<f64>());
    if origins
        .iter()
        .any(|point| (point.z - plane_z).abs() > z_tolerance)
    {
        return Err(invalid(
            "qdim.off_plane",
            "QDIM origins must share one +Z plane; off-plane QDIM is NOT IMPLEMENTED",
        ));
    }
    let direction = match direction_hint {
        Some(direction) if length_of(direction) > QDIM_EPS => normalize_xy(direction),
        _ => {
            let mut sorted = origins.clone();
            sorted.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
            let first = sorted[0];
            let last = *sorted.last().expect("non-empty");
            let direction = sub(last, first);
            if length_of(direction) <= QDIM_EPS {
                return Err(invalid(
                    "qdim.degenerate",
                    "QDIM cannot derive a chain direction from coincident origins",
                ));
            }
            normalize_xy(direction)
        }
    };
    let normal = Point3 {
        x: -direction.y,
        y: direction.x,
        z: 0.0,
    };
    // Order and de-duplicate the origins by their in-plane projection.
    let anchor = origins[0];
    origins.sort_by(|a, b| {
        dot(sub(*a, anchor), direction)
            .total_cmp(&dot(sub(*b, anchor), direction))
            .then(dot(sub(*a, anchor), normal).total_cmp(&dot(sub(*b, anchor), normal)))
    });
    origins.dedup_by(|a, b| distance(*a, *b) <= QDIM_EPS);
    // The Edit option: 0-based indices removed before generation.
    for index in &request.remove {
        if *index >= origins.len() {
            return Err(invalid(
                "qdim.edit_range",
                format!(
                    "QDIM EDIT index {} is outside the {} ordered origin(s)",
                    index,
                    origins.len()
                ),
            ));
        }
    }
    let kept: Vec<Point3> = origins
        .iter()
        .enumerate()
        .filter(|(index, _)| !request.remove.contains(index))
        .map(|(_, point)| *point)
        .collect();
    if kept.len() < 2 {
        return Err(invalid(
            "qdim.no_targets",
            "QDIM needs at least two origins after EDIT",
        ));
    }
    let line_point = add(kept[0], scale_point(normal, spacing));
    let mut out = Vec::new();
    match request.mode {
        QDimMode::Continuous => {
            for pair in kept.windows(2) {
                out.push(linear_definition(direction, pair[0], pair[1], line_point));
            }
        }
        QDimMode::Staggered => {
            for (index, pair) in kept.windows(2).enumerate() {
                ensure_advance(direction, pair[0], pair[1])?;
                let line = scale_point(normal, increment * (index + 1) as f64);
                out.push(linear_definition(
                    direction,
                    pair[0],
                    pair[1],
                    add(kept[0], line),
                ));
            }
        }
        QDimMode::Baseline => {
            let base = request.datum.unwrap_or(kept[0]);
            let mut row = 0usize;
            for point in &kept {
                if distance(base, *point) <= QDIM_EPS {
                    continue;
                }
                // A point with the datum's own projection would measure zero and is
                // skipped (there is no row to draw).
                if dot(sub(*point, base), direction).abs() <= QDIM_EPS {
                    continue;
                }
                row += 1;
                let line = add(base, scale_point(normal, spacing * row as f64));
                out.push(linear_definition(direction, base, *point, line));
            }
        }
        QDimMode::Ordinate => {
            let datum = request.datum.unwrap_or(Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            });
            for point in &kept {
                let delta = sub(*point, datum);
                out.push(DimensionDefinition {
                    kind: DimensionKind::Ordinate {
                        x_ordinate: delta.x.abs() >= delta.y.abs(),
                    },
                    points: DimensionPoints::Ordinate {
                        feature: *point,
                        leader_end: add(*point, scale_point(normal, spacing)),
                        base: datum,
                    },
                    text_middle: Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    text_rotation: 0.0,
                    normal: Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: 1.0,
                    },
                });
            }
        }
        QDimMode::Radius | QDimMode::Diameter => unreachable!("radial mode routed separately"),
    }
    Ok(out)
}
/// Refuse a row whose projection along the chain direction is zero (two origins
/// that only differ across the dimension line would measure nothing).
pub(crate) fn ensure_advance(direction: Point3, first: Point3, second: Point3) -> CadResult<()> {
    let advance = dot(sub(second, first), direction).abs();
    if !advance.is_finite() || advance <= QDIM_EPS {
        return Err(invalid(
            "qdim.degenerate",
            "two consecutive QDIM origins share their projection on the chain direction and \
             would measure zero",
        ));
    }
    Ok(())
}
/// One linear definition on the chain direction at `line_point`.
pub(crate) fn linear_definition(
    direction: Point3,
    first: Point3,
    second: Point3,
    line_point: Point3,
) -> DimensionDefinition {
    DimensionDefinition {
        kind: DimensionKind::Linear {
            rotation: direction.y.atan2(direction.x),
        },
        points: DimensionPoints::Linear {
            first,
            second,
            dimension_line: line_point,
        },
        text_middle: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        text_rotation: 0.0,
        normal: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
    }
}
/// Plan `RADIUS` / `DIAMETER` over the selected circles and arcs.
pub(crate) fn radial_plan(
    request: &QDimCommand,
    mut targets: Vec<RadialTarget>,
    _style: &cad_domain::DimensionStyleValues,
    spacing: f64,
    _skipped: &mut Vec<Diagnostic>,
) -> CadResult<Vec<DimensionDefinition>> {
    if targets.is_empty() {
        return Err(invalid(
            "qdim.no_targets",
            format!(
                "QDIM {} needs at least one selected CIRCLE or ARC",
                mode_name(request.mode)
            ),
        ));
    }
    for index in &request.remove {
        if *index >= targets.len() {
            return Err(invalid(
                "qdim.edit_range",
                format!(
                    "QDIM EDIT index {} is outside the {} radial target(s)",
                    index,
                    targets.len()
                ),
            ));
        }
    }
    targets = targets
        .into_iter()
        .enumerate()
        .filter(|(index, _)| !request.remove.contains(index))
        .map(|(_, target)| target)
        .collect();
    let mut out = Vec::new();
    for target in targets {
        let (ax, ay, _) = cad_geometry::arbitrary_axis(target.normal);
        let unit = Point3 {
            x: ax.x * target.start_angle.cos() + ay.x * target.start_angle.sin(),
            y: ax.y * target.start_angle.cos() + ay.y * target.start_angle.sin(),
            z: ax.z * target.start_angle.cos() + ay.z * target.start_angle.sin(),
        };
        let point_on_arc = add(target.center, scale_point(unit, target.radius));
        let (kind, center) = match request.mode {
            QDimMode::Radius => (DimensionKind::Radius, target.center),
            _ => (
                DimensionKind::Diameter,
                sub(target.center, scale_point(unit, target.radius)),
            ),
        };
        out.push(DimensionDefinition {
            kind,
            points: DimensionPoints::Radial {
                center,
                point_on_arc,
                // The synthesis places the text on the leader; group 40 is stored
                // but never drives this build's display (declared).
                leader_length: spacing,
            },
            text_middle: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            text_rotation: 0.0,
            normal: if length_of(target.normal) > QDIM_EPS {
                target.normal
            } else {
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                }
            },
        });
    }
    Ok(out)
}
/// The intersection of two closed 2D segments, or `None` when they are parallel,
/// collinear or touch outside both segments.
pub(crate) fn segment_intersection(
    a1: Point3,
    a2: Point3,
    b1: Point3,
    b2: Point3,
) -> Option<Point3> {
    let d1 = sub(a2, a1);
    let d2 = sub(b2, b1);
    let denominator = d1.x * d2.y - d1.y * d2.x;
    if denominator.abs() <= 1e-12 {
        return None;
    }
    let offset = sub(b1, a1);
    let t = (offset.x * d2.y - offset.y * d2.x) / denominator;
    let u = (offset.x * d1.y - offset.y * d1.x) / denominator;
    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
        Some(Point3 {
            x: a1.x + d1.x * t,
            y: a1.y + d1.y * t,
            z: a1.z,
        })
    } else {
        None
    }
}
pub(crate) fn normalize_xy(point: Point3) -> Point3 {
    let length = length_of(point);
    if !length.is_finite() || length <= QDIM_EPS {
        return Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        };
    }
    Point3 {
        x: point.x / length,
        y: point.y / length,
        z: 0.0,
    }
}
pub(crate) fn length_of(point: Point3) -> f64 {
    dot(point, point).sqrt()
}
pub(crate) fn add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}
pub(crate) fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}
pub(crate) fn scale_point(point: Point3, factor: f64) -> Point3 {
    Point3 {
        x: point.x * factor,
        y: point.y * factor,
        z: point.z * factor,
    }
}
pub(crate) fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
