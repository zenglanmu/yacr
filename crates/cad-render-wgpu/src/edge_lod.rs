//! Screen-space edge/segment LOD (ADR-0114 P2).
//!
//! # What this is, and is not
//!
//! The authoritative stored edges stay in `cad-db` (`BodyDisplay.edges`), and
//! picking/snapping/measurement/export keep reading them. This module only
//! decides which **resident render batches** submit their line runs for one
//! frame. It works at batch granularity: when a batch's whole edge extent
//! projects below [`MIN_EDGE_PIXELS`] (or off-screen), that batch's line runs are
//! skipped. Edges inside a large on-screen batch remain full precision — a
//! per-segment split/repack is the documented next step (ADR-0114 P2), not
//! something this pass fakes.
//!
//! Every skipped count is real: the segment count comes from the resident
//! instance runs / legacy quad count, never an estimate of the stored model.

use crate::{class_visible, FrameProjection, GpuBatch};

/// A batch whose projected edge extent is below this many pixels is edge-LOD
/// hidden. The value is deliberately small: a visible dot at one pixel is still
/// drawn; a fully sub-pixel edge set is not.
pub(crate) const MIN_EDGE_PIXELS: f64 = 0.75;

/// A batch must own at least this many segments before the size heuristic is
/// applied. Hiding a single sub-pixel line saves nothing and would make small
/// drawings (and their pixel-comparison contracts) depend on a rasterisation
/// rounding; the worthwhile load is many small segments.
pub(crate) const MIN_EDGE_BATCH_SEGMENTS: u64 = 256;

/// The frame's edge-LOD decision for every batch index.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct EdgeLodPlan {
    /// Per-batch line-run suppression (parallel to the resident batch list).
    pub(crate) hidden: Vec<bool>,
    /// Resident render line segments (stored edges plus derived boundary lines).
    pub(crate) total_segments: u64,
    /// Segments skipped by this plan.
    pub(crate) skipped_segments: u64,
    /// Estimated screen length of the skipped segments, in pixels.
    pub(crate) skipped_pixels: u64,
}

/// Number of independent line segments a resident batch owns.
fn segment_count(batch: &GpuBatch) -> u64 {
    let instanced: u64 = batch.instanced.iter().map(|run| u64::from(run.count)).sum();
    // `line_quad_count` is six vertices per anti-aliased segment.
    instanced.saturating_add(u64::from(batch.line_quad_count) / 6)
}

/// Projected extent (pixels) of a batch's edge AABB on the screen plane.
fn projected_extent_px(projection: FrameProjection, aabb: crate::WorldAabb) -> f64 {
    let wpp = projection.world_per_px();
    if !wpp.is_finite() || wpp <= 0.0 {
        return 0.0;
    }
    let finite = aabb
        .min
        .iter()
        .chain(aabb.max.iter())
        .all(|v| v.is_finite());
    if !finite {
        // An unprojectable box is never hidden by this heuristic.
        return f64::INFINITY;
    }
    let dx = (aabb.max[0] - aabb.min[0]).abs() / wpp;
    let dy = (aabb.max[1] - aabb.min[1]).abs() / wpp;
    dx.hypot(dy)
}

/// Whether one batch's line runs are hidden this frame.
///
/// A batch with fewer than [`MIN_EDGE_BATCH_SEGMENTS`] segments is never hidden:
/// the saving is negligible and the visual contract (and its pixel tests) should
/// not depend on a single line's rasterisation rounding.
pub(crate) fn should_hide(segments: u64, extent_px: f64, off_screen: bool) -> bool {
    segments >= MIN_EDGE_BATCH_SEGMENTS && (off_screen || extent_px < MIN_EDGE_PIXELS)
}

/// Decide the frame's per-batch edge LOD.
pub(crate) fn plan_edge_lod(batches: &[GpuBatch], projection: FrameProjection) -> EdgeLodPlan {
    let mut plan = EdgeLodPlan {
        hidden: vec![false; batches.len()],
        ..EdgeLodPlan::default()
    };
    let wpp = projection.world_per_px();
    // The same stroke-band pad the chunk cull uses, so a segment whose quad
    // touches the viewport is not hidden as "off-screen".
    let pad = 3.0 * wpp + 1e-6;
    for (index, batch) in batches.iter().enumerate() {
        let segments = segment_count(batch);
        if segments == 0 {
            continue;
        }
        plan.total_segments = plan.total_segments.saturating_add(segments);
        // Converted/merged batches own no per-batch line geometry in `aabb`? They
        // do retain the batch AABB, which is the conservative box for its runs.
        let extent = projected_extent_px(projection, batch.aabb);
        let off_screen = !class_visible(projection, batch.aabb, pad);
        if !should_hide(segments, extent, off_screen) {
            continue;
        }
        plan.hidden[index] = true;
        plan.skipped_segments = plan.skipped_segments.saturating_add(segments);
        // A sub-pixel batch contributes at most ~one pixel per segment; report a
        // conservative upper bound, rounded up, so the number is never a
        // pretend-precise pixel measurement.
        let per_segment = extent.clamp(0.0, 1.0);
        plan.skipped_pixels = plan
            .skipped_pixels
            .saturating_add((per_segment * segments as f64).ceil() as u64);
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;

    const _: () = assert!(MIN_EDGE_PIXELS < 1.0);

    #[test]
    fn a_small_line_batch_is_never_hidden() {
        assert!(!should_hide(1, 0.0, true));
        assert!(!should_hide(MIN_EDGE_BATCH_SEGMENTS - 1, 0.0, true));
    }

    #[test]
    fn a_large_off_screen_batch_is_hidden_and_a_large_on_screen_one_is_kept() {
        assert!(should_hide(MIN_EDGE_BATCH_SEGMENTS, 10_000.0, true));
        assert!(!should_hide(MIN_EDGE_BATCH_SEGMENTS, 10_000.0, false));
    }

    #[test]
    fn a_large_sub_pixel_batch_is_hidden() {
        assert!(should_hide(
            MIN_EDGE_BATCH_SEGMENTS,
            MIN_EDGE_PIXELS * 0.5,
            false
        ));
    }
}
