
/// `draw_order` of the grip marker batch.
///
/// Grips only exist on **selected** entities, so they draw above the selection
/// highlight (`cad_scene::HIGHLIGHT_DRAW_ORDER`, `900_000`): the marker is the
/// affordance the user aims at, and the highlight tint must never cover it.
///
/// It stays below the live box-selection rubber band
/// ([`BOX_SELECT_DRAW_ORDER`], `1_750_000`) and therefore below the tool preview
/// (`2_000_000`), the pointer cursor (`2_500_000`) and the object-snap hints
/// (`3_000_000`): those are the live feedback of the gesture in progress, which
/// must never be occluded by a static handle marker.
pub const GRIP_MARKER_DRAW_ORDER: i64 = 950_000;

/// Grip marker colour: a saturated AutoCAD-like grip blue, distinct from the
/// pale blue-white POINT marker ([`POINT_MARKER_COLOR`]), the amber selection
/// highlight, the amber object-snap hints and both preview colours.
pub const GRIP_MARKER_COLOR: [f32; 3] = [0.15, 0.65, 1.0];

/// Hot grip marker colour: a warm orange, distinct from the blue grip marker,
/// the POINT marker, the selection highlight and the object-snap hints.
///
/// Drawn from [`OverlayInputs::hot_grip_markers`] (one entry per **hot** handle
/// of the live session) in a batch above the normal grip markers, so the handles
/// the session owns read as selected instead of identical to every other grip of
/// the selection. This is a display colour only; it never implies a committed
/// edit.
pub const GRIP_HOT_MARKER_COLOR: [f32; 3] = [1.0, 0.56, 0.1];

/// `draw_order` of the hot grip marker batch: immediately above
/// [`GRIP_MARKER_DRAW_ORDER`] and still below the box-selection rubber band, so
/// a hot square covers the normal square at the same position without hiding any
/// live gesture feedback.
pub const GRIP_HOT_MARKER_DRAW_ORDER: i64 = GRIP_MARKER_DRAW_ORDER + 1;

/// Maximum number of grip markers drawn in one overlay batch.
///
/// The overlay is rebuilt on every navigation step, so the marker geometry is a
/// per-frame, screen-relative cost that must stay bounded. Each marker is four
/// segments (eight vertices), so this cap keeps the worst case at **16 000**
/// vertices — the same vertex budget as the POINT marker cap
/// ([`POINT_MARKER_LIMIT`] `4000` × four vertices).
///
/// Above the cap the first [`GRIP_MARKER_LIMIT`] handles are drawn and **exactly
/// one** explicit diagnostic names the cap and the real count — never a silent
/// truncation, never a diagnostic per handle.
pub const GRIP_MARKER_LIMIT: usize = 2000;

/// Build the grip marker overlay as **one** bounded `Lines` batch.
///
/// `points` is one entry per grip, host-fed (see the module doc). The marker
/// size is [`grip_half_extent_world`]`(size, world_per_px)` — half the
/// configured `GRIPSIZE` in logical pixels converted through the view scale — so
/// a grip stays a constant screen size under any zoom instead of a fixed world
/// size that distorts at extreme scales, and the square drawn here is the square
/// a press grabs.
///
/// In a 3D view `world_per_px` is `None`, so a screen-relative size has no
/// domain and **no** marker is emitted — an explicit branch, not an accidental
/// `unwrap_or(0.0)`. The same holds for an empty list and a degenerate
/// (non-finite or non-positive) scale.
///
/// Cost is `O(visible grips)`: a single capacity-reserved vertex buffer and a
/// single batch, with no per-marker allocation.
pub fn grip_marker_overlay(
    points: &[Point3],
    world_per_px: Option<f64>,
    size: GripSizeDip,
    document: DocumentId,
) -> VisualOverlay {
    grip_marker_batch(
        points,
        world_per_px,
        size,
        document,
        GRIP_MARKER_COLOR,
        GRIP_MARKER_DRAW_ORDER,
        "overlay.grip-marker",
        "overlay.grip-marker-limit",
        "grips",
    )
}

/// Build the **hot** grip marker overlay: the same hollow squares as
/// [`grip_marker_overlay`] but in [`GRIP_HOT_MARKER_COLOR`] at
/// [`GRIP_HOT_MARKER_DRAW_ORDER`].
///
/// `points` is one entry per hot handle of the live session (host-fed from
/// `cad_host`'s `hot_grip_marker_positions`); an empty session list yields an
/// explicit empty overlay. Size, 3D-view and cap rules are identical to the
/// normal marker list, so the hot square and the grab square cannot disagree.
pub fn grip_hot_marker_overlay(
    points: &[Point3],
    world_per_px: Option<f64>,
    size: GripSizeDip,
    document: DocumentId,
) -> VisualOverlay {
    grip_marker_batch(
        points,
        world_per_px,
        size,
        document,
        GRIP_HOT_MARKER_COLOR,
        GRIP_HOT_MARKER_DRAW_ORDER,
        "overlay.grip-hot-marker",
        "overlay.grip-hot-marker-limit",
        "hot grips",
    )
}

/// The shared bounded hollow-square batch builder behind both grip channels.
fn grip_marker_batch(
    points: &[Point3],
    world_per_px: Option<f64>,
    size: GripSizeDip,
    document: DocumentId,
    color: [f32; 3],
    draw_order: i64,
    tag: &'static str,
    limit_code: &'static str,
    noun: &'static str,
) -> VisualOverlay {
    let mut out = VisualOverlay::default();
    if points.is_empty() {
        return out;
    }
    // 3D view: no screen-relative size domain -> no markers.
    let Some(scale) = world_per_px else {
        return out;
    };
    let half = grip_half_extent_world(size.pixels(), scale);
    if !half.is_finite() || half <= 0.0 {
        return out;
    }
    let drawn = if points.len() > GRIP_MARKER_LIMIT {
        &points[..GRIP_MARKER_LIMIT]
    } else {
        points
    };
    // One hollow square per grip: four corner-to-corner segments, i.e. eight
    // `LineList` vertices. Corners are emitted per segment (no shared-vertex
    // index buffer), exactly like the other overlay line batches.
    let mut vertices: Vec<Point3> = Vec::with_capacity(drawn.len() * 8);
    for point in drawn {
        let (left, right) = (point.x - half, point.x + half);
        let (bottom, top) = (point.y - half, point.y + half);
        let corner = |x: f64, y: f64| Point3 { x, y, z: point.z };
        let square = [
            corner(left, bottom),
            corner(right, bottom),
            corner(right, bottom),
            corner(right, top),
            corner(right, top),
            corner(left, top),
            corner(left, top),
            corner(left, bottom),
        ];
        vertices.extend_from_slice(&square);
    }
    if let Some(batch) = line_batch(&vertices, color, document, draw_order, tag) {
        out.batches.push(batch);
    }
    if points.len() > GRIP_MARKER_LIMIT {
        let message = format!(
            "{} {noun} exceed the {GRIP_MARKER_LIMIT}-marker cap; \
             drawing the first {GRIP_MARKER_LIMIT}",
            points.len()
        );
        out.diagnostics.push(Diagnostic {
            object: None,
            code: limit_code.into(),
            message: message.clone(),
        });
        out.completeness = Completeness::Partial(vec![message]);
    }
    out
}
