#![allow(unused_imports, unused_macros)]
use super::*;

/// Whether two segments cross or touch, within `tolerance`.
///
/// Collinear overlap and endpoint touching count as a crossing: a boundary that
/// merely grazes itself is not a simple polygon, and a subject edge that grazes
/// a clip edge is not safely classifiable as "inside" for a split decision.
pub(crate) fn properly_crosses(
    a1: [f64; 2],
    a2: [f64; 2],
    b1: [f64; 2],
    b2: [f64; 2],
    tolerance: f64,
) -> bool {
    let limit = tolerance
        * (a2[0] - a1[0])
            .abs()
            .max((a2[1] - a1[1]).abs())
            .max((b2[0] - b1[0]).abs())
            .max((b2[1] - b1[1]).abs())
            .max(1.0);
    let d1 = turn(b1, b2, a1);
    let d2 = turn(b1, b2, a2);
    let d3 = turn(a1, a2, b1);
    let d4 = turn(a1, a2, b2);
    let opposite = |first: f64, second: f64| {
        first.abs() > limit && second.abs() > limit && first.signum() != second.signum()
    };
    if opposite(d1, d2) && opposite(d3, d4) {
        return true;
    }
    point_on_segment(a1, b1, b2, tolerance)
        || point_on_segment(a2, b1, b2, tolerance)
        || point_on_segment(b1, a1, a2, tolerance)
        || point_on_segment(b2, a1, a2, tolerance)
}
/// Whether `point` is inside the triangle `a`,`b`,`c` (either winding), boundary
/// included.
pub(crate) fn point_in_triangle(point: [f64; 2], a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> bool {
    let area = turn(a, b, c);
    if area == 0.0 {
        return false;
    }
    let sign = if area > 0.0 { 1.0 } else { -1.0 };
    sign * turn(a, b, point) >= 0.0
        && sign * turn(b, c, point) >= 0.0
        && sign * turn(c, a, point) >= 0.0
}
/// Ear-clip a counter-clockwise simple polygon into triangles.
///
/// A validated simple polygon always has an ear, so the loop terminates. The
/// last-resort branch exists only so a numerically degenerate input can never
/// hang the layout build: it drops the flattest vertex, which loses no area for
/// a truly collinear vertex and degrades a near-degenerate one by that sliver.
pub(crate) fn triangulate(boundary: &[[f64; 2]]) -> Vec<[[f64; 2]; 3]> {
    let n = boundary.len();
    if n < 3 {
        return Vec::new();
    }
    if n == 3 {
        return vec![[boundary[0], boundary[1], boundary[2]]];
    }
    let mut indices: Vec<usize> = (0..n).collect();
    let mut triangles = Vec::with_capacity(n - 2);
    while indices.len() > 3 {
        let count = indices.len();
        let mut ear = None;
        for k in 0..count {
            let (previous, current, next) = (
                indices[(k + count - 1) % count],
                indices[k],
                indices[(k + 1) % count],
            );
            let (a, b, c) = (boundary[previous], boundary[current], boundary[next]);
            if turn(a, b, c) <= 0.0 {
                continue;
            }
            let blocked = indices.iter().any(|index| {
                *index != previous
                    && *index != current
                    && *index != next
                    && point_in_triangle(boundary[*index], a, b, c)
            });
            if blocked {
                continue;
            }
            ear = Some((k, [a, b, c]));
            break;
        }
        let Some((k, triangle)) = ear else {
            // No ear found: numerically stuck. Drop the flattest vertex so the
            // loop always makes progress.
            let flattest = (0..count)
                .min_by(|left, right| {
                    let flatten = |k: usize| {
                        let (previous, current, next) = (
                            indices[(k + count - 1) % count],
                            indices[k],
                            indices[(k + 1) % count],
                        );
                        turn(boundary[previous], boundary[current], boundary[next]).abs()
                    };
                    flatten(*left)
                        .partial_cmp(&flatten(*right))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .unwrap_or(0);
            indices.remove(flattest);
            continue;
        };
        triangles.push(triangle);
        indices.remove(k);
    }
    triangles.push([
        boundary[indices[0]],
        boundary[indices[1]],
        boundary[indices[2]],
    ]);
    triangles
}
/// The axis-aligned rectangle a validated ring is, if it is exactly one.
///
/// A simple four-vertex ring that uses all four corners of its own envelope can
/// only be that rectangle (any other ordering either leaves a corner unused or
/// crosses itself, and a crossing ring never reaches this function). The test is
/// therefore structural, not a comparison against an assumed corner order.
pub(crate) fn rect_of_boundary(boundary: &[[f64; 2]]) -> Option<([f64; 2], [f64; 2])> {
    if boundary.len() != 4 {
        return None;
    }
    let (min, max) = envelope(boundary);
    let width = max[0] - min[0];
    let height = max[1] - min[1];
    if width <= 0.0 || height <= 0.0 {
        return None;
    }
    let tolerance = RELATIVE_TOLERANCE * width.max(height);
    let mut seen = [false; 4];
    for point in boundary {
        let x = if (point[0] - min[0]).abs() <= tolerance {
            0
        } else if (point[0] - max[0]).abs() <= tolerance {
            1
        } else {
            return None;
        };
        let y = if (point[1] - min[1]).abs() <= tolerance {
            0
        } else if (point[1] - max[1]).abs() <= tolerance {
            1
        } else {
            return None;
        };
        let corner = x * 2 + y;
        if seen[corner] {
            return None;
        }
        seen[corner] = true;
    }
    seen.iter().all(|used| *used).then_some((min, max))
}
/// The world-space region a block reference's `XCLIP` boundary keeps.
///
/// The region is **one or more simple polygons** whose union is exactly what the
/// stored boundary maps to:
///
/// * a boundary that maps to an axis-aligned world-XY rectangle is stored as a
///   single rectangle piece, so the dedicated half-plane clippers
///   (`super::super::clip`) run and the output is byte-for-byte the pre-polygon
///   behaviour;
/// * anything else — a concave polygon, a **rotated or sheared rectangle** — is
///   the ring its own points span, never its axis-aligned envelope;
/// * more than one piece appears only when a nested reference's boundary is
///   intersected with its parent's (`rect ∩ concave ring` can leave two
///   disjoint lobes). The pieces are disjoint and their union is the exact
///   intersection, so a primitive is clipped piece by piece and the union of the
///   results is `primitive ∩ clip`.
///
/// Every clipper that produces geometry goes through [`Self::pieces`] and the
/// shared dispatchers in [`super::super::clip_polygon`] — there is no second clipper.
/// [`Self::contains`] is only the point-classification view of the same region
/// (tests and reports use it; the clippers never need it).
#[derive(Debug, Clone, PartialEq)]
pub struct WorldRectBoundary {
    pieces: Vec<PaperClip>,
}
impl WorldRectBoundary {
    /// The region that is exactly the axis-aligned rectangle `[min, max]`.
    ///
    /// `min`/`max` must already be ordered and non-degenerate; the provider's
    /// axis-aligned oracle ([`crate::provider::block_clip_rect`]) guarantees both.
    pub fn rect(min: [f64; 2], max: [f64; 2]) -> Self {
        WorldRectBoundary {
            pieces: vec![PaperClip::rect(min, max)],
        }
    }

    /// Validate and wrap a world-XY ring (any winding) as the kept region.
    ///
    /// The ring is validated by [`validate_simple_polygon`], so `<3` points, a
    /// repeated vertex, zero area or a self-intersection is refused by name while
    /// the caller's geometry stays unclipped. An axis-aligned rectangle is
    /// recognized here and keeps the half-plane clippers.
    pub fn ring(points: &[[f64; 2]]) -> Result<Self, ViewportUnsupported> {
        let boundary = validate_simple_polygon(points)?;
        Ok(WorldRectBoundary {
            pieces: vec![PaperClip::from_validated_boundary(boundary)],
        })
    }

    /// The disjoint simple polygons whose union is the region.
    pub fn pieces(&self) -> &[PaperClip] {
        &self.pieces
    }

    /// The rectangle this region is, when it is exactly one.
    pub fn as_rect(&self) -> Option<([f64; 2], [f64; 2])> {
        match self.pieces.as_slice() {
            [only] => only.as_rect(),
            _ => None,
        }
    }

    /// Whether `point` is inside the region (boundary inclusive).
    pub fn contains(&self, point: [f64; 2]) -> bool {
        self.pieces.iter().any(|piece| piece.contains(point))
    }

    /// Whether every point lies inside the region (boundary inclusive).
    ///
    /// This is the "nothing can be cut" fast path for a primitive wholly inside
    /// the region: every mesh vertex and stored edge endpoint is tested against
    /// the union of the region's pieces. Any point outside keeps the exact
    /// clipper path.
    pub fn holds_all_points<'a>(&self, points: impl IntoIterator<Item = &'a Point3>) -> bool {
        points.into_iter().all(|p| self.contains([p.x, p.y]))
    }

    /// The exact intersection of two regions, or `None` when they are disjoint.
    ///
    /// Rectangle ∩ rectangle is computed as a rectangle (so a nested pair of
    /// rectangular clips stays on the byte-identical half-plane path);
    /// everything else is the existing filled-polygon clipper
    /// ([`super::super::clip_polygon::clip_filled_polygon`]) applied to one ring at a
    /// time, whose convex pieces are the exact intersection. A
    /// rectangle ∩ polygon pair is therefore refined into its real pieces rather
    /// than being widened to the rectangle or dropped.
    pub fn intersect(&self, other: &WorldRectBoundary) -> Option<WorldRectBoundary> {
        let mut pieces = Vec::new();
        for left in &self.pieces {
            for right in &other.pieces {
                pieces.extend(intersect_pieces(left, right));
            }
        }
        if pieces.is_empty() {
            None
        } else {
            Some(WorldRectBoundary { pieces })
        }
    }
}
/// One piece ∩ one piece, as disjoint simple polygon pieces.
pub(crate) fn intersect_pieces(left: &PaperClip, right: &PaperClip) -> Vec<PaperClip> {
    if let (Some((left_min, left_max)), Some((right_min, right_max))) =
        (left.as_rect(), right.as_rect())
    {
        let min = [left_min[0].max(right_min[0]), left_min[1].max(right_min[1])];
        let max = [left_max[0].min(right_max[0]), left_max[1].min(right_max[1])];
        if max[0] <= min[0] || max[1] <= min[1] {
            return Vec::new();
        }
        return vec![PaperClip::rect(min, max)];
    }
    super::super::clip_polygon::clip_filled_polygon(left.boundary(), right)
        .into_iter()
        .filter(|piece| piece.len() >= 3 && signed_area(piece) != 0.0)
        .map(PaperClip::from_validated_boundary)
        .collect()
}
