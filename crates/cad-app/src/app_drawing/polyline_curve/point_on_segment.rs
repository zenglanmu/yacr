#![allow(unused_imports, unused_macros)]
use super::*;

impl PolylineCurve {
    /// The point at local segment parameter `t`.
    pub(crate) fn point_on_segment(&self, segment: usize, t: f64) -> CadResult<Point3> {
        let (a, b) = self.endpoints(segment);
        let bulge = self.bulge_at(segment);
        if bulge.abs() <= 1e-9 {
            let d = cad_geometry::sub(b, a);
            return Ok(cad_geometry::add(a, cad_geometry::scale(d, t)));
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
        )
        .ok_or_else(|| {
            polyline_refusal(
                self.prefix,
                "degenerate_piece",
                "a bulged segment could not be resolved as a circular arc",
            )
        })?
        else {
            return Err(polyline_refusal(
                self.prefix,
                "degenerate_piece",
                "a bulged segment did not resolve to an arc",
            ));
        };
        let (ax, ay, _) = arbitrary_axis(normal);
        let angle = start + sweep * t;
        Ok(cad_geometry::add(
            center,
            cad_geometry::add(
                cad_geometry::scale(ax, radius * angle.cos()),
                cad_geometry::scale(ay, radius * angle.sin()),
            ),
        ))
    }

    /// The open polyline on the forward span `[u_start, u_end]`.
    ///
    /// For a closed curve `u_start`/`u_end` may be unwrapped (`u_end` up to one
    /// full period past `u_start`); segment indices wrap.
    pub(crate) fn sub_curve(&self, u_start: f64, u_end: f64) -> CadResult<SemanticGeometry> {
        let n = self.segment_count();
        let eps = 1e-12;
        if !u_start.is_finite() || !u_end.is_finite() || u_end - u_start <= eps {
            return Err(polyline_refusal(
                self.prefix,
                "degenerate_piece",
                "the kept polyline span is empty",
            ));
        }
        if self.closed {
            if u_end - u_start > n as f64 + eps {
                return Err(polyline_refusal(
                    self.prefix,
                    "degenerate_piece",
                    "the kept polyline span is longer than one full period",
                ));
            }
        } else if u_start < -eps || u_end > n as f64 + eps {
            return Err(polyline_refusal(
                self.prefix,
                "degenerate_piece",
                "the kept polyline span is outside the open polyline",
            ));
        }
        let start_index = u_start.floor().max(0.0) as usize;
        let end_inclusive = if (u_end - u_end.floor()).abs() <= eps {
            (u_end.ceil() as usize).saturating_sub(1)
        } else {
            u_end.floor() as usize
        };
        let mut points = Vec::new();
        let mut bulges = Vec::new();
        for global in start_index..=end_inclusive {
            let segment = if self.closed {
                global % n
            } else if global < n {
                global
            } else {
                break;
            };
            let lo = if global == start_index {
                (u_start - global as f64).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let hi = if global == end_inclusive {
                (u_end - global as f64).clamp(0.0, 1.0)
            } else {
                1.0
            };
            if hi - lo <= eps {
                continue;
            }
            let start = self.point_on_segment(segment, lo)?;
            let end = self.point_on_segment(segment, hi)?;
            if points.is_empty() {
                points.push(start);
            } else if distance(*points.last().expect("non-empty"), start) > cut_tolerance() {
                // A gap can only come from a degenerate skipped segment; keep the
                // chain continuous with a straight connector rather than losing it.
                points.push(start);
                bulges.push(0.0);
            }
            bulges.push(sub_bulge(self.bulge_at(segment), lo, hi));
            points.push(end);
        }
        if points.len() < 2 {
            return Err(polyline_refusal(
                self.prefix,
                "degenerate_piece",
                "the kept polyline piece has fewer than two vertices",
            ));
        }
        Ok(SemanticGeometry::Polyline {
            points,
            bulges,
            closed: false,
            width: 0.0,
        })
    }

    /// Split an **open** polyline at the projection of `point` (BREAKATPOINT).
    pub(crate) fn split_at_point(
        &self,
        point: Point3,
        tol: f64,
    ) -> CadResult<(SemanticGeometry, SemanticGeometry)> {
        if self.closed {
            return Err(polyline_refusal(
                self.prefix,
                "closed",
                "BREAKATPOINT does not split a closed polyline",
            ));
        }
        let n = self.segment_count() as f64;
        let Some(u) = self.project_param(point, tol)? else {
            return Err(polyline_refusal(
                self.prefix,
                "projection_failed",
                "the point has no projection onto the polyline",
            ));
        };
        let total = self.total_length().max(tol);
        let param_tol = (tol / total).max(1e-12);
        if u <= param_tol || u >= n - param_tol {
            return Err(polyline_refusal(
                self.prefix,
                "point_at_endpoint",
                "the break point coincides with an endpoint of the polyline; there is no \
                 interior split to make",
            ));
        }
        Ok((self.sub_curve(0.0, u)?, self.sub_curve(u, n)?))
    }

    /// Open a **closed** polyline at the projection of `point` (BREAKATPOINT).
    ///
    /// The result is one open polyline that starts and ends at the break point
    /// and keeps every segment (and bulge) of the loop: a single point cannot
    /// leave two non-degenerate pieces of a closed loop, so the honest result is
    /// the loop with its seam moved to that point. An **open** polyline is
    /// refused here; the caller uses [`Self::split_at_point`] for those.
    pub(crate) fn open_at_point(&self, point: Point3, tol: f64) -> CadResult<SemanticGeometry> {
        if !self.closed {
            return Err(polyline_refusal(
                self.prefix,
                "not_closed",
                "opening a polyline at one point needs a closed polyline",
            ));
        }
        let n = self.segment_count() as f64;
        let Some(u) = self.project_param(point, tol)? else {
            return Err(polyline_refusal(
                self.prefix,
                "projection_failed",
                "the point has no projection onto the polyline",
            ));
        };
        let total = self.total_length().max(tol);
        let param_tol = (tol / total).max(1e-12);
        // A projection onto the seam is the same opening as the stored start.
        let u = if u >= n - param_tol { 0.0 } else { u };
        self.sub_curve(u, u + n)
    }

    /// Insert one vertex on segment `segment` at its local parameter `t`,
    /// **without changing the curve's shape** (`PEDIT Edit vertex` → `Insert`).
    ///
    /// The inserted vertex is the exact point of the existing segment at `t`,
    /// and a bulged segment is split into the two sub-arcs of the same circle
    /// (`sub_bulge`), so a straight or bulged polyline keeps its geometry
    /// exactly. `t` must be strictly inside the segment; inserting on an
    /// existing vertex is refused by name.
    pub(crate) fn insert_vertex_at(
        &self,
        segment: usize,
        t: f64,
    ) -> CadResult<(Vec<Point3>, Vec<f64>)> {
        if segment >= self.segment_count() {
            return Err(polyline_refusal(
                self.prefix,
                "vertex_out_of_range",
                format!(
                    "segment {segment} does not exist (the polyline has {} segments)",
                    self.segment_count()
                ),
            ));
        }
        if !t.is_finite() || t <= 1e-9 || t >= 1.0 - 1e-9 {
            return Err(polyline_refusal(
                self.prefix,
                "vertex_insert_at_vertex",
                "the insert point coincides with an existing vertex of the segment",
            ));
        }
        let point = self.point_on_segment(segment, t)?;
        let bulge = self.bulge_at(segment);
        let mut points = self.points.clone();
        let mut bulges = self.bulges.clone();
        points.insert(segment + 1, point);
        bulges[segment] = sub_bulge(bulge, 0.0, t);
        bulges.insert(segment + 1, sub_bulge(bulge, t, 1.0));
        Ok((points, bulges))
    }
}
/// The bulge of the sub-arc `[lo, hi]` of a segment with `bulge`.
pub(crate) fn sub_bulge(bulge: f64, lo: f64, hi: f64) -> f64 {
    if bulge.abs() <= 1e-9 {
        return 0.0;
    }
    let theta = 4.0 * bulge.atan();
    let sweep = theta * (hi - lo);
    if sweep.abs() <= 1e-12 {
        return 0.0;
    }
    cad_geometry::arc_sweep_to_bulge(sweep).unwrap_or(0.0)
}
/// The XY direction angle (radians) of `v`, or `None` when its in-plane
/// component vanishes (a purely vertical direction) or is non-finite.
pub(crate) fn in_plane_direction(v: Point3) -> Option<f64> {
    if !v.x.is_finite() || !v.y.is_finite() || v.x.hypot(v.y) <= 1e-12 {
        None
    } else {
        Some(v.y.atan2(v.x))
    }
}
