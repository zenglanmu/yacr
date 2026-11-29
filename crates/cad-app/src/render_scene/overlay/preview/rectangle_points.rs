#![allow(unused_imports, unused_macros)]
use super::*;

/// The closed outline for a RECTANG preview: the captured first corner plus the
/// live cursor as the second, closed back onto the first.
///
/// `None` (so the caller falls back to the rubber-band chain) while fewer than two
/// corners are known or the span has no width/height, so a zero-area rectangle is
/// never previewed as if it were a real one. The four corners are the same
/// canonical outline the commit builds (lower-left first, counter-clockwise).
pub(crate) fn rectangle_points(points: &[Point3], cursor: Option<Point3>) -> Option<Vec<Point3>> {
    let corner1 = *points.first()?;
    let corner2 = points.get(1).copied().or(cursor)?;
    let min_x = corner1.x.min(corner2.x);
    let max_x = corner1.x.max(corner2.x);
    let min_y = corner1.y.min(corner2.y);
    let max_y = corner1.y.max(corner2.y);
    if max_x - min_x <= 1e-12 || max_y - min_y <= 1e-12 {
        return None;
    }
    let z = corner1.z;
    let corner = |x: f64, y: f64| Point3 { x, y, z };
    Some(vec![
        corner(min_x, min_y),
        corner(max_x, min_y),
        corner(max_x, max_y),
        corner(min_x, max_y),
        corner(min_x, min_y),
    ])
}
/// Bounds on the ELLIPSE preview tessellation segment count.
///
/// The stored entity is the exact ellipse; the preview is a bounded chord
/// approximation, so its cost stays bounded no matter how eccentric the capture
/// is. The count grows as the axis ratio shrinks (a flatter ellipse needs more
/// chords) and is clamped into `[MIN, MAX]`.
pub(crate) const MIN_ELLIPSE_PREVIEW_SEGMENTS: usize = 16;
pub(crate) const MAX_ELLIPSE_PREVIEW_SEGMENTS: usize = 128;
/// The closed tessellated outline for an ELLIPSE preview.
///
/// The axis-endpoint capture needs three picks (the two endpoints of the first
/// axis plus the other-axis distance); the live cursor fills the next missing
/// pick. The outline is a **bounded chord approximation** of the exact ellipse
/// the commit stores ([`MAX_ELLIPSE_PREVIEW_SEGMENTS`] at most), not the stored
/// entity. `None` (so the caller falls back to the rubber-band chain) while fewer
/// than two picks are known or the picks cannot define an ellipse — coincident
/// endpoints or a third pick on the first-axis line — so a degenerate capture is
/// never previewed as a fabricated full ellipse.
pub(crate) fn ellipse_points(points: &[Point3], cursor: Option<Point3>) -> Option<Vec<Point3>> {
    let (p1, p2, p3) = match points {
        [a, b, c, ..] => (*a, *b, *c),
        [a, b] => (*a, *b, cursor?),
        _ => return None,
    };
    let frame = crate::draw_tool::ellipse_parameters(p1, p2, p3).ok()?;
    let major = frame.major_axis;
    let major_len = (major.x * major.x + major.y * major.y + major.z * major.z).sqrt();
    if !major_len.is_finite() || major_len <= 0.0 {
        return None;
    }
    // More eccentric ellipses get more chords so the flat ends still read as a
    // smooth curve; the count is hard-capped so the preview cost is bounded
    // regardless of the capture (the third pick only reaches it through `ratio`).
    let segments = (64.0 / frame.ratio).clamp(
        MIN_ELLIPSE_PREVIEW_SEGMENTS as f64,
        MAX_ELLIPSE_PREVIEW_SEGMENTS as f64,
    ) as usize;
    // `minor = cross(+Z, major_unit) · (major_len · ratio)` keeps the tessellation
    // in the ellipse's own `+Z` plane, exactly like `cad-geometry::tessellate`.
    let minor_len = major_len * frame.ratio;
    let minor = Point3 {
        x: -major.y / major_len * minor_len,
        y: major.x / major_len * minor_len,
        z: 0.0,
    };
    let mut out = Vec::with_capacity(segments + 1);
    for i in 0..=segments {
        let t = std::f64::consts::TAU * (i as f64) / (segments as f64);
        let (sin, cos) = t.sin_cos();
        out.push(Point3 {
            x: frame.center.x + major.x * cos + minor.x * sin,
            y: frame.center.y + major.y * cos + minor.y * sin,
            z: frame.center.z + major.z * cos + minor.z * sin,
        });
    }
    Some(out)
}
/// The closed outline for a POLYGON preview: the captured centre plus the live
/// cursor (or second pick) as the radius point, closed back onto the first
/// vertex.
///
/// Uses the **current** session side count carried on the preview
/// ([`DrawPreview::polygon_sides`]) and the same pure [`polygon_vertices`] the
/// commit uses, so the preview is the exact ring the command will store (the
/// closing vertex repeats the first so the `Lines` batch draws `n` segments).
/// `None` (so the caller falls back to the rubber-band chain) while fewer than
/// two picks are known, the side count is unknown, or the capture is degenerate
/// (non-finite, non-coplanar, zero radius, out-of-range count), never a
/// fabricated ring.
pub(crate) fn polygon_points(
    points: &[Point3],
    cursor: Option<Point3>,
    sides: Option<u32>,
) -> Option<Vec<Point3>> {
    let center = *points.first()?;
    let radius_point = points.get(1).copied().or(cursor)?;
    let mut outline = crate::draw_tool::polygon_vertices(center, radius_point, sides?).ok()?;
    if let Some(first) = outline.first().copied() {
        outline.push(first);
    }
    Some(outline)
}
/// The live POLYGON CIRCUMSCRIBED outline.
///
/// The captured centre plus the live cursor (or a captured second pick) as the
/// tangent-circle point, run through the **same**
/// [`crate::draw_tool::circumscribed_polygon_vertices`] the commit uses — so the
/// preview ring and the stored polygon cannot disagree — and closed back to the
/// first vertex. `None` (so the caller falls back to the rubber-band chain) while
/// fewer than two picks are known, the side count is unknown, or the construction
/// refuses (non-finite, zero radius, non-coplanar, out-of-range count), never a
/// fabricated ring.
pub(crate) fn circumscribed_polygon_points(
    points: &[Point3],
    cursor: Option<Point3>,
    sides: Option<u32>,
) -> Option<Vec<Point3>> {
    let center = *points.first()?;
    let tangent_point = points.get(1).copied().or(cursor)?;
    let mut outline =
        crate::draw_tool::circumscribed_polygon_vertices(center, tangent_point, sides?).ok()?;
    if let Some(first) = outline.first().copied() {
        outline.push(first);
    }
    Some(outline)
}
/// The live WIPEOUT boundary ring.
///
/// The captured vertices plus the live cursor as the next tentative vertex, closed
/// back to the first. `None` (so the caller falls back to the rubber-band chain)
/// until three vertices are known, so a degenerate ring is never previewed. The
/// preview is presentation only: the command re-validates the ring (one `+Z`
/// plane, no zero-length edge, non-zero area) at confirm.
pub(crate) fn wipeout_points(points: &[Point3], cursor: Option<Point3>) -> Option<Vec<Point3>> {
    let mut ring = points.to_vec();
    if let Some(cursor) = cursor {
        if ring.last() != Some(&cursor) {
            ring.push(cursor);
        }
    }
    if ring.len() < 3 {
        return None;
    }
    ring.push(ring[0]);
    Some(ring)
}
/// Bounds on the SPLINE preview chord approximation segment count.
///
/// The stored entity is the exact interpolated spline; the preview is a bounded
/// chord approximation, so its cost stays bounded no matter how many fit points
/// are captured. The count grows with the fit-point count and is clamped into
/// `[MIN, MAX]`.
pub(crate) const MIN_SPLINE_PREVIEW_SEGMENTS: usize = 16;
pub(crate) const MAX_SPLINE_PREVIEW_SEGMENTS: usize = 256;
/// The bounded chord approximation of a fit-point SPLINE preview.
///
/// The captured fit points plus the live cursor (as the next tentative fit point)
/// are interpolated by the same pure helper the commit uses
/// ([`crate::draw_tool::spline_control_points`]), and the resulting degree-3
/// NURBS is sampled at a bounded number of uniform parameters — the **same curve**
/// the commit stores, drawn as a chord approximation. `None` (so the caller falls
/// back to the rubber-band chain) while fewer than four fit points are known or
/// the interpolation refuses (a degenerate chord, a near-coincident cursor, a
/// non-coplanar set), so a degenerate capture is never previewed as a curve.
pub(crate) fn spline_points(points: &[Point3], cursor: Option<Point3>) -> Option<Vec<Point3>> {
    let mut fit = points.to_vec();
    if let Some(cursor) = cursor {
        if fit.last() != Some(&cursor) {
            fit.push(cursor);
        }
    }
    let (knots, control_points) = crate::draw_tool::spline_control_points(&fit).ok()?;
    let weights = vec![1.0; control_points.len()];
    let curve = cad_geometry::NurbsCurve::new(
        cad_geometry::FIT_SPLINE_DEGREE as usize,
        control_points,
        knots,
        weights,
    )
    .ok()?;
    let (t_min, t_max) = curve.domain();
    let segments = (fit.len() * 16).clamp(MIN_SPLINE_PREVIEW_SEGMENTS, MAX_SPLINE_PREVIEW_SEGMENTS);
    let mut out = Vec::with_capacity(segments + 1);
    for i in 0..=segments {
        let t = t_min + (t_max - t_min) * (i as f64) / (segments as f64);
        out.push(curve.evaluate(t));
    }
    Some(out)
}
/// Build the object-snap hint overlay for `hints`.
///
/// Each hint is drawn as **one distinct marker whose shape encodes its
/// [`SnapHintKind`]**, so a user can tell an endpoint snap from a midpoint or
/// centre snap at a glance (the run-time distinction [`SnapKind::as_str`]
/// exposes in diagnostics). The whole set is a single bounded `Lines` batch at
/// [`SNAP_HINT_DRAW_ORDER`], drawn **above** every other overlay — including the
/// pointer cursor crosshair and its pickbox and the live tool preview — because
/// the marker is what the user reads at the snap point and the pickbox would
/// otherwise paint over it.
///
/// This is separate from the axis-aligned pointer-cursor crosses that
/// [`preview_overlay`] gates on the same `view.overlays.snapHints` flag: those
/// mark the *cursor* position while drawing, these mark *resolved snap targets*.
/// An empty `hints` slice produces no batch (an explicit empty overlay, never a
/// fabricated one).
pub fn snap_hint_overlay(
    hints: &[SnapHint],
    document: DocumentId,
    options: &PreviewOptions,
) -> VisualOverlay {
    let mut out = VisualOverlay::default();
    if hints.is_empty() {
        return out;
    }
    let size = options.marker_size;
    if !size.is_finite() || size <= 0.0 {
        return out;
    }
    let mut points: Vec<Point3> = Vec::with_capacity(hints.len() * snap_hint_segment_count() * 2);
    for hint in hints {
        push_snap_hint(&mut points, hint.kind, hint.point, size);
    }
    // One bounded batch; `line_batch` rejects fewer than two vertices.
    if let Some(batch) = line_batch(
        &points,
        SNAP_HINT_COLOR,
        document,
        SNAP_HINT_DRAW_ORDER,
        "overlay.snap-hint",
    ) {
        out.batches.push(batch);
    }
    out
}
/// Build the live box-selection rubber band (ADR 0014 decision B.9).
///
/// The host tessellates the rectangle into world-space segments (any dashing
/// included); this builder only groups them into **one** `Lines` batch at
/// [`BOX_SELECT_DRAW_ORDER`] with the WINDOW/CROSSING colour. It is live gesture
/// feedback, not a selection tint, so it is independent of
/// `visibility.selection_highlight`; an empty segment list produces no batch
/// (an explicit empty overlay, never a fabricated one).
///
/// This never writes the database, the revision or the history: a cancelled
/// drag simply stops passing the preview in.
pub fn box_selection_overlay(
    selection: &BoxSelectionPreview,
    document: DocumentId,
) -> VisualOverlay {
    let mut out = VisualOverlay::default();
    if selection.segments.is_empty() {
        return out;
    }
    let mut points: Vec<Point3> = Vec::with_capacity(selection.segments.len() * 2);
    for segment in &selection.segments {
        points.extend_from_slice(segment);
    }
    let color = if selection.crossing {
        BOX_SELECT_CROSSING_COLOR
    } else {
        BOX_SELECT_WINDOW_COLOR
    };
    // One batch; `line_batch` rejects fewer than two vertices.
    if let Some(batch) = line_batch(
        &points,
        color,
        document,
        BOX_SELECT_DRAW_ORDER,
        "overlay.box-select",
    ) {
        out.batches.push(batch);
    }
    out
}
/// The maximum number of line segments any single snap marker emits, used to
/// pre-size the vertex buffer without a second pass.
pub(crate) fn snap_hint_segment_count() -> usize {
    // `Center` is the densest marker (a tessellated circle).
    SNAP_HINT_CIRCLE_SEGMENTS.max(4)
}
/// Append one snap marker's segment endpoints to `points`.
///
/// `LineList` topology pairs consecutive vertices, so every shape is emitted as
/// explicit segment pairs and shapes are independent of each other.
///
/// The glyph per kind follows **AutoCAD's object-snap marker convention**, so a
/// user who knows AutoCAD reads the same kind from the same shape:
///
/// | kind | AutoCAD marker | glyph here |
/// |---|---|---|
/// | `Endpoint` | square | axis-aligned square |
/// | `Midpoint` | triangle | upward triangle |
/// | `Center` | circle | tessellated circle |
/// | `Quadrant` | diamond | axis-aligned diamond |
/// | `Perpendicular` | perpendicular (⊥) | vertical stem on a bottom bar |
/// | `LocalIntersection` | X | diagonal cross |
///
/// `Midpoint`/`Quadrant` used to be swapped relative to AutoCAD (midpoint was a
/// diamond, quadrant a triangle); they are corrected here. The `Perpendicular`
/// marker is AutoCAD's ⊥ rather than a plain plus, which also keeps it distinct
/// from the `LocalIntersection` X.
pub(crate) fn push_snap_hint(
    points: &mut Vec<Point3>,
    kind: SnapHintKind,
    center: Point3,
    size: f64,
) {
    let offset = |dx: f64, dy: f64| Point3 {
        x: center.x + dx,
        y: center.y + dy,
        z: center.z,
    };
    match kind {
        SnapKind::Endpoint => {
            // Axis-aligned square.
            let a = offset(-size, -size);
            let b = offset(size, -size);
            let c = offset(size, size);
            let d = offset(-size, size);
            push_segment(points, a, b);
            push_segment(points, b, c);
            push_segment(points, c, d);
            push_segment(points, d, a);
        }
        SnapKind::Midpoint => {
            // Upward triangle (AutoCAD's MID marker).
            let top = offset(0.0, size);
            let right = offset(size, -size * 0.8);
            let left = offset(-size, -size * 0.8);
            push_segment(points, top, right);
            push_segment(points, right, left);
            push_segment(points, left, top);
        }
        SnapKind::Center => {
            // Approximated circle.
            let segments = SNAP_HINT_CIRCLE_SEGMENTS.max(3);
            let mut previous: Option<Point3> = None;
            let mut first: Option<Point3> = None;
            for i in 0..segments {
                let theta = std::f64::consts::TAU * (i as f64) / (segments as f64);
                let point = offset(theta.cos() * size, theta.sin() * size);
                if first.is_none() {
                    first = Some(point);
                }
                if let Some(previous) = previous {
                    push_segment(points, previous, point);
                }
                previous = Some(point);
            }
            if let (Some(first), Some(last)) = (first, previous) {
                push_segment(points, last, first);
            }
        }
        SnapKind::Quadrant => {
            // Diamond (square rotated 45°; AutoCAD's QUA marker).
            let top = offset(0.0, size);
            let right = offset(size, 0.0);
            let bottom = offset(0.0, -size);
            let left = offset(-size, 0.0);
            push_segment(points, top, right);
            push_segment(points, right, bottom);
            push_segment(points, bottom, left);
            push_segment(points, left, top);
        }
        SnapKind::Perpendicular => {
            // Perpendicular symbol (AutoCAD's PER marker): a vertical stem rising
            // from a horizontal base bar. Distinct from the `LocalIntersection` X
            // and from the `Midpoint` triangle at the ~10 px marker size.
            push_segment(points, offset(0.0, -size), offset(0.0, size));
            push_segment(points, offset(-size, -size), offset(size, -size));
        }
        SnapKind::LocalIntersection => {
            // Diagonal cross (X), visually distinct from the plus.
            push_segment(points, offset(-size, -size), offset(size, size));
            push_segment(points, offset(-size, size), offset(size, -size));
        }
    }
}
/// Push one independent line segment as two consecutive vertices.
pub(crate) fn push_segment(points: &mut Vec<Point3>, start: Point3, end: Point3) {
    points.push(start);
    points.push(end);
}
/// The rubber-band chain for a preview: captured points followed by the live
/// cursor when one is present and there is at least one captured point.
pub(crate) fn preview_chain(points: &[Point3], cursor: Option<Point3>) -> Vec<Point3> {
    let mut chain: Vec<Point3> = points.to_vec();
    if let Some(cursor) = cursor {
        if !chain.is_empty() && chain.last() != Some(&cursor) {
            chain.push(cursor);
        }
    }
    chain
}
