#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn apply_ellipse(
    ellipse: EllipseParts,
    id: &GripId,
    to: Point3,
) -> CadResult<SemanticGeometry> {
    let (center, normal, major_axis, ratio, start, sweep) = ellipse;
    match (id.kind, id.index) {
        (GripKind::Center, 0) => {
            finite_target(to)?;
            if to == center {
                return Err(zero_displacement("AcDbEllipse centre"));
            }
            Ok(SemanticGeometry::Ellipse {
                center: to,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
            })
        }
        (GripKind::Center, index) => Err(stale_handle(format!(
            "AcDbEllipse has no Center grip at index {index} (only 0)"
        ))),
        (GripKind::Quadrant, index @ 0..=3) => {
            // Handle identity first: a partial ellipse has no quadrant handle, so
            // this is not a "stale" id and not a target problem.
            if !is_full_ellipse(sweep) {
                return Err(partial_ellipse(index));
            }
            finite_target(to)?;
            let Some(axes) = ellipse_axes(normal, major_axis) else {
                return Err(degenerate_ellipse_radius(
                    "the stored plane frame is degenerate (major axis or normal)",
                ));
            };
            let direction = QUADRANT_DIRECTIONS[usize::from(index)];
            if to == ellipse_quadrant_point(center, major_axis, ratio, axes, direction) {
                return Err(zero_displacement("AcDbEllipse axis quadrant"));
            }
            let distance = in_plane_distance(center, axes, to);
            if !distance.is_finite() || distance <= 0.0 {
                return Err(degenerate_ellipse_radius(
                    "the drag target has no in-plane distance from the centre",
                ));
            }
            let major_len = length(major_axis);
            // The stored minor semi-axis (`|major_axis| * |ratio|`, the expression
            // the tessellator draws with) and the radius this handle names: the
            // major semi-axis for a major handle, the minor one otherwise.
            let minor_len = major_len * ratio.abs();
            let stored_len = if direction.0 == 0 {
                major_len
            } else {
                minor_len
            };
            if distance == stored_len {
                // The radius rule ignores where inside the plane the target sits,
                // and an ellipse axis never rotates, so a target at the stored
                // radius changes nothing — exactly like the circle rule. Refusing
                // also keeps a 1-ulp `distance / major_len` from being written as
                // a "change" that draws the same curve.
                return Err(unchanged_ellipse_radius(distance));
            }
            if direction.0 == 0 {
                // Major handle: the major radius is the measured distance, the
                // stored minor radius is kept, and the direction is the stored
                // one (the vector is scaled, never re-derived from the target).
                let new_ratio = minor_len / distance;
                if !new_ratio.is_finite() || new_ratio <= 0.0 {
                    return Err(degenerate_ellipse_radius("the recomputed ratio is invalid"));
                }
                Ok(SemanticGeometry::Ellipse {
                    center,
                    normal,
                    major_axis: scale(major_axis, distance / major_len),
                    ratio: new_ratio,
                    start,
                    sweep,
                })
            } else {
                // Minor handle: `ratio = minor / major`; the stored major vector is
                // bit-identical.
                let new_ratio = distance / major_len;
                if !new_ratio.is_finite() || new_ratio <= 0.0 {
                    return Err(degenerate_ellipse_radius("the recomputed ratio is invalid"));
                }
                if new_ratio == ratio {
                    return Err(unchanged_ellipse_radius(distance));
                }
                Ok(SemanticGeometry::Ellipse {
                    center,
                    normal,
                    major_axis,
                    ratio: new_ratio,
                    start,
                    sweep,
                })
            }
        }
        (GripKind::Quadrant, index) => Err(stale_handle(format!(
            "AcDbEllipse has no Quadrant grip at index {index} \
             (0 = +major, 1 = +minor, 2 = -major, 3 = -minor)"
        ))),
        (
            GripKind::Endpoint
            | GripKind::Midpoint
            | GripKind::Vertex
            | GripKind::ControlPoint
            | GripKind::Point
            | GripKind::Insertion
            | GripKind::DefinitionPoint,
            _,
        ) => Err(stale_handle(
            "AcDbEllipse exposes a Center grip (0) and, for a full ellipse, Quadrant grips \
             (0..=3) only"
                .to_string(),
        )),
    }
}
/// The `POLYLINE` drag rule: one vertex, in place, with every bulge preserved.
///
/// `points` are stored world-space vertices (the importer already maps the
/// LWPOLYLINE OCS to world, so there is no elevation/normal frame left to apply
/// here). The dragged vertex takes `x`/`y` from `to` and **keeps its own `z`**, so
/// a plan-view drag never changes an elevation; the other vertices, `closed` and
/// the whole `bulges` vector are returned verbatim. A bulge is therefore never
/// recomputed for the moved vertex (our reading — the segment entering and the
/// segment leaving keep the stored bulge — **not vendor-verified**).
pub(crate) fn apply_polyline(
    points: &[Point3],
    bulges: &[f64],
    closed: bool,
    id: &GripId,
    to: Point3,
) -> CadResult<SemanticGeometry> {
    match id.kind {
        GripKind::Vertex => {
            let index = usize::from(id.index);
            let Some(stored) = points.get(index) else {
                return Err(stale_handle(format!(
                    "AcDbPolyline has no Vertex grip at index {index} \
                     (it has {} stored vertices)",
                    points.len()
                )));
            };
            finite_target(to)?;
            let moved = Point3 {
                x: to.x,
                y: to.y,
                z: stored.z,
            };
            if moved == *stored {
                // Also covers a z-only target: the drag keeps the stored z, so
                // such a target would stage an unchanged vertex.
                return Err(zero_displacement("AcDbPolyline vertex"));
            }
            let mut new_points = points.to_vec();
            new_points[index] = moved;
            Ok(SemanticGeometry::Polyline {
                points: new_points,
                bulges: bulges.to_vec(),
                closed,
                width: 0.0,
            })
        }
        GripKind::Endpoint
        | GripKind::Midpoint
        | GripKind::Center
        | GripKind::Quadrant
        | GripKind::ControlPoint
        | GripKind::Point
        | GripKind::Insertion
        | GripKind::DefinitionPoint => Err(stale_handle(
            "AcDbPolyline exposes one Vertex grip per stored vertex (index = stored vertex \
             index) only"
                .to_string(),
        )),
    }
}
/// The `SPLINE` drag rule: one stored control point, every other field verbatim.
///
/// `control_points` are the **NURBS definition** points, not points on the drawn
/// curve: they are the `P_i` of `C(u) = sum(N_i(u) w_i P_i) / sum(N_i(u) w_i)`, so
/// an interior control point does not lie on the curve at all (only a clamped
/// spline's first/last one does). Dragging one therefore **redefines** that entry
/// and leaves `degree`, `knots` and `weights` **bit-identical**: no knot is
/// re-parameterised, no weight is renormalised, no fit is re-run. The result is a
/// **different NURBS** sharing the same parameterisation, which is exactly the
/// point of a control-point handle — the curve is reshaped, not translated — and
/// after such a drag the curve generally no longer passes through the points it
/// passed through before. That is our choice (AutoCAD also drags control points
/// without re-fitting, but **no vendor equivalence is claimed**).
///
/// The target is stored in all three coordinates (a control point is a free 3D
/// definition point, so nothing is projected; the plan view supplies the handle's
/// own `z`, so a plan-view drag cannot change an elevation).
///
/// An `index` outside the stored control points, **any** control-point id on an
/// internally inconsistent definition (`control_points.len() != weights.len()` or
/// `knots.len() != control_points.len() + degree + 1`, which exposes no grip at
/// all — see [`super::super::grips_for_entity`]) and any other [`GripKind`] are
/// [`REASON_STALE_HANDLE`]. Mismatched data is never repaired by guessing.
pub(crate) fn apply_spline(
    degree: u32,
    knots: &[f64],
    control_points: &[Point3],
    weights: &[f64],
    closed: bool,
    id: &GripId,
    to: Point3,
) -> CadResult<SemanticGeometry> {
    match id.kind {
        GripKind::ControlPoint => {
            if !spline_is_consistent(degree, knots, control_points, weights) {
                return Err(stale_handle(format!(
                    "AcDbSpline stores an inconsistent NURBS definition ({} control points, \
                     {} weights, {} knots for degree {degree}); it exposes no ControlPoint grip \
                     and no knot or weight is recomputed here",
                    control_points.len(),
                    weights.len(),
                    knots.len()
                )));
            }
            let index = usize::from(id.index);
            let Some(stored) = control_points.get(index) else {
                return Err(stale_handle(format!(
                    "AcDbSpline has no ControlPoint grip at index {index} \
                     (it has {} stored control points)",
                    control_points.len()
                )));
            };
            finite_target(to)?;
            if to == *stored {
                return Err(zero_displacement("AcDbSpline control point"));
            }
            let mut new_points = control_points.to_vec();
            new_points[index] = to;
            Ok(SemanticGeometry::Spline {
                degree,
                knots: knots.to_vec(),
                control_points: new_points,
                // Copied verbatim: a control-point drag changes the definition
                // point only, never the weights, the knot vector or the closed
                // flag.
                weights: weights.to_vec(),
                closed,
            })
        }
        GripKind::Endpoint
        | GripKind::Midpoint
        | GripKind::Center
        | GripKind::Quadrant
        | GripKind::Vertex
        | GripKind::Point
        | GripKind::Insertion
        | GripKind::DefinitionPoint => Err(stale_handle(
            "AcDbSpline exposes one ControlPoint grip per stored control point (index = stored \
             control-point index) only"
                .to_string(),
        )),
    }
}
/// The stored `TEXT`/`MTEXT` fields behind the [`GripKind::Insertion`] rule.
///
/// A tuple (not a wrapper struct) for the same reason as [`EllipseParts`]: the
/// rule stays a three-argument function (clippy's `too_many_arguments`), and the
/// domain already models these fields. `text` and `font` are borrowed so the rule
/// clones them exactly once, when it builds the updated geometry.
pub(crate) type TextParts<'a> = (
    &'a str,
    Point3,
    StyleId,
    f64,
    f64,
    Option<&'a str>,
    TextAlignH,
    TextAlignV,
    Option<f64>,
    f64,
    TextLineSpacing,
    bool,
);
/// The `TEXT`/`MTEXT` drag rule: the stored insertion point, every other field
/// verbatim.
///
/// The handle is the **stored** `position`, so the rule is a plain assignment:
/// `position = to` in all three coordinates (nothing is projected, and no
/// alignment or rotation offset is applied or removed). `text`, `style`,
/// `height`, `rotation`, `font`, `h_align`, `v_align` and `wrap_width` are copied
/// **bit-identically** — `wrap_width: Some(w)` is an `f64` like any other and is
/// never recomputed, and the alignment/rotation fields are simply not handles in
/// this build.
///
/// A rotation, height, wrap-width or attachment (alignment) grip is **NOT
/// IMPLEMENTED**: this rule never rewrites one of those fields, so dragging the
/// insertion point cannot change how the run is attached, turned or sized.
pub(crate) fn apply_text(
    text: TextParts<'_>,
    id: &GripId,
    to: Point3,
) -> CadResult<SemanticGeometry> {
    let (
        content,
        position,
        style,
        height,
        rotation,
        font,
        h_align,
        v_align,
        wrap_width,
        width_factor,
        line_spacing,
        mirrored,
    ) = text;
    match (id.kind, id.index) {
        (GripKind::Insertion, 0) => {
            finite_target(to)?;
            if to == position {
                return Err(zero_displacement("AcDbText insertion point"));
            }
            Ok(SemanticGeometry::Text {
                // Every other field is the stored value, bit for bit: the drag
                // moves the run's anchor only.
                text: content.to_string(),
                position: to,
                style,
                height,
                rotation,
                font: font.map(str::to_string),
                h_align,
                v_align,
                wrap_width,
                width_factor,
                line_spacing,
                mirrored,
            })
        }
        (GripKind::Insertion, index) => Err(stale_handle(format!(
            "AcDbText has no Insertion grip at index {index} (only 0)"
        ))),
        (
            GripKind::Endpoint
            | GripKind::Midpoint
            | GripKind::Center
            | GripKind::Quadrant
            | GripKind::Vertex
            | GripKind::ControlPoint
            | GripKind::Point
            | GripKind::DefinitionPoint,
            _,
        ) => Err(stale_handle(
            "AcDbText exposes a single Insertion grip (0) at the stored insertion point only"
                .to_string(),
        )),
    }
}
