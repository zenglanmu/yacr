#![allow(unused_imports, unused_macros)]
use super::*;

/// Whether the successor line batch `b` could be absorbed into the adjacent line
/// batch `a` by a representation-spanning merge: the combined vertex count stays
/// under the builder's 65,536 cap and every `b` vertex lies within the builder's
/// 8,192-unit local extent of `a`'s origin.
///
/// This is exactly the gate the within-representation predicate applies to a
/// successor fragment, so [`SceneAssemblyStats::adjacent_mergeable_line_pairs`]
/// is a realizable reduction rather than a loose style-only bound.
pub(crate) fn line_merge_extent_ok(a: &RenderBatch, b: &RenderBatch) -> bool {
    a.topology == RenderTopology::Lines
        && b.topology == RenderTopology::Lines
        // The predicate only merges opaque line batches (a transparent batch
        // keeps its own centroid-based depth key).
        && a.alpha == 1.0
        && a.vertices.len().saturating_add(b.vertices.len()) <= 65_536
        && b.vertices.iter().all(|v| {
            [
                b.local_origin.x + v[0] as f64 - a.local_origin.x,
                b.local_origin.y + v[1] as f64 - a.local_origin.y,
                b.local_origin.z + v[2] as f64 - a.local_origin.z,
            ]
            .iter()
            .all(|d| d.is_finite() && d.abs() <= 8192.0)
        })
}
/// Tally the adjacency hints in [`SceneAssemblyStats`] over adjacent emitted
/// batches. Each mergeable pair a representation-spanning merge joins removes
/// exactly one draw item, so the mergeable count is the draw reduction.
pub(crate) fn tally_adjacent_merge_candidates(
    batches: &[RenderBatch],
    stats: &mut SceneAssemblyStats,
) {
    for pair in batches.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        if !same_render_style(a, b) {
            continue;
        }
        stats.adjacent_same_style += 1;
        if a.draw_order == b.draw_order {
            if a.topology != b.topology {
                stats.adjacent_differing_by_topology += 1;
            } else if line_merge_extent_ok(a, b) {
                stats.adjacent_mergeable_line_pairs += 1;
            }
        } else if a.topology == b.topology {
            stats.adjacent_differing_by_draw_order += 1;
        }
    }
}
/// Database layouts with drawability verdicts; model space is always available.
pub fn layout_descriptors(database: &DrawingDatabase) -> Vec<LayoutDescriptor> {
    enumerate_layouts(database)
}
/// The document's active section plane as a renderer clip, if any.
///
/// A stored but paused plane (`active == false`) does not clip. A malformed
/// plane is impossible here: the database validates on every write/load.
pub(crate) fn section_clip(database: &DrawingDatabase) -> Option<ClipPlane> {
    let plane = database.section_plane().filter(|plane| plane.active)?;
    ClipPlane::new(plane.origin, plane.normal)
}
