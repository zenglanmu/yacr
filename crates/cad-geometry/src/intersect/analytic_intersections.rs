#![allow(unused_imports, unused_macros)]
use super::*;

/// Analytic intersection when both operands are conic primitives.
///
/// Returns `None` when the pair is not solved analytically, so the caller can
/// fall back to sampling.
pub(crate) fn analytic_intersections(a: &Conic, b: &Conic, tol: f64) -> Option<Vec<Point3>> {
    use Conic::*;
    let mut out = Vec::new();
    match (a, b) {
        (Segment { a: a1, b: a2 }, Segment { a: b1, b: b2 }) => {
            if let Some(p) = segment_segment_intersection_3d(*a1, *a2, *b1, *b2, tol) {
                out.push(p);
            }
            Some(out)
        }
        (
            Segment { a: a1, b: a2 },
            Circle {
                center,
                normal,
                radius,
            },
        )
        | (
            Circle {
                center,
                normal,
                radius,
            },
            Segment { a: a1, b: a2 },
        ) => Some(segment_circle_points(
            *a1, *a2, *center, *normal, *radius, tol,
        )),
        (
            Segment { a: a1, b: a2 },
            Arc {
                center,
                normal,
                radius,
                start,
                sweep,
            },
        )
        | (
            Arc {
                center,
                normal,
                radius,
                start,
                sweep,
            },
            Segment { a: a1, b: a2 },
        ) => {
            let hits = segment_circle_points(*a1, *a2, *center, *normal, *radius, tol);
            let (ax, ay, _) = arbitrary_axis(*normal);
            let ang_tol = (tol / radius.abs().max(1e-12)).max(1e-12);
            for p in hits {
                let v = sub(p, *center);
                if angle_on_arc(dot(v, ay).atan2(dot(v, ax)), *start, *sweep, ang_tol) {
                    push_unique(&mut out, p, tol);
                }
            }
            Some(out)
        }
        (
            Segment { a: a1, b: a2 },
            Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
            },
        )
        | (
            Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
            },
            Segment { a: a1, b: a2 },
        ) => Some(segment_ellipse_points(
            *a1,
            *a2,
            *center,
            *normal,
            *major_axis,
            *ratio,
            *start,
            *sweep,
            tol,
        )),
        (
            Circle {
                center: c1,
                normal: n1,
                radius: r1,
            },
            Circle {
                center: c2,
                normal: n2,
                radius: r2,
            },
        ) => circle_circle_points(*c1, *n1, *r1, *c2, *n2, *r2, tol),
        (
            Circle {
                center: c1,
                normal: n1,
                radius: r1,
            },
            Arc {
                center: c2,
                normal: n2,
                radius: r2,
                start,
                sweep,
            },
        )
        | (
            Arc {
                center: c2,
                normal: n2,
                radius: r2,
                start,
                sweep,
            },
            Circle {
                center: c1,
                normal: n1,
                radius: r1,
            },
        ) => {
            let hits = circle_circle_points(*c1, *n1, *r1, *c2, *n2, *r2, tol)?;
            let (ax, ay, _) = arbitrary_axis(*n2);
            let ang_tol = (tol / r2.abs().max(1e-12)).max(1e-12);
            for p in hits {
                let v = sub(p, *c2);
                if angle_on_arc(dot(v, ay).atan2(dot(v, ax)), *start, *sweep, ang_tol) {
                    push_unique(&mut out, p, tol);
                }
            }
            Some(out)
        }
        (
            Arc {
                center: c1,
                normal: n1,
                radius: r1,
                start: s1,
                sweep: w1,
            },
            Arc {
                center: c2,
                normal: n2,
                radius: r2,
                start: s2,
                sweep: w2,
            },
        ) => {
            let hits = circle_circle_points(*c1, *n1, *r1, *c2, *n2, *r2, tol)?;
            let (ax1, ay1, _) = arbitrary_axis(*n1);
            let (ax2, ay2, _) = arbitrary_axis(*n2);
            for p in hits {
                let v1 = sub(p, *c1);
                let v2 = sub(p, *c2);
                let a1 = dot(v1, ay1).atan2(dot(v1, ax1));
                let a2 = dot(v2, ay2).atan2(dot(v2, ax2));
                if angle_on_arc(a1, *s1, *w1, 1e-9) && angle_on_arc(a2, *s2, *w2, 1e-9) {
                    push_unique(&mut out, p, tol);
                }
            }
            Some(out)
        }
        _ => None,
    }
}
