//! The pointer cursor overlay: a viewport-spanning crosshair with a square
//! pickbox at the intersection (the AutoCAD "crosshair + pickbox" affordance).
//!
//! The CAD partition is a native surface no DOM overlay can draw on (ADR-0014
//! §5, ADR-0002), so the crosshair is drawn through the renderer's transient
//! overlay — the same pure, non-mutating pipeline the snap hints and tool
//! previews use. It never writes the database, the revision or the history, and
//! under ADR 0028 it does not even enter scene preparation/publication: a moved
//! cursor only re-feeds this geometry to the renderer's transient buffer.
//!
//! The crosshair spans the view through the cursor as two world-space lines
//! (derived from [`OverlayInputs::viewport_bounds`]): the **total** span is the
//! configured percentage of the viewport dimension, split into two equal arms
//! about the cursor and clipped at the viewport edges (the AutoCAD `CURSORSIZE`
//! semantics). The default `5` is AutoCAD's own initial value; `100` reproduces
//! the historical full-viewport crosshair exactly. The pickbox is a square
//! centred on the cursor whose **half-side** equals the configured pickbox size
//! (the effective `view.pickbox.sizePixels`, which the configuration maps onto
//! [`cad_domain::TolerancePolicy::pickbox_logical_pixels`], the AutoCAD
//! `PICKBOX` analogue this project's click predicate uses) converted to world
//! units by the current view scale, so the box circumscribes the region a click
//! can actually hit. The crosshair size never changes it.
//!
//! The whole geometry is bounded: two crosshair segments (up to the full view
//! extent at 100 %) plus, when the view scale is usable, four closed pickbox
//! segments (at most [`cad_scene::MAX_TRANSIENT_CURSOR_SEGMENTS`]). The geometry
//! is consumed by the renderer's transient overlay (ADR 0028); it is not a
//! committed scene batch.

#![allow(unused_imports, unused_macros)]
use super::*;

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64) -> Point3 {
        Point3 { x, y, z: 0.0 }
    }

    fn view() -> Option<(Point3, Point3)> {
        Some((p(-50.0, -30.0), p(50.0, 30.0)))
    }

    pub(crate) fn geometry(
        cursor: Option<Point3>,
        scale: Option<f64>,
        pickbox: f64,
        percent: u32,
    ) -> cad_scene::TransientCursor {
        cursor_geometry(cursor, view(), scale, pickbox, percent)
            .expect("a valid 2D cursor has transient geometry")
    }

    /// World-space `(x, y)` of the `vertex`-th flattened endpoint (the old batch
    /// vertex order: crosshair pair, pair, then the pickbox pairs).
    fn endpoint(geometry: &cad_scene::TransientCursor, vertex: usize) -> [f64; 2] {
        let point = geometry.segments[vertex / 2][vertex % 2];
        [point.x, point.y]
    }

    /// The world-space half-extent of the pickbox: half of its X span (segments
    /// 2..6 are the four sides).
    fn pickbox_half_extent(geometry: &cad_scene::TransientCursor) -> f64 {
        let xs: Vec<f64> = geometry
            .segments
            .iter()
            .skip(2)
            .flat_map(|segment| segment.iter().map(|point| point.x))
            .collect();
        (xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max)
            - xs.iter().cloned().fold(f64::INFINITY, f64::min))
            * 0.5
    }

    #[test]
    fn cursor_geometry_has_two_crosshair_and_four_pickbox_segments() {
        let cursor = geometry(Some(p(1.0, 2.0)), Some(0.5), 3.0, 100);
        assert_eq!(
            cursor.draw_order, CURSOR_DRAW_ORDER,
            "the transient sorts at the pointer order (preview < cursor < snap)"
        );
        let [r, g, b] = cad_scene::sanitize_color(CURSOR_COLOR);
        assert_eq!(cursor.color, [r, g, b, 1.0]);
        // Two crosshair segments + four pickbox sides, at most the bounded max.
        assert_eq!(cursor.segments.len(), 6);
        assert!(cursor.segments.len() <= cad_scene::MAX_TRANSIENT_CURSOR_SEGMENTS);
        assert!(cursor
            .segments
            .iter()
            .flatten()
            .all(|point| point.x.is_finite() && point.y.is_finite() && point.z == 0.0));
    }

    #[test]
    fn the_crosshair_spans_the_view_rectangle_through_the_cursor() {
        let cursor = geometry(Some(p(1.0, 2.0)), Some(0.5), 3.0, 100);
        // Horizontal line: x spans the view, y is the cursor's.
        assert!((endpoint(&cursor, 0)[0] - -50.0).abs() < 1e-6);
        assert!((endpoint(&cursor, 1)[0] - 50.0).abs() < 1e-6);
        assert!((endpoint(&cursor, 0)[1] - 2.0).abs() < 1e-6);
        assert!((endpoint(&cursor, 1)[1] - 2.0).abs() < 1e-6);
        // Vertical line: y spans the view, x is the cursor's.
        assert!((endpoint(&cursor, 2)[1] - -30.0).abs() < 1e-6);
        assert!((endpoint(&cursor, 3)[1] - 30.0).abs() < 1e-6);
        assert!((endpoint(&cursor, 2)[0] - 1.0).abs() < 1e-6);
        assert!((endpoint(&cursor, 3)[0] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_hundred_percent_crosshair_keeps_the_historical_full_view_extents() {
        // Pinned: the historical crosshair spanned `min..max` for both axes and
        // must stay bit-identical at 100 %, independent of the cursor position.
        for cursor in [p(1.0, 2.0), p(-49.0, 29.0), p(0.0, 0.0)] {
            let geometry = geometry(Some(cursor), Some(0.5), 3.0, 100);
            assert_eq!(endpoint(&geometry, 0), [-50.0, cursor.y]);
            assert_eq!(endpoint(&geometry, 1), [50.0, cursor.y]);
            assert_eq!(endpoint(&geometry, 2), [cursor.x, -30.0]);
            assert_eq!(endpoint(&geometry, 3), [cursor.x, 30.0]);
        }
    }

    #[test]
    fn a_half_crosshair_spans_half_the_viewport_symmetrically() {
        let cursor = geometry(Some(p(1.0, 2.0)), Some(0.5), 3.0, 50);
        // Total span is 50 % of the 100-unit view width: 25 units per arm around
        // the cursor's x = 1, i.e. -24..26.
        assert!((endpoint(&cursor, 0)[0] - -24.0).abs() < 1e-6);
        assert!((endpoint(&cursor, 1)[0] - 26.0).abs() < 1e-6);
        assert!(((endpoint(&cursor, 1)[0] - endpoint(&cursor, 0)[0]) - 50.0).abs() < 1e-6);
        // The 60-unit view height gives a 30-unit total span: 15 per arm around
        // y = 2 -> -13..17.
        assert!((endpoint(&cursor, 2)[1] - -13.0).abs() < 1e-6);
        assert!((endpoint(&cursor, 3)[1] - 17.0).abs() < 1e-6);
        assert!(((endpoint(&cursor, 3)[1] - endpoint(&cursor, 2)[1]) - 30.0).abs() < 1e-6);
        // Equal arms on each axis (cursor x = 1 is not the view centre).
        assert!((endpoint(&cursor, 1)[0] - 1.0 - (1.0 - endpoint(&cursor, 0)[0])).abs() < 1e-6);
        assert!((endpoint(&cursor, 3)[1] - 2.0 - (2.0 - endpoint(&cursor, 2)[1])).abs() < 1e-6);
        // The centre is unchanged and the pickbox is untouched.
        assert!((endpoint(&cursor, 0)[1] - 2.0).abs() < 1e-6);
        assert!((endpoint(&cursor, 2)[0] - 1.0).abs() < 1e-6);
        assert_eq!(cursor.segments.len(), 6);
    }

    #[test]
    fn the_default_crosshair_percent_is_five_percent_of_the_viewport() {
        assert_eq!(DEFAULT_CROSSHAIR_PERCENT, 5);
        let cursor = geometry(Some(p(1.0, 2.0)), Some(0.5), 3.0, DEFAULT_CROSSHAIR_PERCENT);
        // 5 % of the 100-unit view width is a 5-unit total span: 2.5 per arm.
        assert!((endpoint(&cursor, 0)[0] - -1.5).abs() < 1e-6);
        assert!((endpoint(&cursor, 1)[0] - 3.5).abs() < 1e-6);
        assert!(((endpoint(&cursor, 1)[0] - endpoint(&cursor, 0)[0]) - 5.0).abs() < 1e-6);
        // 5 % of the 60-unit height is a 3-unit total span: 1.5 per arm.
        assert!((endpoint(&cursor, 2)[1] - 0.5).abs() < 1e-6);
        assert!((endpoint(&cursor, 3)[1] - 3.5).abs() < 1e-6);
        assert!(((endpoint(&cursor, 3)[1] - endpoint(&cursor, 2)[1]) - 3.0).abs() < 1e-6);
    }

    #[test]
    fn an_off_centre_cursor_keeps_equal_arms_until_an_edge_clips_one() {
        // 20 % of the 100-unit width is a 10-unit arm on each side. The old
        // per-arm reading would have produced 12 left / 8 right at x = 10.
        let equal = geometry(Some(p(10.0, 2.0)), Some(0.5), 3.0, 20);
        assert!((endpoint(&equal, 0)[0] - 0.0).abs() < 1e-6);
        assert!((endpoint(&equal, 1)[0] - 20.0).abs() < 1e-6);
        assert!((endpoint(&equal, 1)[0] - 10.0 - (10.0 - endpoint(&equal, 0)[0])).abs() < 1e-6);

        // Near the right edge the right arm is clipped at max (25 requested, 5
        // available); the left arm keeps its full 25 units and nothing exceeds
        // the viewport.
        let clipped = geometry(Some(p(45.0, 28.0)), Some(0.5), 3.0, 50);
        assert!((endpoint(&clipped, 0)[0] - 20.0).abs() < 1e-6);
        assert!((endpoint(&clipped, 1)[0] - 50.0).abs() < 1e-6);
        assert!((endpoint(&clipped, 2)[1] - 13.0).abs() < 1e-6);
        assert!((endpoint(&clipped, 3)[1] - 30.0).abs() < 1e-6);
    }

    #[test]
    fn a_one_percent_crosshair_is_a_minimal_symmetric_cross() {
        let cursor = geometry(Some(p(1.0, 2.0)), Some(0.5), 3.0, 1);
        // 1 % of 100 is 1 unit total: 0.5 per arm around x = 1.
        assert!((endpoint(&cursor, 0)[0] - 0.5).abs() < 1e-6);
        assert!((endpoint(&cursor, 1)[0] - 1.5).abs() < 1e-6);
        // 1 % of 60 is 0.6 total: 0.3 per arm around y = 2.
        assert!((endpoint(&cursor, 2)[1] - 1.7).abs() < 1e-6);
        assert!((endpoint(&cursor, 3)[1] - 2.3).abs() < 1e-6);
        // Still a real cross through the cursor, with the unchanged pickbox.
        assert!((endpoint(&cursor, 0)[1] - 2.0).abs() < 1e-6);
        assert!((endpoint(&cursor, 2)[0] - 1.0).abs() < 1e-6);
        assert_eq!(cursor.segments.len(), 6);
    }

    #[test]
    fn an_out_of_range_percent_is_floored_to_one_and_capped_at_full_view() {
        // The configuration/settings layer rejects these; this pure helper only
        // guarantees it never emits a zero-length line. `0` floors at 1 %, while
        // `101`/`u32::MAX` resolve to the exact full viewport.
        let one = geometry(Some(p(1.0, 2.0)), Some(0.5), 3.0, 1);
        let zero = geometry(Some(p(1.0, 2.0)), Some(0.5), 3.0, 0);
        for vertex in 0..4 {
            assert_eq!(endpoint(&zero, vertex), endpoint(&one, vertex));
        }
        for percent in [101, u32::MAX] {
            let cursor = geometry(Some(p(1.0, 2.0)), Some(0.5), 3.0, percent);
            assert_eq!(endpoint(&cursor, 0), [-50.0, 2.0]);
            assert_eq!(endpoint(&cursor, 1), [50.0, 2.0]);
            assert_eq!(endpoint(&cursor, 2), [1.0, -30.0]);
            assert_eq!(endpoint(&cursor, 3), [1.0, 30.0]);
        }
    }

    #[test]
    fn the_pickbox_half_side_is_the_pick_tolerance_times_the_scale() {
        let policy = cad_domain::TolerancePolicy::default();
        let scale = 0.5;
        let cursor = geometry(Some(p(1.0, 2.0)), Some(scale), 3.0, 100);
        let expected = policy.pickbox_logical_pixels * scale;
        let half = pickbox_half_extent(&cursor);
        assert!(
            (half - expected).abs() < 1e-6,
            "the pickbox half-side must be PICKBOX × scale: {half} vs {expected}"
        );
        // The box is centred on the cursor.
        let xs: Vec<f64> = cursor
            .segments
            .iter()
            .skip(2)
            .flat_map(|segment| segment.iter().map(|point| point.x))
            .collect();
        let center = (xs.iter().cloned().fold(f64::INFINITY, f64::min)
            + xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max))
            * 0.5;
        assert!(
            (center - 1.0).abs() < 1e-6,
            "the box is centred on the cursor"
        );
    }

    #[test]
    fn the_pickbox_size_is_the_configured_pixel_count_with_the_pinned_geometry() {
        let scale = 0.5;
        let three = geometry(Some(p(1.0, 2.0)), Some(scale), 3.0, 100);
        let half_three = pickbox_half_extent(&three);
        assert_eq!(
            half_three, 1.5,
            "the default pickbox half-side must stay bit-identical: {half_three}"
        );

        let six = geometry(Some(p(1.0, 2.0)), Some(scale), 6.0, 100);
        let half_six = pickbox_half_extent(&six);
        assert_eq!(half_six, 3.0, "6 px must be exactly double the 3 px box");
        assert_eq!(half_six / half_three, 2.0);

        let one = geometry(Some(p(1.0, 2.0)), Some(scale), 1.0, 100);
        let half_one = pickbox_half_extent(&one);
        assert_eq!(half_one, 0.5, "1 px at scale 0.5 is a 0.5-unit half-side");
        assert!(half_one > 0.0 && half_one < half_three);

        // The crosshair is untouched by the pickbox size: its four crosshair
        // endpoints span the view rectangle exactly at 100 %.
        for cursor in [&one, &three, &six] {
            assert_eq!(endpoint(cursor, 0), [-50.0, 2.0]);
            assert_eq!(endpoint(cursor, 1), [50.0, 2.0]);
            assert_eq!(endpoint(cursor, 2), [1.0, -30.0]);
            assert_eq!(endpoint(cursor, 3), [1.0, 30.0]);
        }
    }

    #[test]
    fn an_invalid_pickbox_size_omits_the_box_instead_of_fabricating_one() {
        for pixels in [0.0, -3.0, f64::NAN, f64::INFINITY] {
            let cursor = geometry(Some(p(1.0, 2.0)), Some(0.5), pixels, 100);
            assert_eq!(
                cursor.segments.len(),
                2,
                "no pickbox for an invalid size {pixels}"
            );
        }
    }

    #[test]
    fn a_degenerate_scale_omits_the_pickbox_but_keeps_the_crosshair() {
        for scale in [
            None,
            Some(0.0),
            Some(-1.0),
            Some(f64::NAN),
            Some(f64::INFINITY),
        ] {
            let cursor = geometry(Some(p(0.0, 0.0)), scale, 3.0, 100);
            assert_eq!(
                cursor.segments.len(),
                2,
                "no pickbox for a degenerate scale {scale:?}"
            );
        }
    }

    #[test]
    fn cursor_geometry_is_absent_without_a_cursor_or_a_valid_view() {
        assert!(cursor_geometry(None, view(), Some(0.5), 3.0, 100).is_none());
        // A 3D view has no planar view rectangle.
        assert!(cursor_geometry(Some(p(0.0, 0.0)), None, Some(0.5), 3.0, 100).is_none());
        // Degenerate rectangles are not a valid view.
        for bounds in [
            Some((p(1.0, 0.0), p(1.0, 0.0))),
            Some((p(5.0, 0.0), p(0.0, 1.0))),
            Some((p(0.0, 5.0), p(1.0, 0.0))),
        ] {
            assert!(cursor_geometry(Some(p(0.0, 0.0)), bounds, Some(0.5), 3.0, 100).is_none());
        }
        // A non-finite cursor or bound is refused.
        assert!(cursor_geometry(
            Some(Point3 {
                x: f64::NAN,
                y: 0.0,
                z: 0.0
            }),
            view(),
            Some(0.5),
            3.0,
            100
        )
        .is_none());
        assert!(cursor_geometry(
            Some(p(0.0, 0.0)),
            Some((p(f64::NEG_INFINITY, 0.0), p(1.0, 1.0))),
            Some(0.5),
            3.0,
            100
        )
        .is_none());
    }

    /// Deterministic LCG fuzz: whatever the inputs, the geometry is bounded by
    /// `MAX_TRANSIENT_CURSOR_SEGMENTS` and every emitted coordinate is finite.
    #[test]
    fn cursor_geometry_is_always_bounded_and_finite() {
        let mut state = 0x9E37_79B9u32;
        let mut next = move || {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            state
        };
        for _ in 0..2000 {
            let coord = |next: &mut dyn FnMut() -> u32| (f64::from(next() % 2000) - 1000.0) / 10.0;
            let cursor = p(coord(&mut next), coord(&mut next));
            let (x0, y0) = (coord(&mut next), coord(&mut next));
            let (mut x1, mut y1) = (coord(&mut next), coord(&mut next));
            // Deliberately let some rectangles be degenerate.
            if next() % 4 != 0 {
                x1 = x1.max(x0 + 0.1);
                y1 = y1.max(y0 + 0.1);
            }
            let scale = match next() % 6 {
                0 => None,
                1 => Some(0.0),
                2 => Some(-1.0),
                3 => Some(f64::NAN),
                _ => Some(f64::from(next() % 100) / 10.0 + 0.01),
            };
            let pickbox = match next() % 6 {
                0 => 0.0,
                1 => -3.0,
                2 => f64::NAN,
                _ => f64::from(next() % 500) / 20.0,
            };
            let percent = match next() % 4 {
                0 => 0,
                1 => 101,
                2 => u32::MAX,
                _ => next() % 101,
            };
            if let Some(cursor) = cursor_geometry(
                Some(cursor),
                Some((p(x0, y0), p(x1, y1))),
                scale,
                pickbox,
                percent,
            ) {
                assert!(!cursor.segments.is_empty());
                assert!(
                    cursor.segments.len() <= cad_scene::MAX_TRANSIENT_CURSOR_SEGMENTS,
                    "bounded segment count"
                );
                assert!(
                    matches!(cursor.segments.len(), 2 | 6),
                    "crosshair (2) or crosshair + pickbox (6), got {}",
                    cursor.segments.len()
                );
                for [a, b] in &cursor.segments {
                    for point in [a, b] {
                        assert!(
                            point.x.is_finite() && point.y.is_finite() && point.z.is_finite(),
                            "finite geometry"
                        );
                    }
                }
                assert_eq!(cursor.draw_order, CURSOR_DRAW_ORDER);
            }
        }
    }
}
mod cursor_draw_order;
pub(crate) use cursor_draw_order::{crosshair_arms, is_finite, pickbox_half_side};
pub use cursor_draw_order::{
    cursor_geometry, CURSOR_COLOR, CURSOR_DRAW_ORDER, DEFAULT_CROSSHAIR_PERCENT,
};
