//! Chunk-level view culling (backlog §P1).
//!
//! The three chunk builders already accumulate a world-space `f64` AABB while
//! they pack a chunk (used for their split heuristics). This module retains that
//! box on the uploaded chunk and tests it against the frame's own
//! [`FrameProjection`] once per frame, so an off-screen chunk's draws are skipped
//! and its vertex/triangle work is not charged to the page budget.
//!
//! # Unit of culling
//!
//! One **chunk**: an [`InstanceStream`](crate::InstanceStream) (instanced line
//! segments), a [`GpuMeshChunk`](crate::GpuMeshChunk) (merged mesh triangles) or
//! an [`ArcStream`](crate::ArcStream) (SDF conic instances). Every measured draw
//! is a coalesced run confined to one chunk, so culling a chunk removes whole
//! runs (see `docs/render-optimization-backlog.md` §P1).
//!
//! # Conservative by construction
//!
//! The predicate is one-sided: it culls only when the **padded** box is entirely
//! outside the view, so a chunk that could put any pixel on screen is always
//! kept. A non-finite, empty or inverted box is always visible (never culled).
//! An oversized source split across several chunks carries the **whole-batch**
//! AABB in every piece (conservative — every piece is kept while any part of the
//! batch is visible), and a chunk that mixes distant batches has a large box that
//! intersects almost any view, so it never culls. Both are deliberate.

#![allow(unused_imports, unused_macros)]
use crate::plan::FrameProjection;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::OrthoDepth;

    fn ortho(sx: f64, sy: f64, center: [f64; 3]) -> FrameProjection {
        FrameProjection::Ortho {
            sx,
            sy,
            center,
            z_plane: 0.0,
            depth: OrthoDepth::default(),
            world_per_px: 1.0 / sx.max(sy),
        }
    }

    /// A right-handed perspective looking down `-z` from `(0, 0, eye)` at a target
    /// `(0, 0, 0)`, `fov` radians, aspect `a`, near `n`, far `f`, in wgpu clip
    /// space (`z` in `[0, w]`). Column-major.
    fn perspective(eye: f32, fov: f32, aspect: f32, n: f32, f: f32) -> FrameProjection {
        let t = (fov * 0.5).tan();
        let a = f / (n - f);
        let b = (f * n) / (n - f);
        let vp = [
            [1.0 / (aspect * t), 0.0, 0.0, 0.0],
            [0.0, 1.0 / t, 0.0, 0.0],
            [0.0, 0.0, a, -1.0],
            [0.0, 0.0, b - a * eye, eye],
        ];
        FrameProjection::Perspective {
            vp,
            world_per_px: 1.0 / 64.0,
        }
    }

    fn box_at(cx: f64, cy: f64, half: f64) -> WorldAabb {
        WorldAabb {
            min: [cx - half, cy - half, -half],
            max: [cx + half, cy + half, half],
        }
    }

    #[test]
    fn ortho_culls_a_chunk_entirely_outside_and_keeps_one_inside() {
        // sx = sy = 1 -> visible world x,y in [-1, 1].
        let p = ortho(1.0, 1.0, [0.0, 0.0, 0.0]);
        let inside = build(p, 0.0, 0.0, [box_at(0.0, 0.0, 0.5)], [], []);
        assert_eq!((inside.kept(), inside.culled(), inside.total()), (1, 0, 1));

        let outside = build(p, 0.0, 0.0, [box_at(5.0, 5.0, 0.1)], [], []);
        assert_eq!(
            (outside.kept(), outside.culled(), outside.total()),
            (0, 1, 1)
        );
        assert!(outside.any_culled());
    }

    /// (a) The line pad: a chunk whose raw box misses the viewport but whose
    /// `3·wpp` band reaches into it must be kept.
    #[test]
    fn line_pad_keeps_a_chunk_whose_stroke_band_touches_the_view() {
        let p = ortho(1.0, 1.0, [0.0, 0.0, 0.0]);
        // Right edge at x = 1.0 (visible). A chunk whose raw box starts just past
        // it (min.x = 1.05) is culled with no pad...
        let raw = WorldAabb {
            min: [1.05, -0.1, -0.1],
            max: [1.5, 0.1, 0.1],
        };
        let without = build(p, 0.0, 0.0, [raw], [], []);
        assert_eq!(without.culled(), 1, "raw box is fully off-screen");
        // ...but kept once the 3·wpp stroke band reaches back across the edge.
        let wpp = 0.02; // 3·wpp = 0.06 >= 0.05.
        let with = build(p, wpp, wpp, [raw], [], []);
        assert_eq!(with.kept(), 1, "the stroke band touches the viewport");
    }

    /// (a) The arc pad: `2·wpp + 0.02·R` (upper-bounds `max(0.02·R, 2·wpp)`).
    #[test]
    fn arc_pad_uses_the_conic_radius_and_wpp() {
        let p = ortho(1.0, 1.0, [0.0, 0.0, 0.0]);
        // A full circle of radius R = 1 centered at x = 2.0: extent [1.0, 3.0] in
        // x, so the raw box already touches the view at x = 1.0. Move it out so
        // only the pad can save it.
        let r = 1.0f64;
        let center_x = 2.05;
        let aabb = WorldAabb {
            min: [center_x - r, -r, -r],
            max: [center_x + r, r, r],
        };
        // Raw box: [1.05, 3.05] -> off-screen (culled).
        assert_eq!(build(p, 0.0, 0.0, [], [], [aabb]).culled(), 1);
        // 0.02·R = 0.02 < 0.05 gap, so the radius term alone is not enough...
        // ...but the SDF fringe floor `2·wpp` (with wpp = 0.05) covers it.
        let arc = build(p, 0.0, 0.05, [], [], [aabb]);
        assert_eq!(arc.kept(), 1, "2·wpp fringe reaches the viewport");
        // And a radius large enough that 0.02·R alone closes the gap also keeps.
        let big = WorldAabb {
            min: [center_x - 10.0, -10.0, -10.0],
            max: [center_x + 10.0, 10.0, 10.0],
        };
        let arc_big = build(p, 0.0, 0.0, [], [], [big]);
        assert_eq!(arc_big.kept(), 1, "0.02·R closes the gap");
    }

    /// (b) Soundness, one-sided: for randomised boxes, a padded box that
    /// intersects the view is never culled.
    #[test]
    fn soundness_intersecting_chunks_are_never_culled() {
        let p = ortho(2.0, 2.0, [0.25, -0.5, 0.0]);
        // Deterministic pseudo-random sweep (no external RNG).
        let mut state = 0x1234_5678_9abc_def0u64;
        let mut next = || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((state >> 11) as f64) / ((1u64 << 53) as f64)
        };
        for _ in 0..2000 {
            let cx = (next() * 40.0) - 20.0;
            let cy = (next() * 40.0) - 20.0;
            let hx = next() * 2.0;
            let hy = next() * 2.0;
            let aabb = WorldAabb {
                min: [cx - hx, cy - hy, -1.0],
                max: [cx + hx, cy + hy, 1.0],
            };
            // Visible world x = center.x ± 1/sx = ±0.5; y = center.y ± 0.5.
            let vis = build(p, 0.0, 0.0, [aabb], [], []);
            let intersects = (0..2).all(|axis| {
                let (lo, hi) = (aabb.min[axis], aabb.max[axis]);
                let (c, half) = if axis == 0 { (0.25, 0.5) } else { (-0.5, 0.5) };
                hi >= c - half && lo <= c + half
            });
            if intersects {
                assert_eq!(
                    vis.kept(),
                    1,
                    "an intersecting chunk must never be culled: {aabb:?}"
                );
            }
        }
    }

    /// (c) Non-finite / inverted boxes are always visible.
    #[test]
    fn non_finite_and_inverted_boxes_are_never_culled() {
        let p = ortho(1.0, 1.0, [0.0, 0.0, 0.0]);
        let nan = WorldAabb::NEVER_CULLED;
        let inverted = WorldAabb {
            min: [10.0, 10.0, 10.0],
            max: [-10.0, -10.0, -10.0],
        };
        let inf = WorldAabb {
            min: [f64::NEG_INFINITY; 3],
            max: [f64::INFINITY; 3],
        };
        let cull = build(p, 0.0, 0.0, [nan, inverted, inf], [], []);
        assert_eq!(cull.kept(), 3);
        assert!(!cull.any_culled());
    }

    /// (c) An oversized chunk (a box spanning far past the view) is always kept.
    #[test]
    fn oversized_chunk_is_kept() {
        let p = ortho(1.0, 1.0, [0.0, 0.0, 0.0]);
        let huge = WorldAabb {
            min: [-1.0e9, -1.0e9, -1.0e9],
            max: [1.0e9, 1.0e9, 1.0e9],
        };
        let cull = build(p, 0.0, 0.0, [huge], [], []);
        assert_eq!(cull.kept(), 1);
    }

    /// (d) Counter contract: `kept + culled == total`.
    #[test]
    fn counters_partition_the_chunk_set() {
        let p = ortho(1.0, 1.0, [0.0, 0.0, 0.0]);
        let instance = [box_at(0.0, 0.0, 0.2), box_at(9.0, 0.0, 0.2)];
        let mesh = [
            box_at(0.0, 0.0, 0.2),
            box_at(0.0, 9.0, 0.2),
            box_at(0.0, 0.0, 0.2),
        ];
        let arc = [box_at(9.0, 9.0, 0.2)];
        let cull = build(p, 0.0, 0.0, instance, mesh, arc);
        assert_eq!(cull.total(), 6);
        assert_eq!(cull.kept() + cull.culled(), cull.total() as u64);
        assert_eq!(cull.culled(), 3);
        assert_eq!(cull.kept(), 3);
    }

    /// The identity mask never culls and reports every index visible.
    #[test]
    fn all_visible_mask_never_culls() {
        let cull = ChunkCull::all_visible();
        assert!(!cull.any_culled());
        assert_eq!(cull.total(), 0);
        assert!(cull.stream_visible(0));
        assert!(cull.stream_visible(999));
        assert!(cull.mesh_visible(5));
        assert!(cull.arc_visible(5));
    }

    /// Perspective: a box in front of the camera is kept; one behind it or far to
    /// the side is culled.
    #[test]
    fn perspective_culls_behind_and_off_axis_boxes() {
        // Eye at z = 5 looking toward -z; near 0.1, far 100, fov 90°.
        let p = perspective(5.0, std::f32::consts::FRAC_PI_2, 1.0, 0.1, 100.0);
        let front = WorldAabb {
            min: [-0.5, -0.5, -0.5],
            max: [0.5, 0.5, 0.5],
        };
        assert_eq!(build(p, 0.0, 0.0, [front], [], []).kept(), 1);
        // Behind the camera (z > eye): culled.
        let behind = WorldAabb {
            min: [-0.5, -0.5, 6.0],
            max: [0.5, 0.5, 7.0],
        };
        assert_eq!(build(p, 0.0, 0.0, [behind], [], []).culled(), 1);
        // Far off to the side at the target depth: culled.
        let aside = WorldAabb {
            min: [50.0, -0.5, -0.5],
            max: [51.0, 0.5, 0.5],
        };
        assert_eq!(build(p, 0.0, 0.0, [aside], [], []).culled(), 1);
    }

    /// (a) Perspective f32-margin: a box a hair past a clip plane would be culled
    /// without the margin but is kept once the f32-relative margin (covering the
    /// origin narrowing) is applied.
    #[test]
    fn perspective_f32_margin_keeps_a_grazing_box() {
        let p = perspective(5.0, std::f32::consts::FRAC_PI_2, 1.0, 0.1, 100.0);
        // At the target plane (z = 0, distance 5) the visible half-width is 5.
        // A flat box a hair past the right plane:
        let graze = WorldAabb {
            min: [5.0 + 5.0e-7, -0.01, 0.0],
            max: [5.0 + 6.0e-7, 0.01, 0.0],
        };
        let FrameProjection::Perspective { vp, .. } = p else {
            unreachable!("perspective helper")
        };
        assert!(
            !perspective_visible(&vp, graze.min, graze.max, 0.0),
            "without a margin the grazing box is culled"
        );
        let m = perspective_margin(graze.min, graze.max);
        assert!(
            perspective_visible(&vp, graze.min, graze.max, m),
            "the f32 margin covers the narrowing error"
        );
        // The margin grows with the coordinate magnitude.
        let big = perspective_margin([1.0e7; 3], [1.0e7 + 1.0; 3]);
        assert!(big > 1.0, "margin scales with magnitude: {big}");
    }
}
mod world_aabb;
pub(crate) use world_aabb::{
    axis_overlaps, build, class_visible, clip_planes, ortho_visible, perspective_margin,
    perspective_visible, ChunkCull, WorldAabb,
};
