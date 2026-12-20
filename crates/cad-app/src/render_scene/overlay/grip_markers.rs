//! Grip handles drawn through the transient overlay.
//!
//! A selected entity exposes draggable handles (`crate::grips`). The model of
//! *what* a handle is and *how* a drag is committed lives there; this module is
//! only the visible marker: a screen-relative hollow square per handle, drawn in
//! overlay order so it is never lost under the selection tint.
//!
//! ## The list is host-fed
//!
//! [`grip_marker_overlay`] takes a plain `&[Point3]`: **one entry per grip**, in
//! whatever order the host enumerated the selected entities. It never scans the
//! database, so a host that has not resolved grips yet (nothing selected, a
//! build without grip editing) simply passes an empty slice and gets no batch —
//! an explicit empty overlay, never a fabricated one.
//!
//! Because the list is positional, the host also owns the marker preview: while
//! a `Stretch`/`Move` grip is being dragged it replaces that entry with the
//! current drag target, so the **moved marker is the preview**. The transformed
//! geometry ghost for every hot-session drag mode is a separate overlay input
//! (`OverlayInputs::grip_ghost`, built by `grip_ghost_overlay`); this module
//! still draws only hollow squares.
//!
//! **Grip interaction is not part of this module.** Hit testing, dragging,
//! snapping and the commit/transaction path belong to `crate::grips` and the
//! host; nothing here reads input, mutates the database or opens a transaction.
//!
//! ## Shape and size
//!
//! The marker is a **hollow square** (four short segments), deliberately *not*
//! the axis-aligned plus of the POINT marker
//! ([`point_marker_overlay`](super::point_marker_overlay)): a grip must never
//! read as a POINT entity marker, and the square silhouette is the AutoCAD grip
//! affordance.
//!
//! The square's side is the persisted grip size (`view.grip.size`, `GRIPSIZE`,
//! default `5` logical pixels) converted to world units through
//! [`grip_half_extent_world`] — the **one** derivation the press hit radius also
//! reads (`cad_host`'s `grip_at`). The marker is therefore exactly the region a
//! press can grab, and neither consumer owns a size rule of its own.

use super::preview::line_batch;
use super::*;
use crate::grips::grip_half_extent_world;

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render_scene::CadSceneController;
    use crate::viewer_config::OverlayVisibility;
    use cad_db::{DrawingDatabase, DrawingDatabaseBuilder, Layer};
    use cad_domain::{DatabaseId, LayerId};
    use std::sync::Arc;

    fn p(x: f64, y: f64) -> Point3 {
        Point3 { x, y, z: 0.0 }
    }

    /// The half-extent of one square, independent of where it sits: half of the
    /// larger world-space X/Y span of the batch.
    fn batch_extent(batch: &RenderBatch) -> f64 {
        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for vertex in &batch.vertices {
            let x = batch.local_origin.x + f64::from(vertex[0]);
            let y = batch.local_origin.y + f64::from(vertex[1]);
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
        (max_x - min_x).max(max_y - min_y) * 0.5
    }

    /// A 2D view scale of `world_per_px` world units per logical pixel.
    fn scale(world_per_px: f64) -> Option<f64> {
        Some(world_per_px)
    }

    /// The world viewport rectangle of a 100-wide, `height`-tall canvas.
    fn viewport(height: f64) -> Option<(Point3, Point3)> {
        Some((p(0.0, 0.0), p(100.0, height)))
    }

    /// The documented initial `GRIPSIZE` (5 logical pixels).
    fn size() -> GripSizeDip {
        GripSizeDip::default()
    }

    #[test]
    fn grip_marker_overlay_draws_one_batch_sized_by_gripsize_not_the_viewport_height() {
        let grips = [p(0.0, 0.0)];
        // 5 DIP at 0.1 world units per pixel => a 0.25-unit half-extent square.
        let small = grip_marker_overlay(&grips, scale(0.1), size(), DocumentId(1));
        let large = grip_marker_overlay(&grips, scale(0.4), size(), DocumentId(1));
        assert_eq!(small.drawn(), 1, "all grips share one bounded batch");
        assert_eq!(large.drawn(), 1);
        assert_eq!(small.batches[0].topology, RenderTopology::Lines);
        assert_eq!(small.batches[0].draw_order, GRIP_MARKER_DRAW_ORDER);
        assert_eq!(small.batches[0].color, GRIP_MARKER_COLOR);
        assert!(!small.batches[0].color_unresolved);
        // One marker => four closed square segments => eight vertices.
        assert_eq!(small.batches[0].vertices.len(), 8);
        // The size is `GRIPSIZE/2 * world_per_px`, the same derivation the press
        // path hits with (never a fraction of the viewport height).
        let small_extent = batch_extent(&small.batches[0]);
        let large_extent = batch_extent(&large.batches[0]);
        assert!((small_extent - 0.25).abs() < 1e-9, "{small_extent}");
        assert!(
            (large_extent / small_extent - 4.0).abs() < 1e-3,
            "a 4x coarser scale must give a 4x larger marker: {large_extent} vs {small_extent}"
        );
        // The marker is exactly the derived half-extent, at any configured size.
        for pixels in [1, 5, 60, 255] {
            let overlay =
                grip_marker_overlay(&grips, scale(0.1), GripSizeDip::new(pixels), DocumentId(1));
            let expected = grip_half_extent_world(pixels, 0.1);
            let extent = batch_extent(&overlay.batches[0]);
            assert!(
                (extent - expected).abs() <= 1e-6 * expected.max(1.0),
                "{pixels} DIP must draw a {expected} half-extent, not {extent}"
            );
        }
        // At the default size the square is far smaller than the POINT cross at
        // the same view, so a grip can never be mistaken for a POINT marker.
        assert!(
            small_extent < 100.0 * POINT_MARKER_HALF_EXTENT_FRACTION,
            "a grip square stays below the POINT marker cross size"
        );
    }

    #[test]
    fn the_marker_and_the_press_hit_radius_are_one_derivation() {
        // The hit radius is the drawn half-extent (plus its documented one-pixel
        // floor), so a square the marker draws is a square a press can grab. Both
        // numbers come from the same function in `crate::grips`, never from two
        // rules that could drift apart.
        for pixels in [1, 2, 5, 33, 255] {
            for world_per_px in [0.01, 0.1, 1.0, 12.0] {
                let drawn = grip_half_extent_world(pixels, world_per_px);
                let hit = crate::grips::grip_hit_half_extent_world(pixels, world_per_px);
                assert!(hit >= drawn - 1e-12, "the hit region covers the square");
                assert!(
                    hit - drawn <= crate::grips::GRIP_HIT_MIN_HALF_EXTENT_DIP * world_per_px,
                    "the hit region never exceeds the square by more than the floor"
                );
                if drawn >= crate::grips::GRIP_HIT_MIN_HALF_EXTENT_DIP * world_per_px {
                    assert_eq!(hit, drawn, "identical above the floor");
                }
            }
        }
    }

    #[test]
    fn a_grip_is_a_hollow_square_not_a_cross() {
        let overlay = grip_marker_overlay(&[p(0.0, 0.0)], scale(0.1), size(), DocumentId(1));
        let batch = &overlay.batches[0];
        // Map every vertex back to world space.
        let world: Vec<(f64, f64)> = batch
            .vertices
            .iter()
            .map(|v| {
                (
                    batch.local_origin.x + f64::from(v[0]),
                    batch.local_origin.y + f64::from(v[1]),
                )
            })
            .collect();
        assert_eq!(world.len(), 8);
        let half = grip_half_extent_world(5, 0.1);
        let (l, r, b, t) = (-half, half, -half, half);
        // Four closed corner-to-corner segments, in emission order.
        let expected = [
            (l, b),
            (r, b),
            (r, b),
            (r, t),
            (r, t),
            (l, t),
            (l, t),
            (l, b),
        ];
        for (index, (actual, want)) in world.iter().zip(expected).enumerate() {
            assert!(
                (actual.0 - want.0).abs() < 1e-9 && (actual.1 - want.1).abs() < 1e-9,
                "vertex {index}: {actual:?} != {want:?}"
            );
        }
        // A cross would have an axis-aligned vertex exactly on the grip point.
        assert!(
            !world.iter().any(|(x, y)| x.abs() < 1e-9 && y.abs() < 1e-9),
            "no vertex sits on the grip point: this is a hollow square, not a plus"
        );
    }

    #[test]
    fn grip_marker_overlay_stops_at_the_cap_with_exactly_one_diagnostic() {
        let at_cap: Vec<Point3> = (0..GRIP_MARKER_LIMIT as u64)
            .map(|i| p(i as f64, 0.0))
            .collect();
        let overlay = grip_marker_overlay(&at_cap, scale(0.1), size(), DocumentId(1));
        assert_eq!(overlay.drawn(), 1);
        assert_eq!(overlay.batches[0].vertices.len(), GRIP_MARKER_LIMIT * 8);
        assert!(
            overlay.diagnostics.is_empty(),
            "no diagnostic at exactly the cap"
        );
        assert_eq!(overlay.completeness, Completeness::Complete);

        let over_cap: Vec<Point3> = (0..(GRIP_MARKER_LIMIT as u64 + 1))
            .map(|i| p(i as f64, 0.0))
            .collect();
        let overlay = grip_marker_overlay(&over_cap, scale(0.1), size(), DocumentId(1));
        assert_eq!(overlay.drawn(), 1);
        assert_eq!(
            overlay.batches[0].vertices.len(),
            GRIP_MARKER_LIMIT * 8,
            "the first {GRIP_MARKER_LIMIT} markers are drawn, not fewer"
        );
        assert_eq!(
            overlay.diagnostics.len(),
            1,
            "exactly one diagnostic, never one per grip"
        );
        assert_eq!(overlay.diagnostics[0].code, "overlay.grip-marker-limit");
        assert!(
            overlay.diagnostics[0].message.contains("2001"),
            "the diagnostic names the real count: {}",
            overlay.diagnostics[0].message
        );
        assert!(overlay.diagnostics[0].message.contains("2000"));
        assert!(matches!(overlay.completeness, Completeness::Partial(_)));
    }

    #[test]
    fn grip_marker_overlay_is_not_drawn_in_a_3d_view() {
        // `world_per_px == None` is the 3D case: no size domain, no markers.
        let overlay = grip_marker_overlay(&[p(1.0, 2.0)], None, size(), DocumentId(1));
        assert!(overlay.is_empty());
        assert!(overlay.diagnostics.is_empty());
        assert_eq!(overlay.completeness, Completeness::Complete);
        // No grips at all, a degenerate scale, and a zero size are equally
        // explicit empties (never a fabricated marker).
        assert!(grip_marker_overlay(&[], scale(0.1), size(), DocumentId(1)).is_empty());
        assert!(grip_marker_overlay(&[p(0.0, 0.0)], scale(0.0), size(), DocumentId(1)).is_empty());
        assert!(
            grip_marker_overlay(&[p(0.0, 0.0)], scale(f64::NAN), size(), DocumentId(1)).is_empty()
        );
        assert!(
            grip_marker_overlay(
                &[p(0.0, 0.0)],
                scale(0.1),
                GripSizeDip::new(0),
                DocumentId(1)
            )
            .is_empty(),
            "size 0 has no drawable square"
        );
    }

    #[test]
    fn overlay_fingerprint_tracks_a_moved_grip() {
        let baseline = overlay_fingerprint(&OverlayInputs::default());
        let with_grip = OverlayInputs {
            grip_markers: vec![p(1.0, 2.0)],
            ..OverlayInputs::default()
        };
        let hashed = overlay_fingerprint(&with_grip);
        assert_ne!(baseline, hashed, "a grip marker is part of the overlay");

        // A grip dragged to a new position invalidates the transient overlay, so
        // the moved marker really is the live drag preview.
        let moved = OverlayInputs {
            grip_markers: vec![p(3.0, 2.0)],
            ..OverlayInputs::default()
        };
        assert_ne!(
            hashed,
            overlay_fingerprint(&moved),
            "moving a grip must rebuild the overlay"
        );

        // A changed grip count invalidates it too.
        let more = OverlayInputs {
            grip_markers: vec![p(1.0, 2.0), p(3.0, 2.0)],
            ..OverlayInputs::default()
        };
        assert_ne!(hashed, overlay_fingerprint(&more));

        // An unchanged list is stable (the overlay delta is not thrashed).
        assert_eq!(hashed, overlay_fingerprint(&with_grip));

        // A different configured grip size draws a different square, so the
        // option is live on the very next overlay rebuild instead of waiting for
        // a new selection.
        let bigger = OverlayInputs {
            grip_size: GripSizeDip::new(10),
            ..with_grip.clone()
        };
        assert_ne!(
            hashed,
            overlay_fingerprint(&bigger),
            "a new grip size must rebuild the overlay"
        );
        // A zoom re-scales the squares, so the view scale is a fingerprint input
        // of its own. The engine classifies it as camera-derived exactly like
        // `viewport_bounds` (its bounds-only probe copies both), which is what
        // keeps this from cancelling a deferred camera/grid settle.
        let zoomed = OverlayInputs {
            grip_world_per_px: scale(0.2),
            ..with_grip.clone()
        };
        assert_ne!(
            hashed,
            overlay_fingerprint(&zoomed),
            "a new view scale must re-scale the squares"
        );
        let wider = OverlayInputs {
            viewport_bounds: viewport(200.0),
            ..with_grip.clone()
        };
        assert_ne!(
            hashed,
            overlay_fingerprint(&wider),
            "a zoom rebuilds via the bounds"
        );

        // The list participates in `OverlayInputs::is_empty`.
        assert!(!with_grip.is_empty());
    }

    fn empty_drawing() -> DrawingDatabase {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        builder
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .unwrap();
        builder.finish().unwrap()
    }

    fn grip_batches(scene: &crate::render_scene::PreparedScene) -> Vec<&RenderBatch> {
        scene
            .highlight
            .added
            .iter()
            .filter(|batch| batch.draw_order == GRIP_MARKER_DRAW_ORDER)
            .collect()
    }

    fn prepare(overlays: &OverlayInputs) -> CadSceneController {
        let mut controller = CadSceneController::default();
        controller
            .prepare_shared_with_overlays(
                Some(Arc::new(empty_drawing())),
                DocumentId(1),
                None,
                &crate::layers::LayerOverrideSet::new(),
                cad_representation::SpaceSelection::Model,
                overlays,
            )
            .unwrap();
        controller
    }

    fn overlays_with(highlight: bool) -> OverlayInputs {
        OverlayInputs {
            visibility: OverlayVisibility {
                axes: false,
                grid: false,
                selection_highlight: highlight,
                ..OverlayVisibility::default()
            },
            viewport_bounds: viewport(100.0),
            grip_markers: vec![p(1.0, 1.0), p(2.0, 1.0)],
            // The marker is sized from the grip size and the view scale, so the
            // scene assembly needs a real 2D scale to emit a batch.
            grip_size: size(),
            grip_world_per_px: scale(0.1),
            ..OverlayInputs::default()
        }
    }

    #[test]
    fn the_scene_assembly_draws_grips_only_with_the_selection_highlight_flag() {
        let on = prepare(&overlays_with(true));
        let batches = grip_batches(on.ready.as_ref().unwrap());
        assert_eq!(batches.len(), 1, "one grip batch for the two handles");
        assert_eq!(batches[0].vertices.len(), 2 * 8);
        assert_eq!(batches[0].color, GRIP_MARKER_COLOR);

        // Grips are chrome on a selection, so the selection-highlight flag gates
        // them: with it off, a host that still feeds grips gets no batch.
        let off = prepare(&overlays_with(false));
        assert!(
            grip_batches(off.ready.as_ref().unwrap()).is_empty(),
            "no grip batch when the selection highlight is disabled"
        );
    }

    #[test]
    fn grip_markers_are_their_own_batch_above_the_highlight() {
        let scene = prepare(&overlays_with(true));
        let batch = grip_batches(scene.ready.as_ref().unwrap())[0];
        assert!(
            batch.draw_order > cad_scene::HIGHLIGHT_DRAW_ORDER,
            "a grip draws above the selection tint on the same entity"
        );
        assert!(
            batch.draw_order < BOX_SELECT_DRAW_ORDER,
            "a grip draws below the live box-selection band"
        );
        // A POINT marker batch is a separate draw order, not merged into this one.
        assert_ne!(batch.draw_order, POINT_MARKER_DRAW_ORDER);
    }
}
