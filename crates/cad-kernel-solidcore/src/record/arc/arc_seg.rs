#![allow(unused_imports, unused_macros)]
use super::*;

/// A neutral circular arc with its frame resolved to unit vectors.
pub(crate) struct ArcSeg {
    pub(crate) center: Point3,
    pub(crate) normal: Point3,
    pub(crate) u_dir: Point3,
    pub(crate) radius: f64,
    pub(crate) start: Point3,
    pub(crate) end: Point3,
}
/// Map one authored boundary curve to its record edge (creating it on first use).
pub(crate) fn authored_segment(
    record: &mut Record,
    vertex_of: &mut HashMap<[u64; 3], u32>,
    edge_of: &mut HashMap<([u64; 3], [u64; 3]), u32>,
    arcs: &mut Vec<ArcEdge>,
    circles: &mut Vec<CircleEdge>,
    curve: &BrepCurve,
    face: u32,
) -> Result<Authored, LiftRefusal> {
    authored_with_seam(record, vertex_of, edge_of, arcs, circles, curve, face, None)
}
/// [`authored_segment`] with an **explicit seam point** for a full circle.
///
/// Two circles of one seam loop (a torus's tube circle and its outer equator)
/// must share one record vertex, and vertices dedup on exact bits. Their seams
/// computed independently — `(origin + x·R) + x·r` versus `origin + x·(R + r)` —
/// differ by a rounding step for most inputs, so the loop would not chain. The
/// caller that knows both circles computes the shared point once and passes it
/// here for both.
#[allow(clippy::too_many_arguments)]
pub(crate) fn authored_with_seam(
    record: &mut Record,
    vertex_of: &mut HashMap<[u64; 3], u32>,
    edge_of: &mut HashMap<([u64; 3], [u64; 3]), u32>,
    arcs: &mut Vec<ArcEdge>,
    circles: &mut Vec<CircleEdge>,
    curve: &BrepCurve,
    face: u32,
    seam: Option<Point3>,
) -> Result<Authored, LiftRefusal> {
    match curve {
        BrepCurve::Line { start, end } => {
            if !finite_point(*start) || !finite_point(*end) {
                return Err(LiftRefusal::unsupported(format!(
                    "face {face} has a boundary point that is not finite"
                )));
            }
            let (edge, forward) = edge_use(record, vertex_of, edge_of, (*start, *end), face)?;
            Ok(Authored {
                edge,
                forward,
                segment: Segment::Line {
                    start: *start,
                    end: *end,
                },
                domain_samples: vec![*start, *end],
            })
        }
        BrepCurve::Arc {
            center,
            normal,
            u_dir,
            radius,
            start,
            end,
        } => {
            let arc = ArcSeg {
                center: *center,
                normal: *normal,
                u_dir: *u_dir,
                radius: *radius,
                start: *start,
                end: *end,
            };
            let (edge, forward) = arc_edge_use(record, vertex_of, arcs, &arc, face)?;
            // The face's parameter box must contain the whole arc, and a chord
            // estimate would cut its bulge; the circle's axis box is the safe
            // superset (a plane has no bounded natural domain, so a loose box
            // costs nothing here).
            let mut domain_samples = vec![*start, *end];
            for (dx, dy, dz) in [
                (-1.0, 0.0, 0.0),
                (1.0, 0.0, 0.0),
                (0.0, -1.0, 0.0),
                (0.0, 1.0, 0.0),
                (0.0, 0.0, -1.0),
                (0.0, 0.0, 1.0),
            ] {
                domain_samples.push(Point3 {
                    x: center.x + radius * dx,
                    y: center.y + radius * dy,
                    z: center.z + radius * dz,
                });
            }
            Ok(Authored {
                edge,
                forward,
                segment: Segment::Arc,
                domain_samples,
            })
        }
        BrepCurve::Circle {
            center,
            normal,
            u_dir,
            radius,
        } => {
            let (edge, forward) = circle_edge_use(
                record, vertex_of, circles, *center, *normal, *u_dir, *radius, face, seam,
            )?;
            // The face's parameter box must contain the whole circle and every
            // arc a trimmed face is bounded by; the circle's axis box is the safe
            // superset for a plane's box (a plane has no bounded natural domain,
            // so a loose box costs nothing).
            let mut domain_samples = Vec::with_capacity(6);
            for (dx, dy, dz) in [
                (-1.0, 0.0, 0.0),
                (1.0, 0.0, 0.0),
                (0.0, -1.0, 0.0),
                (0.0, 1.0, 0.0),
                (0.0, 0.0, -1.0),
                (0.0, 0.0, 1.0),
            ] {
                domain_samples.push(Point3 {
                    x: center.x + radius * dx,
                    y: center.y + radius * dy,
                    z: center.z + radius * dz,
                });
            }
            Ok(Authored {
                edge,
                forward,
                segment: Segment::Circle,
                domain_samples,
            })
        }
        other => Err(LiftRefusal::non_planar(format!(
            "face {face} has a boundary curve that is not a line, a circle or a circular arc \
             ({}); only line-, circle- or arc-bounded bodies are lifted",
            boundary_kind(other)
        ))),
    }
}
/// Create (or find) the record edge for one **full** circle.
///
/// The record's `Curve::Circle` is a label and the geometry is the edge's NURBS
/// form; the edge's `interval` is the form's own parameter range (a whole turn on
/// the surface's quarter grid), and both vertices are the **seam point** — the
/// point at the label's `u_dir`, which is where a cap's loop and a lateral face's
/// seam edge meet it.
#[allow(clippy::too_many_arguments)] // one circle's own frame, named rather than packed
pub(crate) fn circle_edge_use(
    record: &mut Record,
    vertex_of: &mut HashMap<[u64; 3], u32>,
    circles: &mut Vec<CircleEdge>,
    center: Point3,
    normal: Point3,
    u_dir: Point3,
    radius: f64,
    face: u32,
    seam: Option<Point3>,
) -> Result<(u32, bool), LiftRefusal> {
    if !finite_point(center) {
        return Err(LiftRefusal::unsupported(format!(
            "face {face} has a circular boundary with a non-finite centre"
        )));
    }
    let normal = normalize(normal);
    let x = normalize(sub(u_dir, mul(normal, dot(u_dir, normal))));
    if !is_axis(normal) || !is_axis(x) {
        return Err(LiftRefusal::placement(format!(
            "face {face} has a circular boundary whose frame is degenerate"
        )));
    }
    if !radius.is_finite() || radius <= 0.0 {
        return Err(LiftRefusal::unsupported(format!(
            "face {face} has a circular boundary with radius {radius}; the radius must be finite \
             and positive"
        )));
    }
    let y = normalize(cross(normal, x));
    if !is_axis(y) {
        return Err(LiftRefusal::placement(format!(
            "face {face} has a circular boundary whose frame is degenerate"
        )));
    }
    // The same circle described twice is one record edge.
    let allowed = record.tolerance.max(1e-9 * radius);
    for existing in circles.iter() {
        let same_plane = dot(sub(center, existing.center), existing.normal).abs() <= allowed;
        let same_axis = dot(normal, existing.normal).abs() >= 1.0 - 1e-9;
        if same_plane
            && same_axis
            && (existing.radius - radius).abs() <= allowed
            && length(sub(center, existing.center)) <= allowed
        {
            return Ok((existing.edge, true));
        }
    }
    // The seam vertex: the caller's point when two circles must share one (see
    // [`authored_with_seam`]), else this circle's own reference point.
    let seam = match seam {
        Some(given) => {
            // A caller-supplied seam is the shared point of a seam loop; it must
            // be this circle's point at angle zero, within rounding.
            let allowed = record.tolerance.max(1e-9 * radius);
            if length(sub(given, add(center, mul(x, radius)))) > allowed {
                return Err(LiftRefusal::unsupported(format!(
                    "face {face} has a circular boundary whose shared seam point is not on its \
                     reference radius (off by more than {allowed})"
                )));
            }
            given
        }
        None => add(center, mul(x, radius)),
    };
    let seam_vertex = vertex(record, vertex_of, bits(record_point(seam)), seam);
    let (form, interval) = circle_form(
        face,
        center,
        normal,
        x,
        radius,
        [0.0, std::f64::consts::TAU],
    )?;
    let tolerance = record.tolerance;
    record.edges.push(Edge {
        // The circle is the analytic **label**; the rational NURBS form above is
        // the geometry (the record requires both for a circle), and the interval
        // is the form's own parameter range.
        curve: Curve::Circle {
            frame: Frame {
                origin: record_point(center),
                x_axis: record_point(x),
                y_axis: record_point(y),
            },
            radius,
        },
        nurbs: Some(form),
        interval,
        vertices: [seam_vertex, seam_vertex],
        tolerance,
        uses: Vec::new(),
    });
    let edge = u32::try_from(record.edges.len())
        .map_err(|_| LiftRefusal::unsupported("more edges than a record index can name"))?
        - 1;
    circles.push(CircleEdge {
        center,
        normal,
        radius,
        edge,
    });
    Ok((edge, true))
}
