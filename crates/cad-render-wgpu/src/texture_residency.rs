//! Texture residency and render-residency statistics (ADR-0114 P0/P1).
//!
//! This module is deliberately **pure**: it decides *which mip level* a texture
//! should reside at from a budget and a set of screen-space priorities, without
//! touching wgpu. The renderer executes the decision by recreating a texture at
//! the chosen level ([`crate::renderer_impl`]), so the policy is unit-testable
//! without a GPU.
//!
//! # Why a level, not a tile page
//!
//! ADR-0114 P1 starts with whole-texture mip levels: a texture built at
//! `mip_skip = s` stores only levels `s..`, so its footprint is roughly
//! `1 / 4^s` of the level-0 chain. The decoded RGBA source stays in
//! [`cad_resources::DecodedImage`] (already held by [`crate::GpuTexture`]); a
//! lower level is **never** written back as a permanent level-0 replacement.
//! When the view needs detail again the texture is rebuilt from the source at a
//! lower skip.
//!
//! # Budget
//!
//! The only budget authority stays [`crate::GpuBudget`]. Mesh textures get what
//! remains after a geometry/edge reserve:
//!
//! `reserve = max(384 MiB, cap / 8, measured non-mesh bytes)`
//!
//! The measured term is what keeps geometry and raster image textures alive;
//! the constants are the ADR's policy floor, not a hardware fact.

use cad_resources::ResourceKey;

/// Reserved budget floor for geometry/edges: **384 MiB** (ADR-0114 P1).
pub(crate) const GEOMETRY_RESERVE_FLOOR_BYTES: u64 = 384 * 1024 * 1024;

/// The texture budget target for mesh material textures.
///
/// `None` (no cap) means "no downgrade": the caller keeps level 0. The constant
/// reserve is `max(384 MiB, cap / 8)`, raised to the measured non-mesh bytes so
/// existing geometry/raster textures are never starved by the policy floor.
pub(crate) fn mesh_texture_budget_bytes(
    limit_bytes: Option<u64>,
    non_mesh_bytes: u64,
) -> Option<u64> {
    let limit = limit_bytes?;
    let floor = GEOMETRY_RESERVE_FLOOR_BYTES.max(limit / 8);
    let reserve = non_mesh_bytes.max(floor);
    Some(limit.saturating_sub(reserve))
}

/// Bytes of a texture chain starting at `mip_skip`.
///
/// This is the same arithmetic as
/// [`crate::renderer_impl::mipped_rgba8_bytes`], applied to the reduced base
/// dimensions. It is the pre-flight request used before a texture is created, so
/// a skipped level cannot be admitted against a level-0 price.
pub(crate) fn chain_bytes_at_skip(width: u32, height: u32, mip_skip: u32) -> u64 {
    let skip = mip_skip.min(31);
    let mut w = (width >> skip).max(1);
    let mut h = (height >> skip).max(1);
    let mut total = 0u64;
    loop {
        total = total.saturating_add(u64::from(w) * u64::from(h) * 4);
        if w == 1 && h == 1 {
            break;
        }
        w = (w / 2).max(1);
        h = (h / 2).max(1);
    }
    total
}

/// The largest useful skip for a texture (the level that is `1 x 1`).
pub(crate) fn max_mip_skip(width: u32, height: u32) -> u32 {
    let mut w = width.max(1);
    let mut h = height.max(1);
    let mut skip = 0u32;
    while w > 1 || h > 1 {
        w = (w / 2).max(1);
        h = (h / 2).max(1);
        skip += 1;
    }
    skip
}

/// One texture-map entry the policy can downgrade.
///
/// A key used as both a colour map and a PBR data map appears twice: the two
/// GPU textures are independent allocations with independent roles.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ResidencyEntry {
    pub(crate) key: ResourceKey,
    /// `true` for a base-colour/emissive (sRGB) map, `false` for PBR data.
    pub(crate) colour: bool,
    pub(crate) width: u32,
    pub(crate) height: u32,
    /// Screen-space priority: projected area (pixels²) times texel count, taken
    /// over every batch that references the key. Higher is more important.
    pub(crate) priority: f64,
}

impl ResidencyEntry {
    fn bytes_at(&self, skip: u32) -> u64 {
        chain_bytes_at_skip(self.width, self.height, skip)
    }

    fn max_skip(&self) -> u32 {
        max_mip_skip(self.width, self.height)
    }
}

/// The chosen residency for one entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ResidencyChoice {
    /// Reside at this level (0 = full resolution).
    Level(u32),
    /// Not resident: even the lowest chain does not fit. The draw falls back to
    /// the material colour and the key is reported (`render.texture.fallback`).
    Fallback,
}

/// How much a whole plan costs and how many entries were downgraded/dropped.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct ResidencyPlan {
    pub(crate) choices: Vec<ResidencyChoice>,
    pub(crate) bytes: u64,
    pub(crate) downgraded: usize,
    pub(crate) fallbacks: usize,
}

/// Allocate a skip level to every entry, highest priority first.
///
/// With no budget (`None`) every entry stays at level 0. Otherwise each entry
/// takes the lowest skip that still fits the remaining budget; when even the
/// `1 x 1` chain does not fit it is a named fallback rather than a silently
/// shrunk texture. The greedy order is the whole point: a large, visible texture
/// keeps its detail while distant ones drop to coarse levels.
pub(crate) fn plan_residency(entries: &[ResidencyEntry], budget: Option<u64>) -> ResidencyPlan {
    let mut plan = ResidencyPlan {
        choices: vec![ResidencyChoice::Level(0); entries.len()],
        ..ResidencyPlan::default()
    };
    let Some(mut remaining) = budget else {
        for entry in entries {
            plan.bytes = plan.bytes.saturating_add(entry.bytes_at(0));
        }
        return plan;
    };
    let mut order: Vec<usize> = (0..entries.len()).collect();
    // Descending priority, then key/dimension for determinism.
    order.sort_by(|&a, &b| {
        let ea = &entries[a];
        let eb = &entries[b];
        eb.priority
            .total_cmp(&ea.priority)
            .then_with(|| ea.key.as_str().cmp(eb.key.as_str()))
            .then_with(|| (ea.colour, ea.width, ea.height).cmp(&(eb.colour, eb.width, eb.height)))
    });
    for index in order {
        let entry = &entries[index];
        let max_skip = entry.max_skip();
        let mut chosen = None;
        for skip in 0..=max_skip {
            let bytes = entry.bytes_at(skip);
            if bytes <= remaining {
                chosen = Some((skip, bytes));
                break;
            }
        }
        match chosen {
            Some((skip, bytes)) => {
                plan.choices[index] = ResidencyChoice::Level(skip);
                plan.bytes = plan.bytes.saturating_add(bytes);
                remaining = remaining.saturating_sub(bytes);
                if skip > 0 {
                    plan.downgraded += 1;
                }
            }
            None => {
                plan.choices[index] = ResidencyChoice::Fallback;
                plan.fallbacks += 1;
            }
        }
    }
    plan
}

/// Visible screen area (pixels²) of a world AABB, as a priority proxy.
///
/// Orthographic projection is exact (`extent / world_per_px`); perspective uses
/// the projection's world-units-per-pixel at the target, so it is an estimate —
/// good enough to rank textures, never claimed as a pixel measurement. Off-screen
/// boxes are zero rather than negative or guessed.
pub(crate) fn screen_area_px(projection: crate::FrameProjection, aabb: crate::WorldAabb) -> f64 {
    let finite = aabb
        .min
        .iter()
        .chain(aabb.max.iter())
        .all(|v| v.is_finite());
    if !finite {
        return 0.0;
    }
    if !crate::class_visible(projection, aabb, 0.0) {
        return 0.0;
    }
    let wpp = projection.world_per_px();
    if !wpp.is_finite() || wpp <= 0.0 {
        return 0.0;
    }
    let dx = (aabb.max[0] - aabb.min[0]).abs();
    let dy = (aabb.max[1] - aabb.min[1]).abs();
    (dx / wpp) * (dy / wpp)
}

/// Renderer-owned residency bookkeeping (not part of the public report).
#[derive(Debug, Default)]
pub(crate) struct ResidencyState {
    /// The last counters published by [`Renderer::refresh_residency_stats`].
    pub(crate) stats: RenderResidencyStats,
    /// Hash of the last view a texture-level plan was computed for. `None`
    /// forces a re-plan (a fresh upload or a device rebuild).
    pub(crate) last_view: Option<u64>,
    /// Texture rebuilds still queued (bounded per frame).
    pub(crate) pending_rebuilds: u64,
    /// Keys that could not fit even a `1 x 1` chain at the last plan. They draw
    /// untextured and are reported, never silently sampled from a placeholder.
    pub(crate) fallback_keys: std::collections::BTreeSet<ResourceKey>,
    /// The mesh-texture budget target the last plan used (`None` = uncapped).
    pub(crate) texture_budget_bytes: Option<u64>,
    /// Cumulative source decodes performed on cache misses (ADR-0114 P1b).
    pub(crate) decode_bytes: u64,
    pub(crate) decode_count: u64,
}

/// Render-residency counters (ADR-0114 P0/D2).
///
/// Every value comes from real state: GPU-resident texture handles, the chosen
/// mip skip, and the renderer's own line/edge accounting. It is a diagnostics
/// snapshot, not a new authoritative budget.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RenderResidencyStats {
    /// Mesh material textures currently resident on the GPU.
    pub texture_keys_resident: u64,
    /// Resident textures above level 0 (their `mip_skip > 0`).
    pub texture_keys_downgraded: u64,
    /// Sum of every resident mesh texture's `mip_skip`.
    pub texture_mip_skip_sum: u64,
    /// Bytes the resident mesh texture handles occupy on the GPU.
    pub texture_bytes_resident: u64,
    /// The mesh-texture budget target the plan used, when a budget is in force.
    pub texture_budget_bytes: Option<u64>,
    /// Keys that could not fit even a `1 x 1` chain and draw without a texture.
    pub texture_fallbacks: u64,
    /// Still-queued texturelevel rebuilds (not a failure).
    pub pending_texture_rebuilds: u64,
    /// Resident render line segments this frame (stored edges plus derived mesh
    /// boundary/overlay lines), before any LOD skip.
    pub edge_segments_total: u64,
    /// Segments skipped by the screen-space edge LOD this frame.
    pub edge_segments_skipped: u64,
    /// Estimated screen length of the skipped segments, in pixels.
    pub edge_pixels_skipped: u64,
    /// Mesh cluster-LOD counters (ADR-0114 P3); zero until that phase lands.
    pub mesh_clusters_total: u64,
    pub mesh_clusters_selected: u64,
    pub mesh_cluster_error_px: f64,
    /// Mesh triangles the selected levels actually submit (original when no LOD).
    pub mesh_triangles_selected: u64,
    /// `true` when native GPU cluster culling is active; `false` is the explicit
    /// CPU fallback (wasm/WebGL2 or no multi-draw feature), which draws the
    /// selected level whole rather than pretending the same path.
    pub mesh_cluster_culling: bool,
    /// Cumulative on-demand source decodes (ADR-0114 P1b).
    pub texture_decode_count: u64,
    /// Cumulative decoded RGBA bytes produced by those on-demand decodes.
    pub texture_decode_bytes: u64,
    /// Merged-chunk LOD (ADR-0114 P3b): selected triangles/clusters/error.
    pub mesh_chunk_triangles_selected: u64,
    pub mesh_chunk_clusters_total: u64,
    pub mesh_chunk_clusters_selected: u64,
    pub mesh_chunk_cluster_error_px: f64,
}

impl RenderResidencyStats {
    /// `true` when a texture was downgraded or dropped for budget reasons. The
    /// host may surface this as a status label; the detailed boundary stays in
    /// the internal docs.
    pub fn any_texture_degraded(&self) -> bool {
        self.texture_keys_downgraded > 0 || self.texture_fallbacks > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(key: &str, width: u32, height: u32, priority: f64) -> ResidencyEntry {
        ResidencyEntry {
            key: ResourceKey(key.to_string()),
            colour: true,
            width,
            height,
            priority,
        }
    }

    #[test]
    fn a_large_visible_texture_keeps_level_zero_and_a_small_one_drops() {
        let entries = vec![
            entry("big", 2048, 2048, 1_000_000.0),
            entry("small", 2048, 2048, 10.0),
        ];
        let full = chain_bytes_at_skip(2048, 2048, 0);
        // Enough for one whole chain plus a coarse second.
        let budget = full + chain_bytes_at_skip(2048, 2048, 6);
        let plan = plan_residency(&entries, Some(budget));
        assert_eq!(plan.choices[0], ResidencyChoice::Level(0));
        assert!(matches!(plan.choices[1], ResidencyChoice::Level(skip) if skip > 0));
        assert!(plan.bytes <= budget);
    }

    #[test]
    fn no_budget_means_level_zero_and_the_full_cost_is_reported() {
        let entries = vec![entry("a", 256, 256, 1.0)];
        let plan = plan_residency(&entries, None);
        assert_eq!(plan.choices, vec![ResidencyChoice::Level(0)]);
        assert_eq!(plan.bytes, chain_bytes_at_skip(256, 256, 0));
    }

    #[test]
    fn a_zero_budget_is_an_explicit_fallback_not_a_silent_shrink() {
        let entries = vec![entry("a", 64, 64, 1.0)];
        let plan = plan_residency(&entries, Some(0));
        assert_eq!(plan.choices, vec![ResidencyChoice::Fallback]);
        assert_eq!(plan.fallbacks, 1);
        assert_eq!(plan.bytes, 0);
    }

    #[test]
    fn chain_bytes_halve_until_the_last_level() {
        let full = chain_bytes_at_skip(512, 512, 0);
        let one = chain_bytes_at_skip(512, 512, 1);
        let last = chain_bytes_at_skip(512, 512, max_mip_skip(512, 512));
        assert!(full > one && one > last);
        assert_eq!(last, 4, "a 1x1 RGBA texture is one texel");
    }

    #[test]
    fn skip_clamps_at_the_one_pixel_level() {
        let max = max_mip_skip(32, 8);
        assert_eq!(chain_bytes_at_skip(32, 8, max), 4);
        assert_eq!(chain_bytes_at_skip(32, 8, max + 5), 4);
    }
}
