#![allow(unused_imports, unused_macros)]
use super::*;

/// Create (or find) the record edge for one circular arc.
///
/// The record's `Curve::Circle` is unbounded, so the open span lives in the
/// edge's `interval`; the circle frame keeps the arc's own `u_dir` as `x_axis`,
/// so the interval is the arc's **angular** span `[start angle, end angle]` about
/// `normal`, the same parameter its NURBS form uses. The edge's two vertices are
/// the arc's endpoints, in the arc's own direction.
pub(crate) fn arc_edge_use(
    record: &mut Record,
    vertex_of: &mut HashMap<[u64; 3], u32>,
    arcs: &mut Vec<ArcEdge>,
    arc: &ArcSeg,
    face: u32,
) -> Result<(u32, bool), LiftRefusal> {
    let ArcSeg {
        center,
        normal,
        u_dir,
        radius,
        start,
        end,
    } = *arc;
    if !finite_point(center) || !finite_point(start) || !finite_point(end) {
        return Err(LiftRefusal::unsupported(format!(
            "face {face} has a circular arc with a non-finite point"
        )));
    }
    if !radius.is_finite() || radius <= 0.0 {
        return Err(LiftRefusal::unsupported(format!(
            "face {face} has a circular arc with radius {radius}; the radius must be finite and \
             positive"
        )));
    }
    let normal = normalize(normal);
    if !is_axis(normal) {
        return Err(LiftRefusal::placement(format!(
            "face {face} has a circular arc with a degenerate normal"
        )));
    }
    let u_hint = normalize(u_dir);
    if !is_axis(u_hint) || dot(u_hint, normal).abs() > 1e-6 {
        return Err(LiftRefusal::placement(format!(
            "face {face} has a circular arc whose u direction is not an in-plane axis"
        )));
    }
    // The record circle keeps the arc's own frame (`x_axis = u_dir`), so the
    // record's parameter is the angle from `u_dir` and a round trip through the
    // record gives the same `u_dir` back.
    let x = u_hint;
    let y = normalize(cross(normal, x));
    if !is_axis(y) {
        return Err(LiftRefusal::placement(format!(
            "face {face} has a circular arc whose frame is degenerate"
        )));
    }
    // A producer's endpoints can be a rounding step off the circle; anything
    // beyond that is a different geometry, not something to re-project.
    let allowed = (radius * 1e-7).max(record.tolerance);
    for p in [start, end] {
        let d = sub(p, center);
        if (length(d) - radius).abs() > allowed || dot(d, normal).abs() > allowed {
            return Err(LiftRefusal::unsupported(format!(
                "face {face} has a circular arc endpoint that is not on its circle (radius or \
                 plane off by more than {allowed})"
            )));
        }
    }
    let angle = |p: Point3| {
        let d = sub(p, center);
        dot(d, y).atan2(dot(d, x))
    };
    let start_angle = angle(start);
    let end_angle = angle(end);
    let delta = end_angle - start_angle;
    let sweep = if delta > 0.0 {
        delta
    } else {
        delta + std::f64::consts::TAU
    };
    if !(sweep > 1e-9 && sweep < std::f64::consts::TAU - 1e-9) {
        return Err(LiftRefusal::unsupported(format!(
            "face {face} has a circular arc sweeping {sweep} rad; an arc is a proper part of one \
             turn, and a full circle is not an arc"
        )));
    }
    let half = start_angle + 0.5 * sweep;
    let midpoint = add(
        center,
        add(mul(x, radius * half.cos()), mul(y, radius * half.sin())),
    );
    // One record edge per arc: the two faces sharing it reach the same point set.
    let same = |a: Point3, b: Point3| length(sub(a, b)) <= allowed;
    for existing in arcs.iter() {
        if same(existing.center, center)
            && (existing.radius - radius).abs() <= allowed
            && same(existing.midpoint, midpoint)
        {
            let forward = if same(existing.start, start) && same(existing.end, end) {
                true
            } else if same(existing.start, end) && same(existing.end, start) {
                false
            } else {
                return Err(LiftRefusal::unsupported(format!(
                    "face {face} uses a circular arc whose endpoints disagree with the edge that \
                     already carries it; a loop must chain through the same vertices"
                )));
            };
            return Ok((existing.edge, forward));
        }
    }

    let first = vertex(record, vertex_of, bits(record_point(start)), start);
    let second = vertex(record, vertex_of, bits(record_point(end)), end);
    let tolerance = record.tolerance;
    // The form `solidcore` builds for a circle is the same quarter-grid form the
    // face it bounds carries (see `super::super::surfaces`), so its interval is the
    // edge's trim in the form's parameters and the use's pcurve is exact.
    let (nurbs, interval) = circle_form(
        face,
        center,
        normal,
        x,
        radius,
        [start_angle, start_angle + sweep],
    )?;
    record.edges.push(Edge {
        // The open circle: the `Circle` record is the analytic **label** and the
        // NURBS form below is the geometry (the record requires both for a
        // circle), with the interval on the NURBS's own parameter.
        curve: Curve::Circle {
            frame: Frame {
                origin: record_point(center),
                x_axis: record_point(x),
                y_axis: record_point(y),
            },
            radius,
        },
        nurbs: Some(nurbs),
        interval,
        vertices: [first, second],
        tolerance,
        uses: Vec::new(),
    });
    let edge = u32::try_from(record.edges.len())
        .map_err(|_| LiftRefusal::unsupported("more edges than a record index can name"))?
        - 1;
    arcs.push(ArcEdge {
        center,
        radius,
        midpoint,
        start,
        end,
        edge,
    });
    Ok((edge, true))
}
/// The exact `(u, v)` image of an arc edge, on the **edge's** interval and in the
/// edge's own direction (min → max), whatever way the loop traverses it.
///
/// The projection from the plane to `(u, v)` is affine and a NURBS is invariant
/// under an affine map of its control points, so projecting the arc's own NURBS
/// form is *exact* — and its parameter is the edge's by construction. The kernel
/// integrates the trimmed face's area and inertia over these pcurves, so a chord
/// polyline here would report a wrong area even with a right volume.
pub(crate) fn arc_pcurve(
    record: &Record,
    edge: u32,
    origin: Point3,
    u_axis: Point3,
    v_axis: Point3,
) -> Result<Curve2, LiftRefusal> {
    let Some(stored) = record.edges.get(edge as usize) else {
        return Err(LiftRefusal::unsupported(
            "an arc use references an edge the record does not hold",
        ));
    };
    let Some(Curve::RationalSpline { knots, homogeneous }) = &stored.nurbs else {
        return Err(LiftRefusal::unsupported(
            "an arc edge has no rational NURBS form to project into the face",
        ));
    };
    let uv = |p: Point3| {
        let offset = sub(p, origin);
        [dot(offset, u_axis), dot(offset, v_axis)]
    };
    let mut projected = Vec::with_capacity(homogeneous.len());
    for point in homogeneous {
        let weight = point[3];
        if !weight.is_finite() || weight <= 0.0 {
            return Err(LiftRefusal::unsupported(
                "an arc edge's NURBS form has a non-positive weight",
            ));
        }
        let cartesian = Point3 {
            x: point[0] / weight,
            y: point[1] / weight,
            z: point[2] / weight,
        };
        let [u, v] = uv(cartesian);
        projected.push([u * weight, v * weight, weight]);
    }
    Ok(Curve2::RationalSpline {
        knots: knots.clone(),
        homogeneous: projected,
    })
}
