#![allow(unused_imports, unused_macros)]
use super::*;

/// The tolerance/ignore/option set of the AutoCAD 2026 OVERKILL dialog.
///
/// Autodesk does not publish the dialog's initial state, so these are the
/// **declared defaults** of this build:
///
/// | field | default | meaning |
/// | --- | --- | --- |
/// | `tolerance` | `0.0` | exact comparison (the documented "must match exactly") |
/// | `ignore_color` … `ignore_transparency` | `false` | compare the modelled properties |
/// | `ignore_thickness` / `ignore_plot_style` / `ignore_material` | `true` | not modelled; comparing them is refused |
/// | `optimize_segments` | `true` | run the polyline/cross-object segment passes |
/// | `ignore_polyline_segment_width` | `true` | width is not modelled (no-op either way) |
/// | `do_not_break_polylines` | `false` | segment optimisation may rewrite polylines |
/// | `combine_partial_overlap` / `combine_end_to_end` | `true` | both documented collinear combines |
/// | `maintain_associative` | `false` | named no-op (no association model) |
#[derive(Debug, Clone, PartialEq)]
pub struct OverkillSettings {
    /// Comparison precision in drawing units (and radians for angles). `0.0`
    /// means "must match exactly"; a negative/non-finite value is refused.
    pub tolerance: f64,
    /// Ignore the stored display colour when comparing.
    pub ignore_color: bool,
    /// Ignore the layer when comparing.
    pub ignore_layer: bool,
    /// Ignore the stored linetype name when comparing.
    pub ignore_linetype: bool,
    /// Ignore the entity's own linetype scale when comparing.
    pub ignore_linetype_scale: bool,
    /// Ignore the stored display lineweight when comparing.
    pub ignore_lineweight: bool,
    /// Ignore thickness. `false` is refused (`overkill.thickness_not_modelled`).
    pub ignore_thickness: bool,
    /// Ignore transparency when comparing.
    pub ignore_transparency: bool,
    /// Ignore plot style. `false` is refused (`overkill.plot_style_not_modelled`).
    pub ignore_plot_style: bool,
    /// Ignore material. `false` is refused (`overkill.material_not_modelled`).
    pub ignore_material: bool,
    /// `Optimize Segments Within Polylines`.
    pub optimize_segments: bool,
    /// The sub-option `Ignore Polyline Segment Width` (a reported no-op: the
    /// entity model stores no per-segment width).
    pub ignore_polyline_segment_width: bool,
    /// The sub-option `Do Not Break Polylines`: leave polyline objects unchanged.
    pub do_not_break_polylines: bool,
    /// `Combine Collinear Objects That Partially Overlap`.
    pub combine_partial_overlap: bool,
    /// `Combine Collinear Objects When Aligned End to End`.
    pub combine_end_to_end: bool,
    /// `Maintain Associative Objects` (named no-op: no association model).
    pub maintain_associative: bool,
}
impl Default for OverkillSettings {
    fn default() -> Self {
        OverkillSettings {
            tolerance: 0.0,
            ignore_color: false,
            ignore_layer: false,
            ignore_linetype: false,
            ignore_linetype_scale: false,
            ignore_lineweight: false,
            ignore_thickness: true,
            ignore_transparency: false,
            ignore_plot_style: true,
            ignore_material: true,
            optimize_segments: true,
            ignore_polyline_segment_width: true,
            do_not_break_polylines: false,
            combine_partial_overlap: true,
            combine_end_to_end: true,
            maintain_associative: false,
        }
    }
}
/// The result of one collinear LINE combine attempt.
pub(crate) enum Collinear {
    /// The intervals overlap over a positive length (containment included).
    Partial(SemanticGeometry),
    /// The intervals meet at one endpoint (within the tolerance).
    EndToEnd(SemanticGeometry),
}
/// Combine two collinear LINEs into their union.
///
/// `keeper` is the lower-draw-order LINE. Both other endpoints must lie within
/// `tol` of the keeper's infinite line; a gap larger than `tol` is not a combine.
pub(crate) fn collinear_merge(
    keeper: &SemanticGeometry,
    other: &SemanticGeometry,
    tol: f64,
) -> Option<Collinear> {
    let (
        SemanticGeometry::Line { start: k0, end: k1 },
        SemanticGeometry::Line { start: o0, end: o1 },
    ) = (keeper, other)
    else {
        return None;
    };
    let direction = vsub(*k1, *k0);
    let length = vnorm(direction);
    if length <= tol || !length.is_finite() {
        return None;
    }
    let unit = vscale(direction, 1.0 / length);
    // Perpendicular distance from the keeper's infinite line.
    let distance = |p: Point3| {
        let offset = vsub(p, *k0);
        let along = vdot(offset, unit);
        vnorm(vsub(offset, vscale(unit, along)))
    };
    if distance(*o0) > tol || distance(*o1) > tol {
        return None;
    }
    let along = |p: Point3| vdot(vsub(p, *k0), unit);
    let (k_min, k_max) = (0.0f64, length);
    let (o_a, o_b) = (along(*o0), along(*o1));
    let (o_min, o_max) = if o_a <= o_b { (o_a, o_b) } else { (o_b, o_a) };
    let overlap = k_max.min(o_max) - k_min.max(o_min);
    if overlap < -tol {
        return None;
    }
    let union_min = k_min.min(o_min);
    let union_max = k_max.max(o_max);
    if union_max - union_min <= tol {
        return None;
    }
    let extreme = |target: f64, prefer: Point3| {
        let mut best = prefer;
        let mut best_gap = (along(prefer) - target).abs();
        for candidate in [*o0, *o1] {
            let gap = (along(candidate) - target).abs();
            if gap < best_gap {
                best = candidate;
                best_gap = gap;
            }
        }
        best
    };
    // Prefer the keeper's own endpoint when it is already at the extreme.
    let start = extreme(union_min, if along(*k0) <= along(*k1) { *k0 } else { *k1 });
    let end = extreme(union_max, if along(*k0) <= along(*k1) { *k1 } else { *k0 });
    let union = SemanticGeometry::Line { start, end };
    if overlap.abs() <= tol {
        Some(Collinear::EndToEnd(union))
    } else {
        Some(Collinear::Partial(union))
    }
}
/// One segment of a polyline as a comparable standalone geometry.
pub(crate) fn polyline_segments(
    points: &[Point3],
    bulges: &[f64],
    closed: bool,
) -> Option<Vec<SemanticGeometry>> {
    let n = points.len();
    if n < 2 {
        return Some(Vec::new());
    }
    let segments = if closed { n } else { n - 1 };
    // A non-empty bulge array must be either one entry per vertex or one per
    // segment. Anything else has no interpretation this build can trust.
    if !bulges.is_empty() && bulges.len() != n && bulges.len() != segments {
        return None;
    }
    let mut out = Vec::with_capacity(segments);
    for i in 0..segments {
        let a = points[i];
        let b = points[(i + 1) % n];
        let bulge = bulges.get(i).copied().unwrap_or(0.0);
        if bulge.abs() <= f64::EPSILON {
            out.push(SemanticGeometry::Line { start: a, end: b });
            continue;
        }
        // A bulged segment is an in-plane arc. The polyline stores no plane
        // normal; +Z is the documented 2D assumption and a segment whose
        // endpoints differ in Z is skipped rather than guessed.
        if !within(a.z, b.z, 1e-9) {
            continue;
        }
        let normal = Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        };
        if let Some(arc) = cad_geometry::bulge_arc_geometry(a, b, bulge, normal) {
            out.push(arc);
        }
    }
    Some(out)
}
/// The outcome of the polyline segment optimiser.
pub(crate) enum PolylineOptimization {
    /// Nothing removable (or fewer than two vertices).
    Unchanged,
    /// The rewritten points and bulges.
    Changed(Vec<Point3>, Vec<f64>),
    /// The bulge array is neither empty nor one entry per vertex, so this build
    /// has no storage-layout interpretation it can trust.
    UnsupportedLayout,
}
/// Remove zero-length and immediately repeated (out-and-back) straight segments
/// from one polyline.
///
/// Only the **per-vertex** bulge layout (`bulges.len() == points.len()`, the
/// layout every shipped constructor writes) and the empty array are rewritten.
/// A per-segment array (`points.len() - 1`) is reported as
/// [`PolylineOptimization::UnsupportedLayout`] instead of guessing which entry
/// belongs to which segment after a vertex is dropped.
pub(crate) fn optimize_polyline(
    points: &[Point3],
    bulges: &[f64],
    closed: bool,
    tol: f64,
) -> PolylineOptimization {
    let n = points.len();
    if n < 2 {
        return PolylineOptimization::Unchanged;
    }
    let per_vertex = !bulges.is_empty() && bulges.len() == n;
    if !bulges.is_empty() && !per_vertex {
        return PolylineOptimization::UnsupportedLayout;
    }
    let mut pts = points.to_vec();
    let mut bul = bulges.to_vec();
    let mut changed = false;

    // Remove point `j` (already proven to be a duplicate of a neighbour) and, in
    // the per-vertex layout, its bulge entry.
    let remove = |pts: &mut Vec<Point3>, bul: &mut Vec<f64>, j: usize| {
        if per_vertex && j < bul.len() {
            bul.remove(j);
        }
        pts.remove(j);
    };

    // The absolute bulge of segment `i` in the **working** array (indices shift
    // as vertices are dropped).
    let bulge_at = |bul: &[f64], i: usize| bul.get(i).copied().unwrap_or(0.0).abs();

    loop {
        let mut removed = false;
        let n = pts.len();
        if n < 2 {
            break;
        }
        let segments = if closed { n } else { n - 1 };
        // Adjacent duplicate points: a zero-length segment (including the closing
        // segment of a closed ring, where point n-1 duplicates point 0).
        for i in 0..segments {
            let a = pts[i];
            let b = pts[(i + 1) % n];
            if points_equal(a, b, tol) && bulge_at(&bul, i) <= tol {
                let victim = if i + 1 == n { n - 1 } else { i + 1 };
                remove(&mut pts, &mut bul, victim);
                changed = true;
                removed = true;
                break;
            }
        }
        if removed {
            continue;
        }
        // Out-and-back: p[i] and p[i+2] coincide, so the two straight segments
        // cover the same chord twice. Only for an open polyline: removing both
        // interior vertices is well defined there.
        if !closed && n >= 3 {
            for i in 0..n - 2 {
                if points_equal(pts[i], pts[i + 2], tol)
                    && bulge_at(&bul, i) <= tol
                    && bulge_at(&bul, i + 1) <= tol
                {
                    remove(&mut pts, &mut bul, i + 2);
                    remove(&mut pts, &mut bul, i + 1);
                    changed = true;
                    removed = true;
                    break;
                }
            }
        }
        if !removed {
            break;
        }
    }
    if changed {
        PolylineOptimization::Changed(pts, bul)
    } else {
        PolylineOptimization::Unchanged
    }
}
/// One entity as the plan sees it: the stored row, its working (possibly merged)
/// form and its fate.
pub(crate) struct Candidate {
    pub(crate) before: DbEntity,
    pub(crate) working: DbEntity,
    pub(crate) deleted: bool,
    pub(crate) updated: bool,
}
