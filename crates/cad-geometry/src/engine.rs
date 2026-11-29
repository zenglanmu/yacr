//! engine module.

use super::*;

mod transform_ops;
/// Curve and geometry operations over [`SemanticGeometry`].
pub trait GeometryEngine {
    fn transform(
        &self,
        geometry: &SemanticGeometry,
        transform: &Transform3,
    ) -> CadResult<SemanticGeometry>;
    fn bounds(&self, geometry: &SemanticGeometry) -> CadResult<Bounds3>;
    fn tessellate_curve(
        &self,
        geometry: &SemanticGeometry,
        tolerance: &TolerancePolicy,
    ) -> CadResult<Vec<Point3>>;
    fn intersect_local(
        &self,
        a: &SemanticGeometry,
        b: &SemanticGeometry,
        tolerance: &TolerancePolicy,
    ) -> CadResult<Vec<Point3>>;
    fn ray_plane(
        &self,
        ray: &Ray3,
        plane: &WorkPlane,
        tolerance: &TolerancePolicy,
    ) -> CadResult<Option<Point3>>;
}

/// Parameters controlling curve discretisation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TessellationParams {
    /// Maximum allowed chord deviation in world units.
    pub tolerance: f64,
    pub max_segments: usize,
    pub min_segments: usize,
}

impl Default for TessellationParams {
    fn default() -> Self {
        TessellationParams {
            tolerance: 0.01,
            max_segments: 4096,
            min_segments: 8,
        }
    }
}

impl TessellationParams {
    /// Derive from the tolerance policy and the current zoom.
    ///
    /// The policy's `display_pixels` is a screen-space budget; `world_per_px`
    /// converts it to the world-space chord error used here.
    pub fn from_policy(policy: &TolerancePolicy, world_per_px: f64) -> Self {
        let tol = (policy.display_pixels * world_per_px).max(1e-12);
        TessellationParams {
            tolerance: tol,
            ..Self::default()
        }
    }
}

// ---------------------------------------------------------------------------
// Bounded sampling for the *approximate* intersection fallback.
//
// Only pairs without an analytic solution reach this code (a bulge polyline is
// not a conic primitive). The two operands are flattened and tested pairwise,
// so the cost is `O(n*m)` and both `n` and `m` must be tied to the geometry
// rather than to an absolute tolerance.
// ---------------------------------------------------------------------------

/// Chord error of the fallback, as a fraction of the operand's own local
/// extent (see [`fallback_scale`]).
///
/// 1e-4 keeps every sampled chord within 0.01% of the entity's overall size:
/// well below the interaction/measurement resolution for snapping, while the
/// sample count becomes scale-free (a full circle needs ~157 segments at any
/// radius instead of always saturating the cap). The final acceptance test
/// still uses `tolerance.computation_world`; only the candidate search is
/// coarsened.
pub(crate) const FALLBACK_CHORD_FRACTION: f64 = 1e-4;

/// Hard cap on the number of tessellated segments per operand in the fallback.
///
/// The pair loop is `O(n*m)`, so this cap is what makes the cost predictable:
/// at most `256 * 256 = 65_536` segment tests per pair regardless of drawing
/// scale, arc count or spline wiggliness. A full circle or ellipse at
/// [`FALLBACK_CHORD_FRACTION`] needs ~157 segments, so ordinary curves are not
/// clipped; only pathological multi-arc polylines or very wiggly splines are
/// uniformly decimated (see [`bound_fallback_samples`]) and are already
/// approximate by construction.
pub(crate) const FALLBACK_MAX_SEGMENTS: usize = 256;

/// Tessellation parameters for one operand of the approximate fallback.
///
/// The chord is `(extent * FALLBACK_CHORD_FRACTION).max(computation_world)`,
/// where `extent` is the geometry's own local extent ([`fallback_scale`]). It
/// therefore follows the entity, not the drawing units or the view: scaling a
/// probe by 1e3 does not change its sample count.
pub(crate) fn fallback_tessellation_params(
    geometry: &SemanticGeometry,
    tolerance: &TolerancePolicy,
) -> TessellationParams {
    let extent = fallback_scale(geometry);
    let chord = (extent * FALLBACK_CHORD_FRACTION).max(tolerance.computation_world.max(1e-12));
    TessellationParams {
        tolerance: chord,
        max_segments: FALLBACK_MAX_SEGMENTS,
        min_segments: 4,
    }
}

/// A cheap local world-scale estimate for the fallback chord.
///
/// This deliberately does **not** call `GeometryEngine::bounds`: bounds
/// tessellates, and doing that per pair on the per-pointer-move path would
/// reintroduce the very cost this fallback is bounded against (a multi-arc
/// polyline would be flattened at up to 256 samples per arc). The estimate is
/// taken from vertices, radii and control points instead, so it is `O(n)` in
/// the entity's own description and needs no allocation of samples.
///
/// Over-estimating the scale is safe: it only *coarsens* the chord and the
/// fallback is approximate by construction.
pub(crate) fn fallback_scale(geometry: &SemanticGeometry) -> f64 {
    use SemanticGeometry as G;
    match geometry {
        G::Line { start, end } => distance(*start, *end),
        G::Polyline { points, bulges, .. } => {
            if points.is_empty() {
                return 0.0;
            }
            let mut sagitta = 0.0f64;
            for (i, a) in points.iter().enumerate() {
                let b = points[(i + 1) % points.len()];
                let chord = distance(*a, b);
                sagitta = sagitta.max(bulges.get(i).copied().unwrap_or(0.0).abs() * 0.5 * chord);
            }
            // An arc's apex can lie outside the vertex box; add the largest
            // sagitta on both sides as a cheap upper bound.
            bbox_extent(points) + 2.0 * sagitta
        }
        G::Circle { radius, .. } | G::Arc { radius, .. } => 2.0 * radius.abs(),
        G::Ellipse { major_axis, .. } => 2.0 * length(*major_axis),
        G::Spline { control_points, .. } => bbox_extent(control_points),
        G::Mask { boundary, .. } => bbox_extent(boundary),
        G::Compound(children) => children.iter().map(fallback_scale).fold(0.0f64, f64::max),
        // A dimension's fallback extent is the largest of its display children,
        // exactly like a compound (ADR 0017 A.8).
        G::Dimension(dimension) => dimension
            .display()
            .iter()
            .map(fallback_scale)
            .fold(0.0f64, f64::max),
        // A hatch is the same shape (ADR 0018 E): before P6a-1 it was a
        // `Compound`, so the fallback extent was the children's maximum. The
        // boundary polylines still carry the hatch's size (the fill mesh does
        // not tessellate, and the pattern polylines stay inside the boundary),
        // so keeping the arm preserves the pre-P6a sampling scale instead of
        // silently falling through to 0.0.
        G::Hatch(hatch) => hatch
            .display()
            .iter()
            .map(fallback_scale)
            .fold(0.0f64, f64::max),
        // A multileader is the same shape (ADR 0019 decision G): before P7b-1 it
        // was a `Compound`, so the fallback extent was the children's maximum.
        G::MultiLeader(multileader) => multileader
            .display()
            .iter()
            .map(fallback_scale)
            .fold(0.0f64, f64::max),
        // A table is the same shape: its display (grid lines and cell text)
        // carries its extent, so the fallback keeps the pre-table-entity scale.
        G::Table(table) => table
            .display()
            .iter()
            .map(fallback_scale)
            .fold(0.0f64, f64::max),
        // Point/Text have no closed extent, and Mesh/Insert/Opaque/Shape/Image
        // do not tessellate to a polyline here (see `tessellate_geometry`), so
        // the fallback yields nothing for them anyway.
        _ => 0.0,
    }
}

/// Diagonal of the axis-aligned box spanned by `points` (0.0 when empty).
fn bbox_extent(points: &[Point3]) -> f64 {
    let mut acc = BoundsAccumulator::new();
    for p in points {
        acc.add_point(*p);
    }
    acc.finish()
        .map(|b| length(sub(b.max, b.min)))
        .unwrap_or(0.0)
}

/// Truncate a tessellation to the fallback's per-operand point budget.
///
/// A single arc or curve is already capped by `TessellationParams::max_segments`,
/// but a polyline made of many bulged segments can exceed it in total. In that
/// case the samples are uniformly decimated (first/last vertices kept). This is
/// deliberately a *bound*, not a refinement: the fallback is approximate, and a
/// pair whose operands are this dense is outside the precision it promises.
pub(crate) fn bound_fallback_samples(points: Vec<Point3>) -> Vec<Point3> {
    let max_points = FALLBACK_MAX_SEGMENTS + 1;
    if points.len() <= max_points || max_points < 2 {
        return points;
    }
    let stride = (points.len() - 1).div_ceil(max_points - 1);
    let last = match points.last() {
        Some(p) => *p,
        None => return points,
    };
    let mut out = Vec::with_capacity(max_points);
    let mut i = 0;
    while i < points.len() {
        out.push(points[i]);
        i += stride;
    }
    if out.last() != Some(&last) {
        if out.len() == max_points {
            out.pop();
        }
        out.push(last);
    }
    out
}

/// The production geometry engine.
#[derive(Debug, Default, Clone, Copy)]
pub struct DefaultGeometryEngine;

impl GeometryEngine for DefaultGeometryEngine {
    fn transform(
        &self,
        geometry: &SemanticGeometry,
        t: &Transform3,
    ) -> CadResult<SemanticGeometry> {
        transform_ops::transform_geometry(self, geometry, t)
    }

    fn bounds(&self, geometry: &SemanticGeometry) -> CadResult<Bounds3> {
        let mut acc = BoundsAccumulator::new();
        acc.add_geometry(geometry);
        acc.finish().ok_or(CadError::InvalidInput(
            "geometry has no finite extent".to_string(),
        ))
    }

    fn tessellate_curve(
        &self,
        geometry: &SemanticGeometry,
        tolerance: &TolerancePolicy,
    ) -> CadResult<Vec<Point3>> {
        // Discretisation is presentation only: the chord tolerance is derived
        // from the world-space computation tolerance, never from the display
        // pixel budget, so a change of display LOD cannot change measurement or
        // snapping semantics (audit B23). Callers that want screen-relative
        // density use `TessellationParams::from_policy` with a zoom factor.
        let params = TessellationParams {
            tolerance: tolerance.computation_world.max(1e-12),
            ..Default::default()
        };
        Ok(tessellate_geometry(geometry, params))
    }

    fn intersect_local(
        &self,
        a: &SemanticGeometry,
        b: &SemanticGeometry,
        tolerance: &TolerancePolicy,
    ) -> CadResult<Vec<Point3>> {
        // The intersection is a measured point, so its tolerance must come from
        // the world-space predicate policy, not the display LOD (audit B23).
        let tol = tolerance.computation_world.max(1e-12);
        // For two conic primitives solve on the analytic curve first; this is
        // independent of any sampling and therefore of the display budget
        // (audit B23/F06).
        if let (Some(ca), Some(cb)) = (conic_of(a), conic_of(b)) {
            if let Some(mut hits) = analytic_intersections(&ca, &cb, tol) {
                let dedup = tolerance.topology_world.max(1e-12);
                let mut unique: Vec<Point3> = Vec::with_capacity(hits.len());
                for p in hits.drain(..) {
                    push_unique(&mut unique, p, dedup);
                }
                return Ok(unique);
            }
        }
        // Everything else (a bulge polyline is not one conic, for example) is
        // **approximate**: the two entities are flattened and the crossing is
        // found between sampled segments. The result is only as accurate as the
        // chord below, and it is a candidate point, not an analytic solution.
        //
        // The sampling must stay scale-relative and bounded. An absolute chord
        // (this used to be a fixed 1e-9) is finer than any display or
        // measurement need, always saturates the segment cap at any drawing
        // scale, and makes the `O(n*m)` pair test quadratic in the cap: the
        // circle x bulge-polyline probe measured ~210 ms per pair in release
        // before this change (tests/intersection_fallback_cost.rs).
        let pa = bound_fallback_samples(tessellate_geometry(
            a,
            fallback_tessellation_params(a, tolerance),
        ));
        let pb = bound_fallback_samples(tessellate_geometry(
            b,
            fallback_tessellation_params(b, tolerance),
        ));
        let mut out = Vec::new();
        for i in 0..pa.len().saturating_sub(1) {
            for j in 0..pb.len().saturating_sub(1) {
                if let Some(p) = segment_segment_intersection_3d(
                    pa[i],
                    pa[i + 1],
                    pb[j],
                    pb[j + 1],
                    tolerance.computation_world,
                ) {
                    if !out
                        .iter()
                        .any(|q: &Point3| distance(*q, p) < tolerance.topology_world.max(1e-9))
                    {
                        out.push(p);
                    }
                }
            }
        }
        Ok(out)
    }

    fn ray_plane(
        &self,
        ray: &Ray3,
        plane: &WorkPlane,
        tolerance: &TolerancePolicy,
    ) -> CadResult<Option<Point3>> {
        if !is_finite(plane.origin) || !is_finite(plane.u) || !is_finite(plane.v) {
            return Err(CadError::InvalidInput(
                "work plane has non-finite values".to_string(),
            ));
        }
        if !is_finite(ray.origin) || !is_finite(ray.direction) {
            return Err(CadError::InvalidInput(
                "ray has non-finite values".to_string(),
            ));
        }
        let normal = cross(plane.u, plane.v);
        let nlen = length(normal);
        if nlen < tolerance.computation_world.max(1e-12) {
            return Err(CadError::InvalidInput(
                "work plane basis is degenerate".to_string(),
            ));
        }
        let normal = scale(normal, 1.0 / nlen);
        // The ray only reaches behind the origin at t < 0; the direction's
        // magnitude is irrelevant, so judge (and parametrise) against the unit
        // direction (audit B24/B23).
        let dir_len = length(ray.direction);
        if dir_len < tolerance.computation_world.max(1e-12) {
            return Err(CadError::InvalidInput(
                "ray direction is degenerate".to_string(),
            ));
        }
        let dir = scale(ray.direction, 1.0 / dir_len);
        let denom = dot(dir, normal);
        if denom.abs() < tolerance.computation_world.max(1e-12) {
            return Ok(None);
        }
        let t = dot(sub(plane.origin, ray.origin), normal) / denom;
        if !t.is_finite() || t < 0.0 {
            return Ok(None);
        }
        Ok(Some(add(ray.origin, scale(dir, t))))
    }
}

impl DefaultGeometryEngine {
    /// Transform a bulge polyline through a non-uniform affine as an explicit
    /// compound of its exact line and elliptical-arc segments.
    ///
    /// Dropping the bulges would silently straighten the arcs, so each arc is
    /// reconstructed as a circular arc in the source plane and mapped through
    /// the general conic path (audit B23).
    fn transform_polyline_affine(
        &self,
        points: &[Point3],
        bulges: &[f64],
        closed: bool,
        t: &Transform3,
    ) -> CadResult<SemanticGeometry> {
        if points.is_empty() {
            return Ok(SemanticGeometry::Polyline {
                points: Vec::new(),
                bulges: Vec::new(),
                closed,
                width: 0.0,
            });
        }
        let plane_normal = polyline_plane_normal(points);
        let count = points.len();
        let last = if closed {
            count
        } else {
            count.saturating_sub(1)
        };
        let mut children = Vec::with_capacity(last);
        for i in 0..last {
            let a = points[i];
            let b = points[(i + 1) % count];
            let bulge = bulges.get(i).copied().unwrap_or(0.0);
            let segment = if bulge.abs() <= 1e-12 {
                SemanticGeometry::Line { start: a, end: b }
            } else {
                bulge_arc_geometry(a, b, bulge, plane_normal)
                    .unwrap_or(SemanticGeometry::Line { start: a, end: b })
            };
            children.push(self.transform(&segment, t)?);
        }
        Ok(SemanticGeometry::Compound(children))
    }
}
