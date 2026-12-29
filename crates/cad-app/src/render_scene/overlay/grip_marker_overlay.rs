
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
