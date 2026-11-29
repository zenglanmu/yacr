#![allow(unused_imports, unused_macros)]
use super::*;

/// A polyline-layer refusal: the caller's command prefix plus the reason.
pub(crate) fn polyline_refusal(
    prefix: &str,
    code: &str,
    detail: impl std::fmt::Display,
) -> CadError {
    CadError::InvalidInput(format!("{prefix}.{code}: {detail}"))
}
/// A validated LWPOLYLINE parameter model shared by BREAK, BREAKATPOINT and
/// DIVIDE. Its parameter is `u ∈ [0, segments]`, one unit per segment.
pub(crate) struct PolylineCurve {
    pub(crate) points: Vec<Point3>,
    /// One bulge per segment (`segments = points.len()` when closed,
    /// `points.len() - 1` when open).
    pub(crate) bulges: Vec<f64>,
    pub(crate) closed: bool,
    /// The refusal prefix of the calling command (`break`, `breakatpoint`,
    /// `divide`).
    pub(crate) prefix: &'static str,
}
impl PolylineCurve {
    /// Validate and normalise a stored polyline.
    pub(crate) fn new(
        points: &[Point3],
        bulges: &[f64],
        closed: bool,
        prefix: &'static str,
    ) -> CadResult<Self> {
        let tol = cut_tolerance();
        let mut points = points.to_vec();
        let mut bulges = bulges.to_vec();
        if points.len() < 2 {
            return Err(polyline_refusal(
                prefix,
                "degenerate",
                "a polyline needs at least two vertices",
            ));
        }
        if points.iter().any(|point| !is_finite_point(*point)) {
            return Err(polyline_refusal(
                prefix,
                "invalid_point",
                "polyline vertices must be finite",
            ));
        }
        if closed && distance(points[0], *points.last().expect("checked non-empty")) <= tol {
            let original_len = points.len();
            points.pop();
            if bulges.len() == original_len {
                bulges.pop();
            }
        }
        if points.len() < 2 {
            return Err(polyline_refusal(
                prefix,
                "degenerate",
                "a closed polyline collapses to fewer than two distinct vertices",
            ));
        }
        let segments = if closed {
            points.len()
        } else {
            points.len() - 1
        };
        if bulges.len() < segments {
            if closed && bulges.len() == segments - 1 {
                bulges.push(0.0);
            } else {
                return Err(polyline_refusal(
                    prefix,
                    "unsupported",
                    format!(
                        "the polyline has {} vertices and {} bulges; one bulge per segment is \
                         required",
                        points.len(),
                        bulges.len()
                    ),
                ));
            }
        }
        bulges.truncate(segments);
        let has_bulge = bulges.iter().any(|bulge| bulge.abs() > 1e-9);
        if has_bulge && !cad_geometry::is_xy_parallel(&points) {
            return Err(CadError::Unsupported(format!(
                "{prefix}.bulged_segment: a bulged polyline must be +Z planar to resolve its \
                 arc segments"
            )));
        }
        Ok(Self {
            points,
            bulges,
            closed,
            prefix,
        })
    }

    pub(crate) fn is_closed(&self) -> bool {
        self.closed
    }

    pub(crate) fn segment_count(&self) -> usize {
        if self.closed {
            self.points.len()
        } else {
            self.points.len() - 1
        }
    }

    pub(crate) fn bulge_at(&self, segment: usize) -> f64 {
        self.bulges.get(segment).copied().unwrap_or(0.0)
    }

    pub(crate) fn endpoints(&self, segment: usize) -> (Point3, Point3) {
        let start = self.points[segment];
        let end = if self.closed || segment + 1 < self.points.len() {
            self.points[(segment + 1) % self.points.len()]
        } else {
            self.points[segment + 1]
        };
        (start, end)
    }

    /// The point at the segment parameter `u` (closed curves wrap).
    pub(crate) fn point_at(&self, u: f64) -> Point3 {
        let n = self.segment_count();
        if n == 0 {
            return self.points[0];
        }
        let u = if self.closed {
            u.rem_euclid(n as f64)
        } else {
            u.clamp(0.0, n as f64)
        };
        if !self.closed && u >= n as f64 {
            return *self.points.last().expect("validated non-empty");
        }
        let segment = (u.floor() as usize).min(n - 1);
        self.point_on_segment(segment, u - segment as f64)
            .unwrap_or_else(|_| self.points[segment])
    }

    /// The nearest point of one segment and its local `t ∈ [0, 1]`.
    fn project_on_segment(&self, segment: usize, point: Point3, tol: f64) -> Option<(f64, f64)> {
        let (a, b) = self.endpoints(segment);
        let bulge = self.bulge_at(segment);
        if bulge.abs() <= 1e-9 {
            let d = cad_geometry::sub(b, a);
            let len2 = cad_geometry::dot(d, d);
            if !len2.is_finite() || len2 <= 0.0 {
                return None;
            }
            let t = (cad_geometry::dot(cad_geometry::sub(point, a), d) / len2).clamp(0.0, 1.0);
            let closest = cad_geometry::add(a, cad_geometry::scale(d, t));
            return Some((t, cad_geometry::distance(closest, point)));
        }
        let SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } = bulge_arc_geometry(
            a,
            b,
            bulge,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        )?
        else {
            return None;
        };
        if !radius.is_finite() || radius <= tol || sweep.abs() <= 1e-12 {
            return None;
        }
        let (ax, ay, _) = arbitrary_axis(normal);
        let v = cad_geometry::sub(point, center);
        let (rx, ry) = (cad_geometry::dot(v, ax), cad_geometry::dot(v, ay));
        if rx.hypot(ry) <= tol {
            return None;
        }
        let angle = ry.atan2(rx);
        let raw = if sweep >= 0.0 {
            norm_tau(angle - start)
        } else {
            -norm_tau(start - angle)
        };
        let t = (raw / sweep).clamp(0.0, 1.0);
        let at = start + sweep * t;
        let closest = cad_geometry::add(
            center,
            cad_geometry::add(
                cad_geometry::scale(ax, radius * at.cos()),
                cad_geometry::scale(ay, radius * at.sin()),
            ),
        );
        Some((t, cad_geometry::distance(closest, point)))
    }

    /// The parameter of the projection of `point` onto the nearest segment.
    pub(crate) fn project_param(&self, point: Point3, tol: f64) -> CadResult<Option<f64>> {
        let mut best: Option<(usize, f64, f64)> = None;
        for segment in 0..self.segment_count() {
            if let Some((t, dist)) = self.project_on_segment(segment, point, tol) {
                if best.is_none_or(|(_, _, best_dist)| dist < best_dist) {
                    best = Some((segment, t, dist));
                }
            }
        }
        Ok(best.map(|(segment, t, _)| segment as f64 + t))
    }

    /// The total arc length of the polyline (exact for straight and circular
    /// bulged segments).
    pub(crate) fn total_length(&self) -> f64 {
        (0..self.segment_count())
            .map(|segment| self.segment_length(segment))
            .sum()
    }

    /// One segment as the analytic geometry it really is: a LINE, or the exact
    /// ARC of a bulge (`bulge_arc_geometry`, the same construction
    /// [`Self::point_on_segment`] and [`Self::segment_length`] use).
    ///
    /// `None` for a segment whose two vertices coincide. A bulge too shallow to
    /// carry an arc is the chord, exactly like the boundary collector reads it, so
    /// a straight segment is never reported as an arc.
    pub(crate) fn segment_geometry(&self, segment: usize) -> Option<SemanticGeometry> {
        let (a, b) = self.endpoints(segment);
        if distance(a, b) <= 1e-12 {
            return None;
        }
        let bulge = self.bulge_at(segment);
        if bulge.abs() <= 1e-9 {
            return Some(SemanticGeometry::Line { start: a, end: b });
        }
        Some(
            bulge_arc_geometry(
                a,
                b,
                bulge,
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
            )
            .unwrap_or(SemanticGeometry::Line { start: a, end: b }),
        )
    }

    /// The exact arc length of one segment.
    pub(crate) fn segment_length(&self, segment: usize) -> f64 {
        let (a, b) = self.endpoints(segment);
        let bulge = self.bulge_at(segment);
        if bulge.abs() <= 1e-9 {
            return distance(a, b);
        }
        bulge_arc_geometry(
            a,
            b,
            bulge,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        )
        .and_then(|geometry| match geometry {
            SemanticGeometry::Arc { radius, sweep, .. } => Some(radius * sweep.abs()),
            _ => None,
        })
        .unwrap_or_else(|| distance(a, b))
    }

    /// The point at `target` arc length from the start (closed curves wrap).
    pub(crate) fn point_at_distance(&self, target: f64) -> Point3 {
        let total = self.total_length();
        if !target.is_finite() {
            return self.point_at(0.0);
        }
        let target = if self.closed {
            target.rem_euclid(total)
        } else {
            target.clamp(0.0, total)
        };
        let mut traversed = 0.0;
        for segment in 0..self.segment_count() {
            let length = self.segment_length(segment);
            if traversed + length >= target {
                let fraction = if length > 0.0 {
                    (target - traversed) / length
                } else {
                    0.0
                };
                return self
                    .point_on_segment(segment, fraction)
                    .unwrap_or_else(|_| self.point_at(segment as f64));
            }
            traversed += length;
        }
        self.point_at(self.segment_count() as f64)
    }

    /// The unit tangent direction angle (radians) at `target` arc length, or
    /// `None` when the polyline has no in-plane (XY) tangent there.
    ///
    /// Exact, not a difference quotient: a straight segment contributes its chord
    /// direction and a bulged segment the circular arc's tangent. At an exact
    /// interior vertex (the target lands on a segment boundary) the **outgoing**
    /// segment is chosen, so the value never straddles two segments (the old
    /// `point_at_distance(d ± h)` approximation turned a corner into a bisector
    /// and a long/narrow segment into a wrong direction).
    pub(crate) fn tangent_angle_at_distance(&self, target: f64) -> Option<f64> {
        let total = self.total_length();
        if !total.is_finite() || total <= 0.0 || !target.is_finite() {
            return None;
        }
        let target = if self.closed {
            target.rem_euclid(total)
        } else {
            target.clamp(0.0, total)
        };
        let eps = 1e-9;
        let mut traversed = 0.0;
        let mut chosen = self.segment_count().saturating_sub(1);
        let mut local = 0.0;
        for segment in 0..self.segment_count() {
            let length = self.segment_length(segment);
            if target < traversed + length - eps || segment + 1 == self.segment_count() {
                chosen = segment;
                local = if length > 0.0 {
                    ((target - traversed) / length).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                break;
            }
            traversed += length;
        }
        let (a, b) = self.endpoints(chosen);
        let bulge = self.bulge_at(chosen);
        if bulge.abs() <= 1e-9 {
            return in_plane_direction(cad_geometry::sub(b, a));
        }
        let SemanticGeometry::Arc {
            radius,
            start,
            sweep,
            normal,
            ..
        } = bulge_arc_geometry(
            a,
            b,
            bulge,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        )?
        else {
            return None;
        };
        if !radius.is_finite() || radius <= 0.0 || sweep.abs() <= 1e-12 {
            return None;
        }
        let (ax, ay, _) = arbitrary_axis(normal);
        let angle = start + sweep * local;
        let tangent = cad_geometry::add(
            cad_geometry::scale(ax, -angle.sin()),
            cad_geometry::scale(ay, angle.cos()),
        );
        // The arc's own travel direction is sign(sweep) times the +t tangent.
        let tangent = if sweep < 0.0 {
            cad_geometry::scale(tangent, -1.0)
        } else {
            tangent
        };
        in_plane_direction(tangent)
    }
}
