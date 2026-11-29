//! Wipeout mask upload and draw (ADR 0022 C1/C2).
//!
//! A mask is not a geometry batch. It must hide what was painted before it, and
//! in a depth-tested single pass a later filled quad at the same world z is
//! rejected by the depth test (meshes compare `Less`, lines `LessEqual`, both
//! write depth). The renderer therefore owns a **final pass**:
//!
//! * `depth_compare: Always`, `depth_write_enabled: false` (see
//!   `Renderer::initialize_with_device`);
//! * the fragment colour is the renderer's clear colour for this frame
//!   ([`RenderTarget::clear_color`](crate::RenderTarget::clear_color), whose
//!   default is [`crate::CAD_CLEAR_COLOR`]), never a colour from the
//!   representation layer;
//! * the polygon is tessellated here with the same even-odd fill solid HATCH
//!   uses, so a concave boundary is filled exactly and the notch is not wiped.
//!
//! An **`inverted`** WIPEOUT (DXF clip mode Inside) masks everything *outside* its
//! boundary. The complement is expressed without a stencil by adding one more
//! ring to the same even-odd fill: a rectangle that covers the visible world rect
//! (plus a margin) and strictly contains the boundary. A point outside the
//! boundary is then crossed once (inside the ring) and is painted; a point inside
//! the boundary is crossed twice and stays visible. Because the ring depends on
//! the view, an inverted mask's geometry is built on its first frame and rebuilt
//! only when the view leaves the resident ring — never per frame on a steady
//! camera.
//!
//! Draw order between masks and geometry is deliberately "masks last" for this
//! slice (ADR 0022 D2): `draw_order` is not threaded to the representation layer,
//! so no interleaving is claimed.

#![allow(unused_imports, unused_macros)]
use super::*;

#[cfg(test)]
mod tests {
    use super::*;

    fn point(x: f64, y: f64) -> Point3 {
        Point3 { x, y, z: 0.0 }
    }

    /// The L outline used by the headless concave tests: bottom bar plus left bar.
    fn l_shape() -> Vec<Point3> {
        vec![
            point(-0.8, -0.8),
            point(0.2, -0.8),
            point(0.2, -0.1),
            point(-0.1, -0.1),
            point(-0.1, 0.2),
            point(-0.8, 0.2),
        ]
    }

    fn covers(triangles: &[[f64; 3]], x: f64, y: f64) -> bool {
        triangles.as_chunks::<3>().0.iter().any(|triangle| {
            let sign =
                |a: [f64; 3], b: [f64; 3]| (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]);
            let d1 = sign(triangle[0], triangle[1]);
            let d2 = sign(triangle[1], triangle[2]);
            let d3 = sign(triangle[2], triangle[0]);
            let has_neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
            let has_pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
            !(has_neg && has_pos)
        })
    }

    /// The ring the frame path would build for the 64x64 test view: view
    /// `[-1, 1]^2` unioned with the boundary bounds, then grown by the margin.
    fn enclosing_ring(polygon: &[Point3]) -> MaskCoverage {
        let view = MaskCoverage::new([-1.0, -1.0], [1.0, 1.0]);
        let required = view.union(MaskCoverage::boundary(polygon));
        let extent = (required.max[0] - required.min[0])
            .max(required.max[1] - required.min[1])
            .max(1.0);
        required.expanded(extent * MASK_RING_MARGIN)
    }

    #[test]
    fn concave_fill_covers_the_bars_and_not_the_notch() {
        let triangles = mask_fill(&l_shape()).expect("the L fills");
        assert!(
            covers(&triangles, -0.5, 0.0),
            "the left bar is inside the polygon"
        );
        assert!(
            covers(&triangles, 0.0, -0.5),
            "the bottom bar is inside the polygon"
        );
        assert!(
            !covers(&triangles, 0.05, 0.05),
            "the notch is outside the polygon and a fan would fill it"
        );
    }

    #[test]
    fn inverted_fill_is_the_complement_inside_the_ring() {
        let polygon = l_shape();
        let ring = enclosing_ring(&polygon);
        assert!(
            ring.contains(MaskCoverage::boundary(&polygon)),
            "the ring must strictly contain the boundary for even-odd nesting"
        );
        let triangles = inverted_mask_fill(&polygon, ring).expect("the L complement fills");
        // Inside the polygon: visible (covered twice, hence not filled).
        assert!(!covers(&triangles, -0.5, 0.0), "the left bar stays visible");
        assert!(
            !covers(&triangles, 0.0, -0.5),
            "the bottom bar stays visible"
        );
        // The notch is outside the polygon: wiped.
        assert!(
            covers(&triangles, 0.05, 0.05),
            "the notch is masked by the inverted fill"
        );
        // Far outside the polygon but inside the ring: wiped.
        assert!(covers(&triangles, 0.6, 0.6), "the outside is masked");
        assert!(
            covers(&triangles, -0.95, 0.95),
            "the viewport corner is masked"
        );
    }

    /// A boundary larger than the view (an inverted mask that surrounds the
    /// screen) must mask nothing visible: the ring is grown to contain it, so the
    /// frame's interior is covered twice and stays visible.
    #[test]
    fn inverted_fill_keeps_a_boundary_larger_than_the_view_clear() {
        let big = vec![
            point(-50.0, -50.0),
            point(50.0, -50.0),
            point(50.0, 50.0),
            point(-50.0, 50.0),
        ];
        let ring = enclosing_ring(&big);
        assert!(
            ring.contains(MaskCoverage::new([-50.0, -50.0], [50.0, 50.0])),
            "the ring must contain a boundary larger than the view"
        );
        let triangles = inverted_mask_fill(&big, ring).expect("the complement fills");
        assert!(
            !covers(&triangles, 0.0, 0.0),
            "the viewport inside a huge boundary stays visible"
        );
        assert!(
            covers(&triangles, 0.0, 60.0),
            "outside the huge boundary is masked"
        );
    }

    #[test]
    fn inverted_fill_without_a_containing_ring_still_needs_three_vertices() {
        assert!(inverted_mask_fill(
            &[point(0.0, 0.0), point(1.0, 0.0)],
            MaskCoverage::new([-1.0, -1.0], [1.0, 1.0])
        )
        .expect_err("two vertices have no area")
        .contains("fewer than three"));
    }

    #[test]
    fn orthographic_view_coverage_is_the_exact_visible_rect() {
        // 64x64 target at 2 world units across, centred on (0.5, -0.25).
        let projection = FrameProjection::Ortho {
            sx: 1.0,
            sy: 1.0,
            center: [0.5, -0.25, 0.0],
            z_plane: 0.0,
            depth: OrthoDepth::default(),
            world_per_px: 2.0 / 64.0,
        };
        let view = mask_view_coverage(projection, (64, 64), [0.5, -0.25, 0.0]);
        assert_eq!(
            view,
            MaskCoverage::new([-0.5, -1.25], [1.5, 0.75]),
            "the ortho view rect must be exact, not a guess"
        );
    }

    #[test]
    fn perspective_view_coverage_is_generous_around_the_camera() {
        let projection = FrameProjection::Perspective {
            vp: [[0.0; 4]; 4],
            world_per_px: 0.01,
        };
        let view = mask_view_coverage(projection, (64, 64), [10.0, -4.0, 2.0]);
        assert_eq!(view.min, [10.0 - 40.96, -4.0 - 40.96]);
        assert_eq!(view.max, [10.0 + 40.96, -4.0 + 40.96]);
        assert!(view.contains(MaskCoverage::new([9.0, -5.0], [11.0, -3.0])));
    }

    #[test]
    fn fill_uses_the_mean_boundary_z() {
        let mut polygon = l_shape();
        for (index, vertex) in polygon.iter_mut().enumerate() {
            vertex.z = index as f64;
        }
        let expected = (0..polygon.len()).map(|i| i as f64).sum::<f64>() / polygon.len() as f64;
        let triangles = mask_fill(&polygon).expect("the L fills");
        assert!(triangles.iter().all(|vertex| vertex[2] == expected));
        let inverted =
            inverted_mask_fill(&polygon, enclosing_ring(&polygon)).expect("the L complement fills");
        assert!(inverted.iter().all(|vertex| vertex[2] == expected));
    }

    #[test]
    fn degenerate_boundaries_are_refused_with_a_named_reason() {
        assert!(mask_fill(&[point(0.0, 0.0), point(1.0, 0.0)])
            .expect_err("two vertices have no area")
            .contains("fewer than three"));
        // A self-intersecting bowtie: the shared fill refuses it rather than
        // returning an approximate region.
        let bowtie = vec![
            point(0.0, 0.0),
            point(1.0, 1.0),
            point(1.0, 0.0),
            point(0.0, 1.0),
        ];
        let reason = mask_fill(&bowtie).expect_err("bowtie is self-intersecting");
        assert!(
            reason.contains("no usable ring")
                || reason.contains("degenerate")
                || reason.contains("self-intersecting"),
            "unexpected reason: {reason}"
        );
    }
}
mod mask_ring_margin;
mod write_mask_uniforms;
pub(crate) use mask_ring_margin::{
    draw_mask, framed_mask_slot_count, mask_draw_counts, mask_frame_quads, staged_mask,
    MASK_PERSPECTIVE_MARGIN, MASK_RING_MARGIN,
};
pub(crate) use write_mask_uniforms::{
    draw_mask_frame, fill_mask_rings, inverted_mask_fill, mask_fill, mask_view_coverage,
    write_mask_uniforms,
};
