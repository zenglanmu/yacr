#![allow(unused_imports, unused_macros)]
use super::*;

/// A world-space axis-aligned bounding box in the same `f64` coordinates the
/// chunk builders use. Stored, never mutated; the cull predicate pads it at test
/// time (padding is **never** baked into the stored box).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WorldAabb {
    pub(crate) min: [f64; 3],
    pub(crate) max: [f64; 3],
}
impl WorldAabb {
    /// A box that can never be culled: all-NaN fails the finite test below.
    #[cfg(test)]
    pub(crate) const NEVER_CULLED: WorldAabb = WorldAabb {
        min: [f64::NAN; 3],
        max: [f64::NAN; 3],
    };

    /// Every component finite.
    fn is_finite(&self) -> bool {
        self.min.iter().all(|c| c.is_finite()) && self.max.iter().all(|c| c.is_finite())
    }

    /// `min > max` on any axis (an empty/backwards box). A box with equal bounds
    /// is a point and is not inverted.
    fn is_inverted(&self) -> bool {
        (0..3).any(|axis| self.min[axis] > self.max[axis])
    }

    /// Largest half-extent across the three axes. For a full-circle conic AABB
    /// (side `2R` in the drawing plane) this is the conic radius `R`.
    fn max_half_extent(&self) -> f64 {
        (0..3)
            .map(|axis| (self.max[axis] - self.min[axis]) * 0.5)
            .fold(0.0, f64::max)
    }
}
/// Which chunk classes survive this frame's view test.
///
/// The identity mask ([`ChunkCull::all_visible`]) is empty and reports every
/// index visible, so the pick path can share the planners without ever culling.
pub(crate) struct ChunkCull {
    /// Per-class visibility bits (index = the class's chunk index).
    instance: Vec<bool>,
    mesh: Vec<bool>,
    arc: Vec<bool>,
    /// Total chunks culled this frame (across all three classes).
    culled: usize,
    /// Display-LOD policy: hide text-glyph batches this frame (camera motion).
    ///
    /// This is **not** a cull decision and never affects the pick path: the
    /// identity mask [`ChunkCull::all_visible`] keeps it `false`, and picking
    /// plans with that mask, so hidden text stays pickable. The planners read it
    /// only to charge zero work for glyph batches; [`EncodeEmitMask`] drops their
    /// draws.
    pub(crate) hide_text: bool,
    /// Per-batch screen-space edge LOD (ADR-0114 P2): a batch whose stored edge
    /// geometry projects to less than a pixel (or is fully off-screen) draws no
    /// line runs this frame. Empty on the identity/pick path.
    pub(crate) edge_lod_hidden: Vec<bool>,
    /// Stored line segments this frame's batch set would submit before the LOD.
    pub(crate) edge_segments_total: u64,
    /// Segments dropped by this frame's edge LOD.
    pub(crate) edge_segments_skipped: u64,
    /// Estimated screen length of the dropped segments, in pixels.
    pub(crate) edge_pixels_skipped: u64,
    /// Per-batch cluster-LOD level (`0` = original mesh, `n` = LOD level `n`).
    pub(crate) mesh_lod_levels: Vec<u8>,
    /// Original ~128-triangle clusters across the LOD batches.
    pub(crate) mesh_clusters_total: u64,
    /// Clusters in the selected levels this frame (scaled by triangle ratio).
    pub(crate) mesh_clusters_selected: u64,
    /// Largest projected error among the selected levels, in pixels.
    pub(crate) mesh_cluster_error_px: f64,
    /// Triangle count the selected levels actually submit (original when no LOD).
    pub(crate) mesh_triangles_selected: u64,
    /// Per-merged-chunk LOD level (`0` = original chunk).
    pub(crate) mesh_chunk_lod_levels: Vec<u8>,
    /// Triangles the selected chunk levels submit (original when level 0).
    pub(crate) mesh_chunk_triangles_selected: u64,
    /// Clusters across merged chunks and the selected levels.
    pub(crate) mesh_chunk_clusters_total: u64,
    pub(crate) mesh_chunk_clusters_selected: u64,
    pub(crate) mesh_chunk_cluster_error_px: f64,
}
impl ChunkCull {
    /// The identity mask: nothing is culled. Used by the pick path, which must
    /// keep planning/drawing every run of accepted batches (see `pick.rs`).
    pub(crate) fn all_visible() -> Self {
        ChunkCull {
            instance: Vec::new(),
            mesh: Vec::new(),
            arc: Vec::new(),
            culled: 0,
            hide_text: false,
            edge_lod_hidden: Vec::new(),
            edge_segments_total: 0,
            edge_segments_skipped: 0,
            edge_pixels_skipped: 0,
            mesh_lod_levels: Vec::new(),
            mesh_clusters_total: 0,
            mesh_clusters_selected: 0,
            mesh_cluster_error_px: 0.0,
            mesh_triangles_selected: 0,
            mesh_chunk_lod_levels: Vec::new(),
            mesh_chunk_triangles_selected: 0,
            mesh_chunk_clusters_total: 0,
            mesh_chunk_clusters_selected: 0,
            mesh_chunk_cluster_error_px: 0.0,
        }
    }

    /// Whether this batch's line runs are dropped by the edge LOD this frame.
    /// Out-of-range indices are visible (conservative).
    pub(crate) fn edge_batch_hidden(&self, index: usize) -> bool {
        self.edge_lod_hidden.get(index).copied().unwrap_or(false)
    }

    /// Install the edge-LOD mask and counters (ADR-0114 P2).
    pub(crate) fn with_edge_lod(
        mut self,
        hidden: Vec<bool>,
        total: u64,
        skipped: u64,
        pixels: u64,
    ) -> Self {
        self.edge_lod_hidden = hidden;
        self.edge_segments_total = total;
        self.edge_segments_skipped = skipped;
        self.edge_pixels_skipped = pixels;
        self
    }

    /// The cluster-LOD level selected for batch `index` (`0` = original).
    pub(crate) fn lod_level(&self, index: usize) -> u8 {
        self.mesh_lod_levels.get(index).copied().unwrap_or(0)
    }

    /// Install the frame's cluster-LOD selection and counters (ADR-0114 P3).
    pub(crate) fn with_mesh_lod(
        mut self,
        levels: Vec<u8>,
        clusters_total: u64,
        clusters_selected: u64,
        error_px: f64,
        triangles_selected: u64,
    ) -> Self {
        self.mesh_lod_levels = levels;
        self.mesh_clusters_total = clusters_total;
        self.mesh_clusters_selected = clusters_selected;
        self.mesh_cluster_error_px = error_px;
        self.mesh_triangles_selected = triangles_selected;
        self
    }

    /// The merged-chunk LOD level selected for chunk `index` (`0` = original).
    pub(crate) fn chunk_lod_level(&self, index: usize) -> u8 {
        self.mesh_chunk_lod_levels.get(index).copied().unwrap_or(0)
    }

    /// Install the frame's merged-chunk LOD selection and counters.
    pub(crate) fn with_chunk_lod(
        mut self,
        levels: Vec<u8>,
        triangles_selected: u64,
        clusters_total: u64,
        clusters_selected: u64,
        error_px: f64,
    ) -> Self {
        self.mesh_chunk_lod_levels = levels;
        self.mesh_chunk_triangles_selected = triangles_selected;
        self.mesh_chunk_clusters_total = clusters_total;
        self.mesh_chunk_clusters_selected = clusters_selected;
        self.mesh_chunk_cluster_error_px = error_px;
        self
    }

    /// Whether instance stream `index` survives. An out-of-range index is
    /// reported visible (conservative).
    pub(crate) fn stream_visible(&self, index: usize) -> bool {
        self.instance.get(index).copied().unwrap_or(true)
    }

    /// Whether merged mesh chunk `index` survives (out-of-range = visible).
    pub(crate) fn mesh_visible(&self, index: usize) -> bool {
        self.mesh.get(index).copied().unwrap_or(true)
    }

    /// Whether SDF conic stream `index` survives (out-of-range = visible).
    pub(crate) fn arc_visible(&self, index: usize) -> bool {
        self.arc.get(index).copied().unwrap_or(true)
    }

    /// Whether any chunk was culled this frame. Gates the accelerated pulled
    /// organisation: a pulled draw redraws whole streams/chunks, so it must not
    /// run while culling excluded any of them.
    pub(crate) fn any_culled(&self) -> bool {
        self.culled > 0
    }

    /// Test-only constructor: build a mask from explicit per-class visibility
    /// bits, deriving the culled count. Used by the page-plan differential test,
    /// which needs arbitrary masks without a projection or AABBs.
    #[cfg(test)]
    pub(crate) fn from_visibility(instance: Vec<bool>, mesh: Vec<bool>, arc: Vec<bool>) -> Self {
        let culled = instance.iter().filter(|v| !**v).count()
            + mesh.iter().filter(|v| !**v).count()
            + arc.iter().filter(|v| !**v).count();
        ChunkCull {
            instance,
            mesh,
            arc,
            culled,
            hide_text: false,
            edge_lod_hidden: Vec::new(),
            edge_segments_total: 0,
            edge_segments_skipped: 0,
            edge_pixels_skipped: 0,
            mesh_lod_levels: Vec::new(),
            mesh_clusters_total: 0,
            mesh_clusters_selected: 0,
            mesh_cluster_error_px: 0.0,
            mesh_triangles_selected: 0,
            mesh_chunk_lod_levels: Vec::new(),
            mesh_chunk_triangles_selected: 0,
            mesh_chunk_clusters_total: 0,
            mesh_chunk_clusters_selected: 0,
            mesh_chunk_cluster_error_px: 0.0,
        }
    }

    /// Test hook: keep every chunk visible while retaining the chunk counts, so
    /// the reporting still reflects the resident chunk set. Used by
    /// [`Renderer::set_view_culling`](crate::Renderer::set_view_culling) to render
    /// the unculled reference frame.
    pub(crate) fn force_all_visible(mut self) -> Self {
        self.instance.iter_mut().for_each(|visible| *visible = true);
        self.mesh.iter_mut().for_each(|visible| *visible = true);
        self.arc.iter_mut().for_each(|visible| *visible = true);
        self.culled = 0;
        self
    }

    /// Chunks kept (visible) this frame.
    pub(crate) fn kept(&self) -> u64 {
        (self.total() - self.culled) as u64
    }

    /// Chunks tested this frame (`kept() + culled == total()`).
    pub(crate) fn total(&self) -> usize {
        self.instance.len() + self.mesh.len() + self.arc.len()
    }

    /// Chunks culled this frame.
    #[cfg(test)]
    pub(crate) fn culled(&self) -> u64 {
        self.culled as u64
    }
}
/// Build the frame's chunk mask from the retained world AABBs.
///
/// `wpp_line` is the line class's ramp width in world units per pixel (the test
/// hook override when set, else the projection's real value); `wpp_arc` is the
/// projection's real value (the SDF conic class never uses the override). The
/// three slices are indexed by the resident chunk order.
pub(crate) fn build(
    projection: FrameProjection,
    wpp_line: f64,
    wpp_arc: f64,
    instance: impl IntoIterator<Item = WorldAabb>,
    mesh: impl IntoIterator<Item = WorldAabb>,
    arc: impl IntoIterator<Item = WorldAabb>,
) -> ChunkCull {
    let mut culled = 0usize;
    let mut instance_visible = Vec::new();
    for aabb in instance {
        // AA line quads expand by `half = wpp + max(2·wpp, 1e-6)` beyond the
        // segment endpoints (`shaders/line_instanced.wgsl:95-97`,
        // `line.wgsl:105-109`, `line_pulled.wgsl:131-133`), i.e. at most
        // `3·wpp_line`; the `1e-6` covers the tiny-`wpp` floor.
        // `lineweight` is carried but **not rasterized**
        // (`shaders/line_instanced.wgsl:123-124`, `GpuBatch.lineweight`), so it
        // contributes no pad term.
        let visible = class_visible(projection, aabb, 3.0 * wpp_line + 1e-6);
        if !visible {
            culled += 1;
        }
        instance_visible.push(visible);
    }
    let mut mesh_visible = Vec::new();
    for aabb in mesh {
        // Mesh triangles are rasterized at their exact vertices: no stroke/quad
        // expansion, so the epsilon alone.
        let visible = class_visible(projection, aabb, 1e-6);
        if !visible {
            culled += 1;
        }
        mesh_visible.push(visible);
    }
    let mut arc_visible = Vec::new();
    for aabb in arc {
        // SDF conic quads grow by `grow = 1 + max(0.02, 2·wpp_arc/r)` about the
        // center (`shaders/arc.wgsl:122-123`), i.e. the full-circle extent
        // expands by `max(0.02·R, 2·wpp_arc)`. `2·wpp_arc + 0.02·R`
        // upper-bounds that (over-padding is safe).
        let radius = aabb.max_half_extent();
        let visible = class_visible(
            projection,
            aabb,
            2.0 * wpp_arc + (0.02 * radius).max(0.0) + 1e-6,
        );
        if !visible {
            culled += 1;
        }
        arc_visible.push(visible);
    }
    ChunkCull {
        instance: instance_visible,
        mesh: mesh_visible,
        arc: arc_visible,
        culled,
        hide_text: false,
        edge_lod_hidden: Vec::new(),
        edge_segments_total: 0,
        edge_segments_skipped: 0,
        edge_pixels_skipped: 0,
        mesh_lod_levels: Vec::new(),
        mesh_clusters_total: 0,
        mesh_clusters_selected: 0,
        mesh_cluster_error_px: 0.0,
        mesh_triangles_selected: 0,
        mesh_chunk_lod_levels: Vec::new(),
        mesh_chunk_triangles_selected: 0,
        mesh_chunk_clusters_total: 0,
        mesh_chunk_clusters_selected: 0,
        mesh_chunk_cluster_error_px: 0.0,
    }
}
/// Whether `aabb` (padded by `pad` on every axis) intersects the view.
pub(crate) fn class_visible(projection: FrameProjection, aabb: WorldAabb, pad: f64) -> bool {
    if !aabb.is_finite() || aabb.is_inverted() {
        // Never cull a box the predicate cannot reason about.
        return true;
    }
    let min = [aabb.min[0] - pad, aabb.min[1] - pad, aabb.min[2] - pad];
    let max = [aabb.max[0] + pad, aabb.max[1] + pad, aabb.max[2] + pad];
    match projection {
        FrameProjection::Ortho { sx, sy, center, .. } => ortho_visible(sx, sy, center, min, max),
        FrameProjection::Perspective { vp, .. } => {
            // Perspective narrows the chunk origin to `f32` before the
            // view-projection (`FrameProjection::batch_matrix_f64`), so the
            // rendered world position can differ from the stored `f64` box by
            // ~ulp(origin). Pad by that relative error before the plane test.
            let margin = perspective_margin(min, max);
            perspective_visible(&vp, min, max, margin)
        }
    }
}
/// Exact `f64` 2-axis test in world space against the NDC cube of the ortho
/// projection.
///
/// `ndc_x = sx·(x − center.x)` (and likewise `y`); a box is visible iff its
/// `x`-range and its `y`-range each overlap `[-1, 1]`. **`z` is not tested**:
/// the ortho clip `z` is the frame's world-z band mapped onto the depth range
/// (`OrthoDepth` in `FrameProjection::batch_matrix_f64`), which already contains
/// every resident batch's z extent, and it is not a view-culling criterion for
/// the 2D view — testing it could wrongly cull geometry that projects inside.
pub(crate) fn ortho_visible(
    sx: f64,
    sy: f64,
    center: [f64; 3],
    min: [f64; 3],
    max: [f64; 3],
) -> bool {
    if !axis_overlaps(sx, min[0], max[0], center[0]) {
        return false;
    }
    if !axis_overlaps(sy, min[1], max[1], center[1]) {
        return false;
    }
    true
}
/// Whether `[lo, hi]` maps into an overlap of `[-1, 1]` under `ndc = scale·(x −
/// center)`. Robust to the sign of `scale` (the projection's scales are positive,
/// but the test does not assume it).
pub(crate) fn axis_overlaps(scale: f64, lo: f64, hi: f64, center: f64) -> bool {
    let a = scale * (lo - center);
    let b = scale * (hi - center);
    let (low, high) = if a <= b { (a, b) } else { (b, a) };
    high >= -1.0 && low <= 1.0
}
/// The f32-relative world-space margin for the perspective path: the origin is
/// narrowed to `f32`, so a stored `f64` coordinate can land ~`ulp(origin)` away.
/// `4×` the f32 epsilon times the largest coordinate is a safe upper bound.
pub(crate) fn perspective_margin(min: [f64; 3], max: [f64; 3]) -> f64 {
    let max_abs = min
        .iter()
        .chain(max.iter())
        .map(|c| c.abs())
        .fold(0.0, f64::max);
    4.0 * f64::from(f32::EPSILON) * max_abs
}
/// Six-plane frustum test for the perspective projection.
///
/// Each clip plane is a row combination of the view-projection; the box is culled
/// iff for some plane its **p-vertex** (the corner furthest along the plane
/// normal) is outside it — the exact axis-aligned box vs plane test. `margin`
/// expands the box before the test.
pub(crate) fn perspective_visible(
    vp: &[[f32; 4]; 4],
    min: [f64; 3],
    max: [f64; 3],
    margin: f64,
) -> bool {
    for (normal, offset) in clip_planes(vp) {
        // p-vertex: per axis, the bound that maximizes `normal · corner`.
        let mut p = [0.0f64; 3];
        for axis in 0..3 {
            p[axis] = if normal[axis] >= 0.0 {
                max[axis] + margin
            } else {
                min[axis] - margin
            };
        }
        let signed = normal[0] * p[0] + normal[1] * p[1] + normal[2] * p[2] + offset;
        if signed < 0.0 {
            // Entirely outside this plane: cull.
            return false;
        }
    }
    true
}
/// The six clip planes in world space as `(normal, offset)`, each satisfied when
/// `normal · point + offset >= 0`. Column-major `vp` (`vp[col][row]`).
///
/// wgpu clip space: `-w <= x <= w`, `-w <= y <= w`, `0 <= z <= w`.
pub(crate) fn clip_planes(vp: &[[f32; 4]; 4]) -> [([f64; 3], f64); 6] {
    let c = |col: usize, row: usize| f64::from(vp[col][row]);
    // The clip components are the matrix **rows** (`row(r) = [vp[0][r],
    // vp[1][r], vp[2][r], vp[3][r]]`); `vp` is column-major.
    let row = |i: usize| [c(0, i), c(1, i), c(2, i), c(3, i)];
    let (x, y, z, w) = (row(0), row(1), row(2), row(3));
    let add = |a: [f64; 4], b: [f64; 4]| [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]];
    let sub = |a: [f64; 4], b: [f64; 4]| [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]];
    let plane = |row: [f64; 4]| ([row[0], row[1], row[2]], row[3]);
    [
        plane(add(x, w)), // left:   x + w >= 0
        plane(sub(w, x)), // right:  w - x >= 0
        plane(add(y, w)), // bottom: y + w >= 0
        plane(sub(w, y)), // top:    w - y >= 0
        plane(z),         // near:   z >= 0
        plane(sub(w, z)), // far:    w - z >= 0
    ]
}
