#![allow(unused_imports, unused_macros)]
use super::*;

/// The in-plane **angle** of `to` as seen from `center`, or `None` when the
/// target has no in-plane direction at all (it sits on the centre, or on the
/// normal through it, or the projection is non-finite).
///
/// This is the arc-endpoint rule: the out-of-plane offset is discarded by
/// construction (`atan2` of the two in-plane components), so dragging an endpoint
/// can never tilt the arc out of its own plane.
pub(crate) fn in_plane_angle(center: Point3, axes: (Point3, Point3), to: Point3) -> Option<f64> {
    let offset = sub(to, center);
    let u = dot(offset, axes.0);
    let v = dot(offset, axes.1);
    if !u.is_finite() || !v.is_finite() || (u == 0.0 && v == 0.0) {
        return None;
    }
    Some(v.atan2(u))
}
/// Wrap an angle into `(0, 2π]` — the positive-direction extent between two
/// angles (the same normalization the importer's `normalize_sweep` performs).
pub(crate) fn wrap_positive(angle: f64) -> f64 {
    let tau = std::f64::consts::TAU;
    let mut wrapped = angle % tau;
    if wrapped <= 0.0 {
        wrapped += tau;
    }
    wrapped
}
/// The signed sweep from `from` to `to` **in the stored direction**.
///
/// `direction` is `+1.0` for a counter-clockwise (positive-sweep) arc and `-1.0`
/// for a clockwise / reflected one, so a drag never flips the arc's side. The
/// magnitude is the in-plane extent; it is the caller's job to reject a value
/// outside `(0, 2π)`.
pub(crate) fn sweep_in_direction(from: f64, to: f64, direction: f64) -> f64 {
    if direction < 0.0 {
        -wrap_positive(from - to)
    } else {
        wrap_positive(to - from)
    }
}
/// The `LINE` drag rules (two endpoints, then the translating midpoint).
pub(crate) fn apply_line(
    start: Point3,
    end: Point3,
    id: &GripId,
    to: Point3,
) -> CadResult<SemanticGeometry> {
    match (id.kind, id.index) {
        (GripKind::Endpoint, 0) => {
            finite_target(to)?;
            if to == start {
                return Err(zero_displacement("AcDbLine start endpoint"));
            }
            Ok(SemanticGeometry::Line { start: to, end })
        }
        (GripKind::Endpoint, 1) => {
            finite_target(to)?;
            if to == end {
                return Err(zero_displacement("AcDbLine end endpoint"));
            }
            Ok(SemanticGeometry::Line { start, end: to })
        }
        (GripKind::Endpoint, index) => Err(stale_handle(format!(
            "AcDbLine has no Endpoint grip at index {index} (0 = start, 1 = end)"
        ))),
        (GripKind::Midpoint, 2) => {
            finite_target(to)?;
            let from = midpoint(start, end);
            if to == from {
                return Err(zero_displacement("AcDbLine midpoint"));
            }
            // One delta for both endpoints: the line translates, so it stays
            // parallel to itself and keeps its length.
            let delta = sub(to, from);
            let new_start = add(start, delta);
            let new_end = add(end, delta);
            if !is_finite(new_start) || !is_finite(new_end) {
                // Finite inputs can still overflow to infinity; storing that
                // would corrupt the entity, so it is refused like any other
                // unstorable coordinate.
                return Err(overflowed("AcDbLine midpoint"));
            }
            Ok(SemanticGeometry::Line {
                start: new_start,
                end: new_end,
            })
        }
        (GripKind::Midpoint, index) => Err(stale_handle(format!(
            "AcDbLine has no Midpoint grip at index {index} (only 2)"
        ))),
        (
            GripKind::Center
            | GripKind::Quadrant
            | GripKind::Vertex
            | GripKind::ControlPoint
            | GripKind::Point
            | GripKind::Insertion
            | GripKind::DefinitionPoint,
            _,
        ) => Err(stale_handle(
            "AcDbLine exposes Endpoint (0 = start, 1 = end) and Midpoint (2) grips only"
                .to_string(),
        )),
    }
}
/// The `CIRCLE` drag rules (centre, then the four in-plane quadrants).
pub(crate) fn apply_circle(
    center: Point3,
    normal: Point3,
    radius: f64,
    id: &GripId,
    to: Point3,
) -> CadResult<SemanticGeometry> {
    match (id.kind, id.index) {
        (GripKind::Center, 0) => {
            finite_target(to)?;
            if to == center {
                return Err(zero_displacement("AcDbCircle centre"));
            }
            Ok(SemanticGeometry::Circle {
                center: to,
                normal,
                radius,
            })
        }
        (GripKind::Center, index) => Err(stale_handle(format!(
            "AcDbCircle has no Center grip at index {index} (only 0)"
        ))),
        (GripKind::Quadrant, index @ 0..=3) => {
            finite_target(to)?;
            let axes = plane_axes(normal);
            let direction = QUADRANT_DIRECTIONS[usize::from(index)];
            if to == quadrant_point(center, radius, axes, direction) {
                return Err(zero_displacement("AcDbCircle quadrant"));
            }
            let new_radius = in_plane_distance(center, axes, to);
            if !new_radius.is_finite() || new_radius <= 0.0 {
                return Err(degenerate_radius(new_radius));
            }
            if new_radius == radius {
                // A target off the plane at exactly the stored radius has no
                // geometric effect (the radius rule ignores the out-of-plane
                // offset), so this is a zero-displacement refusal too: never an
                // `Ok` that would stage an unchanged entity.
                return Err(unchanged_radius(new_radius));
            }
            Ok(SemanticGeometry::Circle {
                center,
                normal,
                radius: new_radius,
            })
        }
        (GripKind::Quadrant, index) => Err(stale_handle(format!(
            "AcDbCircle has no Quadrant grip at index {index} \
             (0 = +ax, 1 = +ay, 2 = -ax, 3 = -ay)"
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
            "AcDbCircle exposes a Center grip (0) and Quadrant grips (0..=3) only".to_string(),
        )),
    }
}
/// The `ARC` drag rules: the rigid centre, then the two endpoints.
///
/// The endpoint rule (our choice, not an AutoCAD claim): the arc stays on the
/// same circle — `center`, `radius` and `normal` are returned bit-identically —
/// the dragged endpoint's angle becomes the in-plane direction of `to` from the
/// centre, the opposite endpoint keeps its angle (`start + sweep` for a start
/// drag, `start` for an end drag) and the sweep is recomputed **in the stored
/// direction**. A recomputed sweep outside the open interval `(0, 2π)` is refused
/// by name, never clamped.
pub(crate) fn apply_arc(
    center: Point3,
    normal: Point3,
    radius: f64,
    start: f64,
    sweep: f64,
    id: &GripId,
    to: Point3,
) -> CadResult<SemanticGeometry> {
    match (id.kind, id.index) {
        (GripKind::Center, 0) => {
            finite_target(to)?;
            if to == center {
                return Err(zero_displacement("AcDbArc centre"));
            }
            Ok(SemanticGeometry::Arc {
                center: to,
                normal,
                radius,
                start,
                sweep,
            })
        }
        (GripKind::Center, index) => Err(stale_handle(format!(
            "AcDbArc has no Center grip at index {index} (only 0)"
        ))),
        (GripKind::Endpoint, index @ 0..=1) => {
            finite_target(to)?;
            let axes = plane_axes(normal);
            let is_start = index == 0;
            let end_angle = start + sweep;
            // The handle's own angle and the angle the drag must keep.
            let (handle_angle, anchored_angle) = if is_start {
                (start, end_angle)
            } else {
                (end_angle, start)
            };
            let handle = if is_start {
                "AcDbArc start endpoint"
            } else {
                "AcDbArc end endpoint"
            };
            if to == arc_point(center, radius, axes, handle_angle) {
                return Err(zero_displacement(handle));
            }
            let Some(angle) = in_plane_angle(center, axes, to) else {
                // A target on the centre (or on the normal through it) has no
                // in-plane direction, so there is no endpoint angle to store.
                return Err(degenerate_arc(handle, sweep));
            };
            // `sweep < 0.0` is the clockwise / reflected arc: the recomputation
            // must stay on the same side of the circle.
            let direction = if sweep < 0.0 { -1.0 } else { 1.0 };
            let (new_start, new_sweep) = if is_start {
                (angle, sweep_in_direction(angle, anchored_angle, direction))
            } else {
                (start, sweep_in_direction(anchored_angle, angle, direction))
            };
            if new_start == start && new_sweep == sweep {
                // An off-plane target along the same in-plane ray: the angle rule
                // ignores the out-of-plane part, so nothing changes.
                return Err(zero_displacement(handle));
            }
            let extent = new_sweep.abs();
            if !new_sweep.is_finite()
                || extent <= ARC_SWEEP_EPSILON
                || std::f64::consts::TAU - extent <= ARC_SWEEP_EPSILON
            {
                return Err(degenerate_arc(handle, new_sweep));
            }
            Ok(SemanticGeometry::Arc {
                center,
                normal,
                radius,
                start: new_start,
                sweep: new_sweep,
            })
        }
        (GripKind::Endpoint, index) => Err(stale_handle(format!(
            "AcDbArc has no Endpoint grip at index {index} (0 = start point, 1 = end point)"
        ))),
        (GripKind::Quadrant, _) => Err(stale_handle(
            "AcDbArc exposes a Center grip (0) and Endpoint grips (0 = start, 1 = end), \
             not a Quadrant grip"
                .to_string(),
        )),
        (
            GripKind::Midpoint
            | GripKind::Vertex
            | GripKind::ControlPoint
            | GripKind::Point
            | GripKind::Insertion
            | GripKind::DefinitionPoint,
            _,
        ) => Err(stale_handle(
            "AcDbArc exposes a Center grip (0) and Endpoint grips (0 = start, 1 = end) only"
                .to_string(),
        )),
    }
}
/// The `ELLIPSE` drag rules: the rigid centre, then the four axis quadrants of a
/// **full** ellipse.
///
/// The quadrant rule (our choice, **not an AutoCAD claim**) sets the radius that
/// the handle names from the target's **in-plane** distance to the centre: a
/// major handle (`0`/`2`) sets `|major_axis|` while keeping the stored **minor**
/// radius, so `ratio` is recomputed from the two stored values; a minor handle
/// (`1`/`3`) sets `ratio = distance / |major_axis|` and leaves the major vector
/// bit-identical. The **axis direction never rotates**: a major drag scales the
/// stored vector, so the ellipse cannot be turned by a target off the axis and
/// the two axes stay orthogonal by construction. A **partial** ellipse (a stored
/// parameter range that is not a full turn) exposes no quadrant handle at all and
/// answers a quadrant id with [`REASON_PARTIAL_ELLIPSE`].
///
/// The stored fields arrive as a tuple so the rule stays a three-argument
/// function (clippy's `too_many_arguments`; no wrapper struct is introduced for
/// what the domain already models).
pub(crate) type EllipseParts = (Point3, Point3, Point3, f64, f64, f64);
