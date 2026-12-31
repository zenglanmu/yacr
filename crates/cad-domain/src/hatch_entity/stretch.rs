//! Boundary-vertex STRETCH for HATCH (declared rule).
//!
//! A crossing-window STRETCH that partially encloses a hatch moves only the
//! boundary vertices that lie inside the window. The loops stay in the hatch
//! plane (the window predicate is evaluated on the world position of each
//! vertex; the displacement is projected back into the hatch-plane frame), the
//! bulges and loop flags are kept verbatim, and the derived display (boundary
//! loops + fill/pattern clipped to the moved loops) is rebuilt through the
//! ordinary [`HatchGeometry::new`] path so the pattern alignment and style
//! filtering follow the existing rules.
//!
//! Declared loop rules:
//!
//! * a loop stored as **polyline vertices** (the creation path's LINE/ARC edge
//!   chains, a closed `Polyline`/`LWPOLYLINE` boundary, a sampled ellipse) is
//!   treated like an LWPOLYLINE: every stored vertex inside the window moves and
//!   every bulge value is preserved;
//! * a loop that is one **full circle** (all segments are circular arcs on the
//!   same centre/radius whose signed sweeps sum to a full turn — the shape the
//!   creation/rebind path emits for a `CIRCLE` boundary) moves as a whole only
//!   when its centre is inside the window (`circle_center_outside` otherwise),
//!   exactly like the command's CIRCLE rule;
//! * a loop with **analytic `source_edges`** is transformed only when every
//!   edge is a `LINE` (its endpoints move by the same predicate as the stored
//!   vertices, so the exported edge form stays consistent with the sampled
//!   points). Any arc, elliptic arc or spline source edge is refused with the
//!   named `hatch_unsupported` reason: moving the sampled vertices while the
//!   analytic edges stayed stale would export a different boundary, and a
//!   single analytic arc has no closed-form stretch that preserves its source
//!   definition;
//! * a moved loop set that no longer passes the creation-path validation (self
//!   intersection, degenerate loop, unfillable display) is refused with
//!   `hatch_rebuild_failed`; the caller keeps the old hatch geometry verbatim.

use super::*;

impl HatchGeometry {
    /// Stretch the stored boundary loops by a crossing-window rule.
    ///
    /// `inside` classifies a world point against the STRETCH window(s) and
    /// `shift` applies the displacement (both are the same predicates the
    /// command uses for every other per-vertex kind). On success the returned
    /// hatch keeps the plane, style, fill, seeds, pixel size, pattern type,
    /// pattern-origin displacement and boundary association, and its `display`
    /// is re-derived from the moved loops.
    ///
    /// `Err(reason)` carries a stable suffix for the caller's named
    /// `drawing.stretch.<reason>` diagnostic and means nothing moved / the
    /// boundary cannot be stretched faithfully; the old hatch is untouched.
    pub fn stretched_boundaries(
        &self,
        inside: impl Fn(Point3) -> bool,
        shift: impl Fn(Point3) -> Point3,
    ) -> Result<HatchGeometry, &'static str> {
        let plane = self.plane;
        let mut loops: Vec<HatchLoop> = Vec::with_capacity(self.loops.len());
        let mut moved_any = false;
        let mut circle_outside = false;
        for loop_ in &self.loops {
            if let Some(edges) = &loop_.source_edges {
                if edges
                    .iter()
                    .any(|edge| !matches!(edge, BoundaryEdge::Line { .. }))
                {
                    return Err("hatch_unsupported");
                }
                let map_point = |p: [f64; 2]| {
                    let world = plane.to_world(p);
                    if inside(world) {
                        plane.to_plane(shift(world))
                    } else {
                        p
                    }
                };
                let points: Vec<[f64; 2]> = loop_.points.iter().map(|p| map_point(*p)).collect();
                let mapped_edges: Vec<BoundaryEdge> = edges
                    .iter()
                    .map(|edge| match edge {
                        BoundaryEdge::Line { start, end } => BoundaryEdge::Line {
                            start: map_point(*start),
                            end: map_point(*end),
                        },
                        // Every non-Line edge returned above; this arm is
                        // unreachable and copies the edge only to satisfy the
                        // exhaustive match without panicking.
                        other => other.clone(),
                    })
                    .collect();
                moved_any |= points != loop_.points || mapped_edges != *edges;
                loops.push(HatchLoop {
                    points,
                    bulges: loop_.bulges.clone(),
                    flags: loop_.flags,
                    source_edges: Some(mapped_edges),
                });
                continue;
            }
            if let Some((center, _radius)) = circle_of_loop(loop_) {
                if inside(plane.to_world(center)) {
                    let points: Vec<[f64; 2]> = loop_
                        .points
                        .iter()
                        .map(|p| plane.to_plane(shift(plane.to_world(*p))))
                        .collect();
                    moved_any |= points != loop_.points;
                    loops.push(HatchLoop {
                        points,
                        bulges: loop_.bulges.clone(),
                        flags: loop_.flags,
                        source_edges: None,
                    });
                } else {
                    circle_outside = true;
                    loops.push(loop_.clone());
                }
                continue;
            }
            let points: Vec<[f64; 2]> = loop_
                .points
                .iter()
                .map(|p| {
                    let world = plane.to_world(*p);
                    if inside(world) {
                        plane.to_plane(shift(world))
                    } else {
                        *p
                    }
                })
                .collect();
            moved_any |= points != loop_.points;
            loops.push(HatchLoop {
                points,
                bulges: loop_.bulges.clone(),
                flags: loop_.flags,
                source_edges: None,
            });
        }
        if !moved_any {
            return Err(if circle_outside {
                "hatch_circle_center_outside"
            } else {
                "hatch_no_vertex"
            });
        }
        let rebuilt = HatchGeometry::new(
            loops,
            self.plane,
            self.style,
            self.fill.clone(),
            self.seeds.clone(),
            self.pixel_size,
            self.pattern_type,
        )
        .map_err(|_| "hatch_rebuild_failed")?;
        // `new` starts with no phase displacement and no association; both are
        // preserved verbatim (the pattern definition rows are untouched, so the
        // displacement keeps the same frame and the pattern stays aligned to the
        // stored rows while its clipping follows the moved loops).
        rebuilt
            .with_pattern_origin(self.pattern_origin)
            .with_associativity(self.assoc.clone())
            .map_err(|_| "hatch_rebuild_failed")
    }
}

/// The common centre/radius of a loop whose every segment is a circular arc on
/// one circle and whose signed sweeps close one full turn, or `None` for any
/// other loop shape.
///
/// This is the exact shape the creation/rebind path builds from a `CIRCLE`
/// boundary (four quarter arcs, `bulge = tan(π/8)`), but the recognition is
/// representation-independent: two half arcs or any other partition of the full
/// circle is accepted as long as every segment agrees on the circle and the
/// sweeps sum to `±2π`. A polyline with any straight segment, an arc chain that
/// does not close a full turn and a loop whose arcs sit on different circles
/// are all rejected.
fn circle_of_loop(loop_: &HatchLoop) -> Option<([f64; 2], f64)> {
    let n = loop_.points.len();
    if n < 2 {
        return None;
    }
    let mut center: Option<[f64; 2]> = None;
    let mut radius = 0.0;
    let mut total_sweep = 0.0;
    for index in 0..n {
        let bulge = loop_.bulges.get(index).copied().unwrap_or(0.0);
        if !bulge.is_finite() || bulge.abs() <= 1e-12 {
            return None;
        }
        let p0 = loop_.points[index];
        let p1 = loop_.points[(index + 1) % n];
        if !p0.iter().chain(p1.iter()).all(|value| value.is_finite()) {
            return None;
        }
        let dx = p1[0] - p0[0];
        let dy = p1[1] - p0[1];
        let chord = (dx * dx + dy * dy).sqrt();
        if !chord.is_finite() || chord <= 1e-12 {
            return None;
        }
        let theta = 4.0 * bulge.atan();
        let half = theta / 2.0;
        let (sin_half, cos_half) = half.sin_cos();
        if sin_half.abs() <= 1e-12 {
            return None;
        }
        // The same frame `push_bulge_points` uses: the signed radius carries the
        // bulge sign, `cos(half)` is positive for the stored `(-2π, 2π)` sweep.
        let signed_radius = chord / (2.0 * sin_half);
        let mid = [0.5 * (p0[0] + p1[0]), 0.5 * (p0[1] + p1[1])];
        let perp = [-dy / chord, dx / chord];
        let segment_center = [
            mid[0] + perp[0] * signed_radius * cos_half,
            mid[1] + perp[1] * signed_radius * cos_half,
        ];
        let segment_radius = signed_radius.abs();
        if !segment_radius.is_finite() || !segment_center.iter().all(|value| value.is_finite()) {
            return None;
        }
        match center {
            Some(existing) => {
                let tolerance = 1e-7 * segment_radius.max(1.0);
                if (existing[0] - segment_center[0]).abs() > tolerance
                    || (existing[1] - segment_center[1]).abs() > tolerance
                    || (radius - segment_radius).abs() > tolerance
                {
                    return None;
                }
            }
            None => {
                center = Some(segment_center);
                radius = segment_radius;
            }
        }
        total_sweep += theta;
    }
    let center = center?;
    if (total_sweep.abs() - std::f64::consts::TAU).abs() > 1e-9 {
        return None;
    }
    Some((center, radius))
}
