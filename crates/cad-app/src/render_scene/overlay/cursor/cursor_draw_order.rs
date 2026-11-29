#![allow(unused_imports, unused_macros)]
use super::*;

/// `draw_order` of the pointer cursor overlay.
///
/// Above the geometry and above every transient overlay **except the object-snap
/// hints** ([`SNAP_HINT_DRAW_ORDER`], `3_000_000`): the crosshair **is** the
/// pointer, so AutoCAD paints it over the geometry and over the transient
/// graphics, and sitting above the tool preview ([`PREVIEW_DRAW_ORDER`],
/// `2_000_000`) guarantees the live rubber band the user is dragging can never
/// hide the pointer it is anchored to. The snap marker is the one thing drawn
/// above it, because a marker painted over by the pickbox would stop being
/// readable exactly when the pointer sits on the snap target.
pub const CURSOR_DRAW_ORDER: i64 = 2_500_000;
/// Colour of the crosshair and pickbox: a cool mid-grey.
///
/// Chosen to read against **both** the pure-black CAD background
/// (`cad_render_wgpu::CAD_CLEAR_COLOR`) and the default pure-white geometry
/// colour (`cad_scene`'s documented `[1, 1, 1]` default), which a white crosshair
/// (AutoCAD's own colour) or a black one would not. It is also distinct from
/// every other overlay colour: amber snap hints, magenta draw preview, cyan
/// measurement preview, the pale-blue POINT markers and the blue/green
/// box-selection band.
pub const CURSOR_COLOR: [f32; 3] = [0.72, 0.75, 0.80];
/// The AutoCAD `CURSORSIZE` default: the crosshair spans 5 % of the viewport
/// dimension, split into equal arms about the cursor.
pub const DEFAULT_CROSSHAIR_PERCENT: u32 = 5;
/// The renderer-owned transient cursor geometry for `cursor` (ADR 0028 D2).
///
/// A missing cursor, a missing view rectangle (a 3D view has none), a degenerate
/// rectangle or a non-finite cursor yields `None` (an explicit empty, never a
/// fabricated cursor). A degenerate view scale still draws the crosshair but
/// omits the pickbox.
///
/// The returned segments are **world-space** `[start, end]` pairs: two crosshair
/// arms plus up to four pickbox sides (at most
/// [`cad_scene::MAX_TRANSIENT_CURSOR_SEGMENTS`]). `color` carries the same
/// sanitised `CURSOR_COLOR` and opaque alpha the legacy batch used, and
/// `draw_order` is [`CURSOR_DRAW_ORDER`], so the transient merges into the
/// overlay sort between the tool preview and the snap hints.
pub fn cursor_geometry(
    cursor: Option<Point3>,
    viewport_bounds: Option<(Point3, Point3)>,
    view_scale: Option<f64>,
    pickbox_logical_pixels: f64,
    crosshair_percent: u32,
) -> Option<cad_scene::TransientCursor> {
    let cursor = cursor?;
    let (min, max) = viewport_bounds?;
    // A non-finite cursor, or a view rectangle with no extent, is not a valid
    // view: emit nothing rather than a zero-length or NaN batch.
    if !is_finite(cursor) || !is_finite(min) || !is_finite(max) || max.x <= min.x || max.y <= min.y
    {
        return None;
    }
    let mut points: Vec<Point3> = Vec::with_capacity(12);
    // Crosshair: two lines through the cursor whose total span is the configured
    // percentage of the viewport dimension, split into equal clipped arms.
    // `Lines` topology pairs consecutive vertices, so each line is one explicit
    // pair.
    let (x0, x1) = crosshair_arms(min.x, cursor.x, max.x, crosshair_percent);
    let (y0, y1) = crosshair_arms(min.y, cursor.y, max.y, crosshair_percent);
    points.push(Point3 {
        x: x0,
        y: cursor.y,
        z: cursor.z,
    });
    points.push(Point3 {
        x: x1,
        y: cursor.y,
        z: cursor.z,
    });
    points.push(Point3 {
        x: cursor.x,
        y: y0,
        z: cursor.z,
    });
    points.push(Point3 {
        x: cursor.x,
        y: y1,
        z: cursor.z,
    });
    if let Some(half) = pickbox_half_side(view_scale, pickbox_logical_pixels) {
        let corner = |dx: f64, dy: f64| Point3 {
            x: cursor.x + dx,
            y: cursor.y + dy,
            z: cursor.z,
        };
        let a = corner(-half, -half);
        let b = corner(half, -half);
        let c = corner(half, half);
        let d = corner(-half, half);
        for (start, end) in [(a, b), (b, c), (c, d), (d, a)] {
            points.push(start);
            points.push(end);
        }
    }
    let mut segments: Vec<[Point3; 2]> = points
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| [pair[0], pair[1]])
        .collect();
    debug_assert!(segments.len() <= cad_scene::MAX_TRANSIENT_CURSOR_SEGMENTS);
    segments.truncate(cad_scene::MAX_TRANSIENT_CURSOR_SEGMENTS);
    let [r, g, b] = cad_scene::sanitize_color(CURSOR_COLOR);
    Some(cad_scene::TransientCursor {
        segments,
        color: [r, g, b, 1.0],
        draw_order: CURSOR_DRAW_ORDER,
    })
}
/// The two ends of the horizontal (or vertical) crosshair line through `cursor`.
///
/// The **total** span is `percent` per cent of the viewport dimension
/// (`max - min`), split into two **equal** arms about the cursor and clipped at
/// the viewport edges. The arms are therefore symmetric even when the cursor is
/// off-centre — the key difference from this module's previous per-arm reading —
/// and a cursor near an edge simply loses the clipped part of one arm.
///
/// `100` is the exact full-viewport line (`min..max`, returned verbatim, not a
/// recomputed near-equal), which pins the pre-existing geometry bit for bit.
///
/// The percentage is authoritative on the configuration side: the schema
/// (`view.crosshair.sizePercent`) and the host's closed settings table reject
/// values outside `1..=100` instead of clamping. This pure geometry helper still
/// floors a direct caller at `1` (and ceils at `100`) so it can never emit a
/// zero-length line; that defence is not a configuration policy.
pub(crate) fn crosshair_arms(min: f64, cursor: f64, max: f64, percent: u32) -> (f64, f64) {
    let percent = percent.clamp(1, 100);
    if percent == 100 {
        return (min, max);
    }
    let half = (max - min) * f64::from(percent) / 200.0;
    ((cursor - half).max(min), (cursor + half).min(max))
}
/// The pickbox half-side in world units, or `None` when the scale is degenerate.
///
/// The half-side is the configured pickbox size in logical pixels (the effective
/// `view.pickbox.sizePixels`, which is also
/// [`cad_domain::TolerancePolicy::pickbox_logical_pixels`] — the value the click
/// predicate uses) times the view scale, so the box's inscribed circle is exactly
/// the region a click can hit. A missing or degenerate scale yields no pickbox
/// (never a zero/NaN one). An invalid (non-finite or non-positive) pixel size also
/// yields no box: the configuration layer refuses those, and this pure helper must
/// not fabricate a geometry from one.
pub(crate) fn pickbox_half_side(
    view_scale: Option<f64>,
    pickbox_logical_pixels: f64,
) -> Option<f64> {
    let scale = view_scale.filter(|scale| scale.is_finite() && *scale > 0.0)?;
    if !pickbox_logical_pixels.is_finite() || pickbox_logical_pixels <= 0.0 {
        return None;
    }
    let half = (pickbox_logical_pixels * scale).max(f64::MIN_POSITIVE);
    (half.is_finite() && half > 0.0).then_some(half)
}
pub(crate) fn is_finite(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}
