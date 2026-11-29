#![allow(unused_imports, unused_macros)]
use super::*;

/// Re-read one selected ref as a model-space `LINE`.
pub(crate) fn resolve_line(
    drawing: &cad_db::DrawingDatabase,
    command: &Command,
    reference: &SelectionRef,
) -> CadResult<SelectedLine> {
    if reference.document != command.document {
        return Err(invalid(
            "not_addressable",
            format!(
                "the ref for entity {} belongs to another document",
                reference.entity.0
            ),
        ));
    }
    if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
        return Err(unsupported(
            "not_addressable",
            format!(
                "entity {} is referenced through a block instance or a sub-element; pick the \
                 line entity itself",
                reference.entity.0
            ),
        ));
    }
    let entity = drawing.entity(reference.entity).cloned().ok_or_else(|| {
        invalid(
            "target_missing",
            format!(
                "entity {} does not exist in this drawing",
                reference.entity.0
            ),
        )
    })?;
    if entity.space != SpaceId::Model {
        return Err(unsupported(
            "space",
            format!(
                "entity {} is not in model space; MLEDIT is model-space only",
                reference.entity.0
            ),
        ));
    }
    let (start, end) = match &entity.geometry {
        SemanticGeometry::Line { start, end } => (*start, *end),
        SemanticGeometry::Compound(_) if entity.object.type_key == "AcDbMline" => {
            return Err(unsupported(
                "acdbmline_model",
                format!(
                    "entity {} is a stored AcDbMline compound; this build keeps only its \
                     per-element polylines, so it has no editable join/cap/vertex model — use \
                     the two LINEs the MLINE command creates",
                    entity.id.0
                ),
            ))
        }
        other => {
            return Err(unsupported(
                "not_line",
                format!(
                    "entity {} is a {} entity, not a LINE",
                    entity.id.0,
                    class_name(other)
                ),
            ))
        }
    };
    let line = SelectedLine { entity, start, end };
    if line.length() <= MLEDIT_EPS {
        return Err(invalid(
            "degenerate",
            format!("entity {} is a zero-length LINE", line.entity.id.0),
        ));
    }
    Ok(line)
}
/// The intersection of two infinite lines, or a named refusal.
pub(crate) fn line_intersection(first: &SelectedLine, second: &SelectedLine) -> CadResult<Point3> {
    let r = first.direction();
    let s = second.direction();
    let denominator = cross(r, s).z;
    let scale_factor = first.length() * second.length();
    if !denominator.is_finite() || denominator.abs() <= MLEDIT_EPS * scale_factor {
        return Err(unsupported(
            "parallel",
            format!(
                "the selected lines are parallel or coincident (direction cross product \
                 {denominator}); they have no single intersection to clean up"
            ),
        ));
    }
    let delta = sub(second.start, first.start);
    let t = cross(delta, s).z / denominator;
    let intersection = cad_geometry::add(first.start, scale(r, t));
    if !is_finite_point(intersection) {
        return Err(invalid(
            "no_intersection",
            "the intersection of the two selected lines is not finite",
        ));
    }
    Ok(intersection)
}
/// Move the endpoint nearest `intersection` onto it; `None` when already there.
pub(crate) fn trim_or_extend(
    line: &SelectedLine,
    intersection: Point3,
) -> CadResult<Option<DbEntity>> {
    let distance_start = cad_geometry::distance(line.start, intersection);
    let distance_end = cad_geometry::distance(line.end, intersection);
    let epsilon = MLEDIT_EPS * (1.0 + line.length());
    let start_at_intersection = distance_start <= epsilon;
    let end_at_intersection = distance_end <= epsilon;
    if start_at_intersection && end_at_intersection {
        // Both ends coincide with the intersection: nothing to clean up.
        return Ok(None);
    }
    if start_at_intersection || end_at_intersection {
        // One end is already the intersection; the line meets it.
        return Ok(None);
    }
    let mut after = line.entity.clone();
    after.geometry = if distance_start <= distance_end {
        SemanticGeometry::Line {
            start: intersection,
            end: line.end,
        }
    } else {
        SemanticGeometry::Line {
            start: line.start,
            end: intersection,
        }
    };
    Ok(Some(after))
}
/// Whether `intersection` lies strictly inside the segment (not at an end).
pub(crate) fn strictly_inside(line: &SelectedLine, intersection: Point3) -> bool {
    let direction = line.direction();
    let length = line.length();
    let parameter = dot(sub(intersection, line.start), direction) / (length * length);
    let epsilon = MLEDIT_EPS;
    parameter > epsilon && parameter < 1.0 - epsilon
}
