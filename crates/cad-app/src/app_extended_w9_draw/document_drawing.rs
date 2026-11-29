#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn document_drawing<'a>(
    app: &'a Application,
    command: &Command,
) -> CadResult<&'a std::sync::Arc<cad_db::DrawingDatabase>> {
    app.workspace
        .documents
        .get(&command.document)
        .map(|document| &document.drawing)
        .ok_or_else(|| invalid("extended9", "not_addressable", "document not open"))
}
pub(crate) fn invalid(prefix: &str, code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{prefix}.{code}: {detail}"))
}
pub(crate) fn unsupported(prefix: &str, code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::Unsupported(format!("{prefix}.{code}: {detail}"))
}
pub(crate) fn resolve_selected(
    session: &SessionState,
    drawing: &cad_db::DrawingDatabase,
    command: &Command,
    prefix: &str,
) -> CadResult<Vec<DbEntity>> {
    let refs = session.selection.refs();
    if refs.is_empty() {
        return Err(invalid(prefix, "selection", "the selection is empty"));
    }
    let mut seen: Vec<EntityId> = Vec::new();
    let mut entities = Vec::new();
    for reference in refs {
        if reference.document != command.document {
            return Err(invalid(
                prefix,
                "not_addressable",
                "the selection contains an entity from another document",
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(unsupported(
                prefix,
                "not_addressable",
                "block-instance and sub-element references are not supported",
            ));
        }
        if seen.contains(&reference.entity) {
            continue;
        }
        seen.push(reference.entity);
        let entity = drawing.entity(reference.entity).cloned().ok_or_else(|| {
            invalid(
                prefix,
                "not_addressable",
                format!("entity {} is not in the drawing", reference.entity.0),
            )
        })?;
        entities.push(entity);
    }
    Ok(entities)
}
/// Both ends of one supported open curve, with the tangent pointing **out** of
/// the curve at each end.
pub(crate) struct OpenEnds {
    start: Point3,
    start_tangent: Point3,
    end: Point3,
    end_tangent: Point3,
}
pub(crate) fn open_endpoints(entity: &DbEntity) -> CadResult<OpenEnds> {
    match &entity.geometry {
        SemanticGeometry::Line { start, end } => {
            let dir = normalize(sub(*end, *start));
            Ok(OpenEnds {
                start: *start,
                start_tangent: scale(dir, -1.0),
                end: *end,
                end_tangent: dir,
            })
        }
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            let end_angle = start + sweep;
            let start_point = arc_point(*center, *normal, *radius, *start);
            let end_point = arc_point(*center, *normal, *radius, end_angle);
            let dir_start = arc_tangent(*center, *normal, *radius, *start, *sweep);
            let dir_end = arc_tangent(*center, *normal, *radius, end_angle, *sweep);
            Ok(OpenEnds {
                start: start_point,
                start_tangent: scale(dir_start, -1.0),
                end: end_point,
                end_tangent: dir_end,
            })
        }
        SemanticGeometry::Polyline {
            points,
            closed: false,
            ..
        } => {
            if points.len() < 2 {
                return Err(invalid(
                    "blend",
                    "degenerate",
                    "the polyline has fewer than two points",
                ));
            }
            let start = points[0];
            let start_dir = normalize(sub(points[1], start));
            let end = points[points.len() - 1];
            let end_dir = normalize(sub(end, points[points.len() - 2]));
            Ok(OpenEnds {
                start,
                start_tangent: scale(start_dir, -1.0),
                end,
                end_tangent: end_dir,
            })
        }
        other => Err(unsupported(
            "blend",
            "unsupported",
            format!(
                "BLEND supports open LINE, ARC and LWPOLYLINE only; got {}",
                class_name(other)
            ),
        )),
    }
}
/// Normalise an angle in radians into `(-π, π]`, so a stored text rotation stays
/// in the range the other rotation writers use and two equivalent angles compare
/// equal.
pub(crate) fn normalize_angle(angle: f64) -> f64 {
    use std::f64::consts::{PI, TAU};
    let mut value = angle % TAU;
    if value <= -PI {
        value += TAU;
    }
    if value > PI {
        value -= TAU;
    }
    value
}
pub(crate) fn arc_point(center: Point3, normal: Point3, radius: f64, angle: f64) -> Point3 {
    let axis = if length(normal) > EPS {
        normalize(normal)
    } else {
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        }
    };
    let mut x_axis = cross(
        Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        axis,
    );
    if length(x_axis) <= EPS {
        x_axis = cross(
            Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            axis,
        );
    }
    let x_axis = normalize(x_axis);
    let y_axis = normalize(cross(axis, x_axis));
    add(
        center,
        add(
            scale(x_axis, radius * angle.cos()),
            scale(y_axis, radius * angle.sin()),
        ),
    )
}
pub(crate) fn arc_tangent(
    center: Point3,
    normal: Point3,
    radius: f64,
    angle: f64,
    sweep: f64,
) -> Point3 {
    let point = arc_point(center, normal, radius, angle);
    let radial = normalize(sub(point, center));
    let axis = if length(normal) > EPS {
        normalize(normal)
    } else {
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        }
    };
    let dir = normalize(cross(axis, radial));
    if sweep < 0.0 {
        scale(dir, -1.0)
    } else {
        dir
    }
}
/// Pick the two nearest ends and return the blend direction at each: from the
/// chosen end **into** the gap.
pub(crate) fn nearest_ends(
    a: OpenEnds,
    b: OpenEnds,
) -> CadResult<(Point3, Point3, Point3, Point3)> {
    let candidates = [
        (a.start, a.start_tangent, b.start, b.start_tangent),
        (a.start, a.start_tangent, b.end, b.end_tangent),
        (a.end, a.end_tangent, b.start, b.start_tangent),
        (a.end, a.end_tangent, b.end, b.end_tangent),
    ];
    let mut best = None;
    for (pa, ta, pb, tb) in candidates {
        let gap = length(sub(pb, pa));
        if !gap.is_finite() {
            continue;
        }
        if best.is_none_or(|(_, _, _, _, best_gap)| gap < best_gap) {
            best = Some((pa, ta, pb, tb, gap));
        }
    }
    let Some((pa, ta, pb, tb, _)) = best else {
        return Err(invalid("blend", "degenerate", "no finite end pair"));
    };
    // Both stored tangents point **out** of their own curve, i.e. into the gap
    // between the two chosen ends; the cubic control points move along them.
    Ok((pa, pb, ta, tb))
}
pub(crate) fn reason(ext: ExtendedCommandId) -> String {
    let text = match ext {
        ExtendedCommandId::DimArc => {
            "dimarc.unsupported: the dimension domain has no arc-length kind"
        }
        ExtendedCommandId::Calc => "cal.unsupported: no expression evaluator is implemented",
        other => {
            return format!(
                "{}: this command is not a Wave 9 draw/refusal",
                other.selector().to_ascii_lowercase()
            )
        }
    };
    text.to_string()
}
