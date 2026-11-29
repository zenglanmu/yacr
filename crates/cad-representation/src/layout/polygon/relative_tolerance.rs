#![allow(unused_imports, unused_macros)]
use super::*;

/// Relative tolerance for every boundary test in this module; it is scaled by
/// the polygon's own extent so a millimetre clip and a metre clip behave alike.
pub(crate) const RELATIVE_TOLERANCE: f64 = 1e-9;
/// One validated, simple paper-space clip boundary.
///
/// `boundary` is counter-clockwise, does not repeat its first vertex, and has at
/// least three vertices. `min`/`max` are its axis-aligned envelope: a cheap
/// rejection box that also lets a rectangular clip keep its exact old path.
#[derive(Debug, Clone, PartialEq)]
pub struct PaperClip {
    boundary: Vec<[f64; 2]>,
    min: [f64; 2],
    max: [f64; 2],
    /// `Some` only when the boundary is exactly an axis-aligned rectangle.
    rect: Option<([f64; 2], [f64; 2])>,
    /// Whether every turn is a left turn (collinear vertices allowed).
    convex: bool,
}
impl PaperClip {
    /// Wrap an already-validated counter-clockwise boundary.
    ///
    /// `rect` must be `Some` when (and only when) the boundary is exactly the
    /// four corners of that axis-aligned rectangle.
    pub(crate) fn new(boundary: Vec<[f64; 2]>, rect: Option<([f64; 2], [f64; 2])>) -> Self {
        let (min, max) = envelope(&boundary);
        let convex = is_convex(&boundary);
        PaperClip {
            boundary,
            min,
            max,
            rect,
            convex,
        }
    }

    /// The clip that is exactly the axis-aligned rectangle `[min, max]`.
    pub fn rect(min: [f64; 2], max: [f64; 2]) -> Self {
        let boundary = vec![
            [min[0], min[1]],
            [max[0], min[1]],
            [max[0], max[1]],
            [min[0], max[1]],
        ];
        PaperClip {
            boundary,
            min,
            max,
            rect: Some((min, max)),
            convex: true,
        }
    }

    /// The boundary vertices, counter-clockwise, without a repeated close.
    pub fn boundary(&self) -> &[[f64; 2]] {
        &self.boundary
    }

    /// The axis-aligned envelope as `(min, max)`.
    pub fn bounds(&self) -> ([f64; 2], [f64; 2]) {
        (self.min, self.max)
    }

    /// The envelope centre, used as the viewport's paper centre.
    pub fn center(&self) -> [f64; 2] {
        [
            (self.min[0] + self.max[0]) * 0.5,
            (self.min[1] + self.max[1]) * 0.5,
        ]
    }

    /// The envelope half-extent, used as the viewport's paper half-extent.
    pub fn half(&self) -> [f64; 2] {
        [
            (self.max[0] - self.min[0]) * 0.5,
            (self.max[1] - self.min[1]) * 0.5,
        ]
    }

    /// The rectangle this clip is, if it is exactly an axis-aligned rectangle.
    pub fn as_rect(&self) -> Option<([f64; 2], [f64; 2])> {
        self.rect
    }

    /// Whether every turn is convex, so a half-plane clipper is exact for it.
    pub fn is_convex(&self) -> bool {
        self.convex
    }

    /// Whether `point` is inside the clip.
    ///
    /// A rectangular clip keeps the inclusive half-open-free test the
    /// half-plane clippers use (`min <= p <= max`), so both paths agree on the
    /// boundary. A general polygon uses the even-odd crossing rule and counts a
    /// point lying exactly **on** the boundary as inside: the viewport edge
    /// belongs to the visible region.
    pub fn contains(&self, point: [f64; 2]) -> bool {
        if let Some((min, max)) = self.rect {
            return point[0] >= min[0]
                && point[0] <= max[0]
                && point[1] >= min[1]
                && point[1] <= max[1];
        }
        if point[0] < self.min[0]
            || point[0] > self.max[0]
            || point[1] < self.min[1]
            || point[1] > self.max[1]
        {
            return false;
        }
        let n = self.boundary.len();
        let mut inside = false;
        for index in 0..n {
            let a = self.boundary[index];
            let b = self.boundary[(index + 1) % n];
            if point_on_segment(point, a, b, self.tolerance()) {
                return true;
            }
            if (a[1] > point[1]) != (b[1] > point[1]) {
                let t = (point[1] - a[1]) / (b[1] - a[1]);
                if a[0] + (b[0] - a[0]) * t > point[0] {
                    inside = !inside;
                }
            }
        }
        inside
    }

    /// Whether every point lies inside this clip (boundary inclusive).
    ///
    /// Used as the "nothing to cut" fast path for a primitive wholly inside the
    /// region. Point containment is exact for a rectangle and for a convex
    /// polygon's hull; a concave clip is still accepted here only when every
    /// point is inside it (the region test the caller asked for).
    pub fn holds_all_points<'a>(&self, points: impl IntoIterator<Item = &'a Point3>) -> bool {
        points.into_iter().all(|p| self.contains([p.x, p.y]))
    }

    /// Whether a whole convex-or-concave subject boundary lies inside the clip.
    ///
    /// True only when every subject vertex is inside **and** no subject edge
    /// crosses a clip edge: with a concave clip, four corners inside do not
    /// imply the quad is inside (a notch can cut through its interior while
    /// leaving every corner inside a different lobe).
    pub(crate) fn holds(&self, subject: &[[f64; 2]]) -> bool {
        if subject.len() < 3 {
            return false;
        }
        if !subject.iter().all(|p| self.contains(*p)) {
            return false;
        }
        let tolerance = self.tolerance();
        let n = self.boundary.len();
        for pair in subject.windows(2) {
            for index in 0..n {
                let a = self.boundary[index];
                let b = self.boundary[(index + 1) % n];
                if properly_crosses(pair[0], pair[1], a, b, tolerance) {
                    return false;
                }
            }
        }
        true
    }

    /// Triangulate the clip into counter-clockwise convex windows.
    ///
    /// A concave clip has no half-plane representation, so a subject triangle is
    /// intersected with these windows one by one; because the windows partition
    /// the clip's interior, the union of the pairwise intersections is exactly
    /// the intersection with the clip (no area is lost or double counted).
    pub fn triangles(&self) -> Vec<[[f64; 2]; 3]> {
        triangulate(&self.boundary)
    }

    /// Wrap a **validated**, counter-clockwise boundary, re-detecting the
    /// axis-aligned rectangle case so [`Self::as_rect`] keeps the half-plane
    /// clippers in use for it.
    pub(crate) fn from_validated_boundary(boundary: Vec<[f64; 2]>) -> Self {
        let rect = rect_of_boundary(&boundary);
        PaperClip::new(boundary, rect)
    }

    /// The tolerance this clip's own extent justifies.
    fn tolerance(&self) -> f64 {
        RELATIVE_TOLERANCE
            * (self.max[0] - self.min[0])
                .max(self.max[1] - self.min[1])
                .max(f64::MIN_POSITIVE)
    }
}
/// Validate a stored clip ring as one simple polygon in the clip plane.
///
/// This is the **one** rule that decides whether a stored ring can be used,
/// shared by the paper-space viewport boundary ([`validate_paper_polygon`]) and
/// by the world-space block-reference (`XCLIP`) boundary built in
/// [`crate::provider::block_clip_boundary`]. A ring that fails is refused by
/// name — never squared off, widened or drawn partially.
///
/// Stable refusals, all in the `viewport.` family:
///
/// * [`viewport_reason::CLIP_ARITY`] — fewer than three points;
/// * [`viewport_reason::NON_FINITE`] — a non-finite coordinate;
/// * [`viewport_reason::POLYGON_DEGENERATE`] — a repeated vertex or zero area;
/// * [`viewport_reason::POLYGON_SELF_INTERSECTING`] — two non-adjacent edges
///   cross or touch.
///
/// The returned ring is counter-clockwise, has no repeated closing vertex and is
/// ready for [`PaperClip::new`] / [`WorldRectBoundary::ring`].
pub fn validate_simple_polygon(points: &[[f64; 2]]) -> Result<Vec<[f64; 2]>, ViewportUnsupported> {
    if points.len() < 3 {
        return Err(ViewportUnsupported::new(
            viewport_reason::CLIP_ARITY,
            format!(
                "a clip polygon needs at least three points; found {}",
                points.len()
            ),
        ));
    }
    if !points
        .iter()
        .all(|point| point[0].is_finite() && point[1].is_finite())
    {
        return Err(ViewportUnsupported::new(
            viewport_reason::NON_FINITE,
            "a clip polygon has non-finite coordinates",
        ));
    }
    let (min, max) = envelope(points);
    let extent = (max[0] - min[0]).max(max[1] - min[1]);
    if extent <= 0.0 {
        return Err(ViewportUnsupported::new(
            viewport_reason::POLYGON_DEGENERATE,
            "clip polygon has no extent; every vertex coincides",
        ));
    }
    let tolerance = RELATIVE_TOLERANCE * extent;
    let count = points.len();
    for index in 0..count {
        let next = (index + 1) % count;
        let (a, b) = (points[index], points[next]);
        if (a[0] - b[0]).abs() <= tolerance && (a[1] - b[1]).abs() <= tolerance {
            return Err(ViewportUnsupported::new(
                viewport_reason::POLYGON_DEGENERATE,
                format!("clip vertices {index} and {next} coincide"),
            ));
        }
    }
    for first in 0..count {
        let first_next = (first + 1) % count;
        for second in (first + 1)..count {
            let second_next = (second + 1) % count;
            // Adjacent edges share a vertex by construction; only an edge that
            // meets an edge it shares no vertex with is a self-intersection.
            if second == first_next || second_next == first {
                continue;
            }
            if properly_crosses(
                points[first],
                points[first_next],
                points[second],
                points[second_next],
                tolerance,
            ) {
                return Err(ViewportUnsupported::new(
                    viewport_reason::POLYGON_SELF_INTERSECTING,
                    format!(
                        "clip edges {first}-{first_next} and {second}-{second_next} cross or \
                         touch; the boundary is not a simple polygon"
                    ),
                ));
            }
        }
    }
    // A symmetric bow tie already failed the self-intersection test above, so
    // only a genuinely collinear boundary reaches this check.
    let area = signed_area(points);
    if area.abs() <= tolerance * extent {
        return Err(ViewportUnsupported::new(
            viewport_reason::POLYGON_DEGENERATE,
            "clip polygon has zero area (collinear vertices)",
        ));
    }
    let mut boundary = points.to_vec();
    if area < 0.0 {
        boundary.reverse();
    }
    Ok(boundary)
}
/// Validate a stored clip as one simple, planar paper polygon.
///
/// The planarity half is paper-specific (a viewport clip must lie on its own
/// sheet); the ring itself is validated by [`validate_simple_polygon`], so a
/// viewport clip and a block clip accept exactly the same simple rings. Stable
/// refusals are that function's codes plus
/// [`viewport_reason::POLYGON_NON_PLANAR`].
///
/// The returned boundary is counter-clockwise, has no repeated closing vertex
/// and is ready for [`PaperClip::new`].
pub(crate) fn validate_paper_polygon(
    points: &[Point3],
) -> Result<Vec<[f64; 2]>, ViewportUnsupported> {
    if points.len() < 3 {
        return Err(ViewportUnsupported::new(
            viewport_reason::CLIP_ARITY,
            format!(
                "a viewport clip polygon needs at least three points; found {}",
                points.len()
            ),
        ));
    }
    if !points.iter().all(super::super::view::finite_point) {
        return Err(ViewportUnsupported::new(
            viewport_reason::NON_FINITE,
            "viewport clip has non-finite coordinates",
        ));
    }
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for point in points {
        for (axis, value) in [point.x, point.y, point.z].into_iter().enumerate() {
            min[axis] = min[axis].min(value);
            max[axis] = max[axis].max(value);
        }
    }
    let extent = (max[0] - min[0]).max(max[1] - min[1]);
    if extent <= 0.0 {
        return Err(ViewportUnsupported::new(
            viewport_reason::POLYGON_DEGENERATE,
            "viewport clip polygon has no paper extent; every vertex coincides",
        ));
    }
    let tolerance = RELATIVE_TOLERANCE * extent;
    if max[2] - min[2] > tolerance {
        return Err(ViewportUnsupported::new(
            viewport_reason::POLYGON_NON_PLANAR,
            format!(
                "viewport clip spans z {}..{}; a paper clip boundary must lie on one plane",
                min[2], max[2]
            ),
        ));
    }
    let boundary: Vec<[f64; 2]> = points.iter().map(|p| [p.x, p.y]).collect();
    validate_simple_polygon(&boundary)
}
/// The axis-aligned envelope of a boundary.
pub(crate) fn envelope(boundary: &[[f64; 2]]) -> ([f64; 2], [f64; 2]) {
    let mut min = [f64::INFINITY; 2];
    let mut max = [f64::NEG_INFINITY; 2];
    for point in boundary {
        for axis in 0..2 {
            min[axis] = min[axis].min(point[axis]);
            max[axis] = max[axis].max(point[axis]);
        }
    }
    (min, max)
}
/// Twice the signed area of the boundary (positive when counter-clockwise).
pub(crate) fn signed_area(boundary: &[[f64; 2]]) -> f64 {
    let mut sum = 0.0;
    for index in 0..boundary.len() {
        let a = boundary[index];
        let b = boundary[(index + 1) % boundary.len()];
        sum += a[0] * b[1] - b[0] * a[1];
    }
    sum * 0.5
}
/// Whether every turn of a counter-clockwise boundary is a left turn.
pub(crate) fn is_convex(boundary: &[[f64; 2]]) -> bool {
    let n = boundary.len();
    if n < 3 {
        return true;
    }
    for index in 0..n {
        let a = boundary[index];
        let b = boundary[(index + 1) % n];
        let c = boundary[(index + 2) % n];
        if turn(a, b, c) < 0.0 {
            return false;
        }
    }
    true
}
/// The signed cross product `(b - a) x (c - a)`; positive is a left turn.
pub(crate) fn turn(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}
/// Whether `point` lies on the closed segment `a`–`b`, within `tolerance`.
pub(crate) fn point_on_segment(point: [f64; 2], a: [f64; 2], b: [f64; 2], tolerance: f64) -> bool {
    if turn(a, b, point).abs() > tolerance * (b[0] - a[0]).hypot(b[1] - a[1]).max(tolerance) {
        return false;
    }
    point[0] >= a[0].min(b[0]) - tolerance
        && point[0] <= a[0].max(b[0]) + tolerance
        && point[1] >= a[1].min(b[1]) - tolerance
        && point[1] <= a[1].max(b[1]) + tolerance
}
