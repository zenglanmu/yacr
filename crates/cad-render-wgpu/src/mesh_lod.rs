//! CPU mesh cluster LOD (ADR-0114 P3).
//!
//! This is the **render-derived** half of a large mesh: the authoritative
//! `BodyDisplay.mesh` in `cad-db` is never modified and picking/measurement/
//! export always read it. A batch above [`MIN_LOD_TRIANGLES`] gets a small set of
//! simplified triangle buffers built at upload; each simplified level carries a
//! real world-space error bound, and the frame selects the sharpest level whose
//! projected error stays below [`MAX_CLUSTER_ERROR_PX`] CSS pixels.
//!
//! # Simplification
//!
//! Vertices are clustered on a regular grid and welded per cell; triangles that
//! collapse to fewer than three distinct cells are dropped. The level error is
//! the maximum world distance from a cell representative to a cell corner
//! (`cell · √3 / 2`), so the screen-space error is a bounded estimate, not a
//! claim of losslessness. Clusters are spatial groups of about
//! [`CLUSTER_TRIANGLES`] triangles used for the diagnostics and (on native)
//! per-cluster GPU culling.
//!
//! Deliberately **not** done here: QEM edge collapse, per-cluster independent
//! simplification (which would need skirts for cracks), and a software
//! rasterizer/visibility buffer. Textured/coloured/PBR batches keep the original
//! mesh: welding would have to merge UVs/colours as well, and a wrong merge is
//! worse than no LOD.

/// A batch below this many triangles keeps the original mesh only.
pub(crate) const MIN_LOD_TRIANGLES: usize = 20_000;
/// Above this source size the CPU build is skipped rather than risking an
/// unbounded upload-time allocation (the original mesh still draws).
pub(crate) const MAX_LOD_SOURCE_TRIANGLES: usize = 4_000_000;
/// Number of simplified levels (in addition to the original).
pub(crate) const LOD_LEVELS: usize = 3;
/// Spatial cluster size used for diagnostics / native cluster culling.
pub(crate) const CLUSTER_TRIANGLES: usize = 128;
/// Select the sharpest level whose projected error is at most this many pixels.
pub(crate) const MAX_CLUSTER_ERROR_PX: f64 = 2.0;

/// One spatial cluster of a simplified level, used for native GPU culling.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct LodCluster {
    /// First triangle index in the level's flat index list.
    pub(crate) index_offset: u32,
    /// Number of triangle indices (3 per triangle).
    pub(crate) index_count: u32,
    /// Local-space sphere center.
    pub(crate) center: [f32; 3],
    /// Local-space bounding radius.
    pub(crate) radius: f32,
}

/// One simplified level, still measured from the batch's `local_origin`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct LodLevel {
    pub(crate) positions: Vec<[f32; 3]>,
    pub(crate) normals: Vec<[f32; 3]>,
    pub(crate) indices: Vec<[u32; 3]>,
    /// Maximum world-space error introduced by this level.
    pub(crate) error_world: f32,
    /// Number of ~128-triangle clusters in this level's index list.
    pub(crate) clusters: u64,
    /// Per-cluster index ranges and bounding spheres (local space).
    pub(crate) cluster_bounds: Vec<LodCluster>,
}

impl LodLevel {
    pub(crate) fn triangles(&self) -> u32 {
        self.indices.len() as u32
    }
}

/// Number of spatial clusters a triangle count is split into.
pub(crate) fn cluster_count(triangles: usize) -> u64 {
    triangles.div_ceil(CLUSTER_TRIANGLES) as u64
}

/// Build the simplified levels for one batch, or `None` when it is ineligible
/// (too small, too large, or not a plain untextured mesh).
///
/// The caller passes the same local-space positions and triangle list the GPU
/// original uses. The returned levels are ordered by increasing error and
/// decreasing triangle count.
pub(crate) fn build_levels(vertices: &[[f32; 3]], indices: &[[u32; 3]]) -> Option<Vec<LodLevel>> {
    if indices.len() < MIN_LOD_TRIANGLES
        || indices.len() > MAX_LOD_SOURCE_TRIANGLES
        || vertices.len() < 3
    {
        return None;
    }
    let (min, max) = bounds(vertices)?;
    let extent = [
        f64::from(max[0] - min[0]),
        f64::from(max[1] - min[1]),
        f64::from(max[2] - min[2]),
    ];
    let diagonal = (extent[0] * extent[0] + extent[1] * extent[1] + extent[2] * extent[2]).sqrt();
    if !diagonal.is_finite() || diagonal <= 0.0 {
        return None;
    }
    let mut cell = average_edge_length(vertices, indices)
        .max(diagonal * 1e-6)
        .max(f64::MIN_POSITIVE);
    let mut previous = indices.len();
    let mut levels = Vec::with_capacity(LOD_LEVELS);
    for _ in 0..LOD_LEVELS {
        let mut accepted = None;
        // Grow the cell until the triangle count actually drops; a grid that
        // does not merge anything is not a level, it is a copy.
        for _ in 0..8 {
            let simplified = simplify(vertices, indices, min, cell);
            if simplified.indices.is_empty() {
                cell *= 2.0;
                continue;
            }
            if simplified.indices.len() as f64 >= previous as f64 * 0.9 {
                cell *= 2.0;
                continue;
            }
            accepted = Some(simplified);
            break;
        }
        let Some(level) = accepted else {
            break;
        };
        previous = level.indices.len();
        levels.push(level);
        cell *= 2.0;
    }
    (!levels.is_empty()).then_some(levels)
}

/// Pick the sharpest level whose projected error is within the threshold.
///
/// Returns `(level, projected_error_px)` where `0` means the original mesh.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn select_level(levels: &[LodLevel], world_per_px: f64) -> (u8, f64) {
    if !world_per_px.is_finite() || world_per_px <= 0.0 {
        return (0, 0.0);
    }
    let mut chosen = 0u8;
    let mut error_px = 0.0;
    for (index, level) in levels.iter().enumerate() {
        let projected = f64::from(level.error_world) / world_per_px;
        if projected > MAX_CLUSTER_ERROR_PX {
            break;
        }
        chosen = (index + 1) as u8;
        error_px = projected;
    }
    (chosen, error_px)
}

fn bounds(vertices: &[[f32; 3]]) -> Option<([f32; 3], [f32; 3])> {
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for vertex in vertices {
        if !vertex.iter().all(|v| v.is_finite()) {
            return None;
        }
        for axis in 0..3 {
            min[axis] = min[axis].min(vertex[axis]);
            max[axis] = max[axis].max(vertex[axis]);
        }
    }
    (min.iter().all(|v| v.is_finite()) && max.iter().all(|v| v.is_finite())).then_some((min, max))
}

/// Mean triangle edge length, sampled to keep a huge source cheap.
fn average_edge_length(vertices: &[[f32; 3]], indices: &[[u32; 3]]) -> f64 {
    let step = (indices.len() / 1024).max(1);
    let mut total = 0.0f64;
    let mut count = 0u64;
    for triangle in indices.iter().step_by(step) {
        let Some(a) = vertices.get(triangle[0] as usize) else {
            continue;
        };
        let Some(b) = vertices.get(triangle[1] as usize) else {
            continue;
        };
        let Some(c) = vertices.get(triangle[2] as usize) else {
            continue;
        };
        for (p, q) in [(a, b), (b, c), (c, a)] {
            let dx = f64::from(p[0] - q[0]);
            let dy = f64::from(p[1] - q[1]);
            let dz = f64::from(p[2] - q[2]);
            let length = (dx * dx + dy * dy + dz * dz).sqrt();
            if length.is_finite() {
                total += length;
                count += 1;
            }
        }
    }
    if count == 0 {
        0.0
    } else {
        total / count as f64
    }
}

fn cell_key(point: [f32; 3], min: [f32; 3], cell: f64) -> (i64, i64, i64) {
    let quantize = |value: f32, origin: f32| {
        let scaled = (f64::from(value) - f64::from(origin)) / cell;
        if scaled.is_finite() {
            scaled.floor().clamp(-1.0e9, 1.0e9) as i64
        } else {
            0
        }
    };
    (
        quantize(point[0], min[0]),
        quantize(point[1], min[1]),
        quantize(point[2], min[2]),
    )
}

fn simplify(vertices: &[[f32; 3]], indices: &[[u32; 3]], min: [f32; 3], cell: f64) -> LodLevel {
    use std::collections::{HashMap, HashSet};

    // Cell -> (sum, count) and original vertex -> cell id.
    let mut cells: HashMap<(i64, i64, i64), u32> = HashMap::new();
    let mut sums: Vec<[f64; 3]> = Vec::new();
    let mut counts: Vec<u32> = Vec::new();
    let mut remap = vec![u32::MAX; vertices.len()];
    for (index, vertex) in vertices.iter().enumerate() {
        let key = cell_key(*vertex, min, cell);
        let id = *cells.entry(key).or_insert_with(|| {
            sums.push([0.0; 3]);
            counts.push(0);
            (sums.len() - 1) as u32
        });
        remap[index] = id;
        for axis in 0..3 {
            sums[id as usize][axis] += f64::from(vertex[axis]);
        }
        counts[id as usize] += 1;
    }
    let positions: Vec<[f32; 3]> = sums
        .iter()
        .zip(counts.iter())
        .map(|(sum, count)| {
            let count = f64::from(*count).max(1.0);
            [
                (sum[0] / count) as f32,
                (sum[1] / count) as f32,
                (sum[2] / count) as f32,
            ]
        })
        .collect();

    let mut seen: HashSet<(u32, u32, u32)> = HashSet::new();
    let mut out = Vec::with_capacity(indices.len() / 2);
    for triangle in indices {
        let a = remap.get(triangle[0] as usize).copied();
        let b = remap.get(triangle[1] as usize).copied();
        let c = remap.get(triangle[2] as usize).copied();
        let (Some(a), Some(b), Some(c)) = (a, b, c) else {
            continue;
        };
        if a == u32::MAX || b == u32::MAX || c == u32::MAX {
            continue;
        }
        if a == b || b == c || a == c {
            continue;
        }
        let mut sorted = [a, b, c];
        sorted.sort_unstable();
        if !seen.insert((sorted[0], sorted[1], sorted[2])) {
            continue;
        }
        out.push([a, b, c]);
    }
    if out.is_empty() {
        return LodLevel {
            positions: Vec::new(),
            normals: Vec::new(),
            indices: Vec::new(),
            error_world: (cell * 3f64.sqrt() * 0.5) as f32,
            clusters: 0,
            cluster_bounds: Vec::new(),
        };
    }
    let clusters = cluster_count(out.len());
    let cluster_bounds = build_cluster_bounds(&positions, &out);
    let normals = compute_normals(&positions, &out);
    LodLevel {
        positions,
        normals,
        indices: out,
        error_world: (cell * 3f64.sqrt() * 0.5) as f32,
        clusters,
        cluster_bounds,
    }
}

fn build_cluster_bounds(positions: &[[f32; 3]], indices: &[[u32; 3]]) -> Vec<LodCluster> {
    let mut clusters = Vec::with_capacity(cluster_count(indices.len()) as usize);
    for (cluster_index, chunk) in indices.chunks(CLUSTER_TRIANGLES).enumerate() {
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for triangle in chunk {
            for vertex in triangle {
                let Some(position) = positions.get(*vertex as usize) else {
                    continue;
                };
                for axis in 0..3 {
                    min[axis] = min[axis].min(position[axis]);
                    max[axis] = max[axis].max(position[axis]);
                }
            }
        }
        if !min.iter().chain(max.iter()).all(|value| value.is_finite()) {
            continue;
        }
        let center = [
            (min[0] + max[0]) * 0.5,
            (min[1] + max[1]) * 0.5,
            (min[2] + max[2]) * 0.5,
        ];
        let mut radius = 0.0f32;
        for triangle in chunk {
            for vertex in triangle {
                let Some(position) = positions.get(*vertex as usize) else {
                    continue;
                };
                let dx = position[0] - center[0];
                let dy = position[1] - center[1];
                let dz = position[2] - center[2];
                radius = radius.max((dx * dx + dy * dy + dz * dz).sqrt());
            }
        }
        clusters.push(LodCluster {
            index_offset: (cluster_index * CLUSTER_TRIANGLES * 3) as u32,
            index_count: (chunk.len() * 3) as u32,
            center,
            radius: radius.max(f32::EPSILON),
        });
    }
    clusters
}

fn compute_normals(positions: &[[f32; 3]], indices: &[[u32; 3]]) -> Vec<[f32; 3]> {
    let mut normals = vec![[0.0f32; 3]; positions.len()];
    for triangle in indices {
        let [a, b, c] = [
            triangle[0] as usize,
            triangle[1] as usize,
            triangle[2] as usize,
        ];
        let Some(&pa) = positions.get(a) else {
            continue;
        };
        let Some(&pb) = positions.get(b) else {
            continue;
        };
        let Some(&pc) = positions.get(c) else {
            continue;
        };
        let u = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
        let v = [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]];
        let n = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        for index in [a, b, c] {
            normals[index][0] += n[0];
            normals[index][1] += n[1];
            normals[index][2] += n[2];
        }
    }
    for normal in &mut normals {
        let length = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
        if length > 1e-12 {
            normal[0] /= length;
            normal[1] /= length;
            normal[2] /= length;
        } else {
            *normal = [0.0, 0.0, 1.0];
        }
    }
    normals
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 160x160 grid = 50,000 triangles; large enough to be eligible.
    fn grid(size: u32) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
        let mut vertices = Vec::new();
        for y in 0..=size {
            for x in 0..=size {
                vertices.push([x as f32, y as f32, 0.0]);
            }
        }
        let row = size + 1;
        let mut indices = Vec::new();
        for y in 0..size {
            for x in 0..size {
                let a = y * row + x;
                let b = a + 1;
                let c = a + row;
                let d = c + 1;
                indices.push([a, b, c]);
                indices.push([b, d, c]);
            }
        }
        (vertices, indices)
    }

    #[test]
    fn a_large_flat_grid_gets_strictly_coarser_levels_with_bounded_error() {
        let (vertices, indices) = grid(160);
        let levels = build_levels(&vertices, &indices).expect("eligible");
        assert_eq!(levels.len(), LOD_LEVELS);
        let mut previous = indices.len();
        for level in &levels {
            assert!(
                level.indices.len() < previous,
                "each level reduces triangles"
            );
            previous = level.indices.len();
            assert!(level.error_world > 0.0);
            assert_eq!(level.positions.len(), level.normals.len());
            assert!(level.clusters >= 1);
        }
        assert!(levels[0].error_world <= levels[1].error_world);
    }

    #[test]
    fn a_small_batch_is_not_lodded() {
        let (vertices, indices) = grid(10); // 200 triangles
        assert!(build_levels(&vertices, &indices).is_none());
    }

    #[test]
    fn ortho_frustum_planes_keep_the_center_and_reject_a_far_sphere() {
        let projection = crate::FrameProjection::Ortho {
            sx: 1.0,
            sy: 1.0,
            center: [0.0, 0.0, 0.0],
            z_plane: 0.0,
            depth: crate::OrthoDepth::default(),
            world_per_px: 1.0,
        };
        let planes = frustum_planes(projection);
        let inside = |center: [f32; 3], radius: f32| {
            planes
                .iter()
                .all(|p| p[0] * center[0] + p[1] * center[1] + p[2] * center[2] + p[3] >= -radius)
        };
        assert!(inside([0.0, 0.0, 0.0], 0.1));
        assert!(!inside([5.0, 0.0, 0.0], 0.1));
        // A sphere large enough to reach the frustum is kept.
        assert!(inside([5.0, 0.0, 0.0], 10.0));
    }

    #[test]
    fn level_selection_keeps_sharp_geometry_when_zoomed_in() {
        let levels = vec![
            LodLevel {
                positions: vec![],
                normals: vec![],
                indices: vec![],
                error_world: 0.05,
                clusters: 1,
                cluster_bounds: vec![],
            },
            LodLevel {
                positions: vec![],
                normals: vec![],
                indices: vec![],
                error_world: 0.5,
                clusters: 1,
                cluster_bounds: vec![],
            },
        ];
        // 0.1 world units per pixel: level 1 is 0.5 px, level 2 is 5 px.
        let (level, error) = select_level(&levels, 0.1);
        assert_eq!(level, 1);
        assert!((error - 0.5).abs() < 1e-6, "{error}");
        // 10 world units per pixel: both are comfortably sub-pixel.
        let (level, error) = select_level(&levels, 10.0);
        assert_eq!(level, 2);
        assert!((error - 0.05).abs() < 1e-6, "{error}");
    }
}

/// The frame's cluster-LOD selection across every resident mesh batch.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct MeshLodSelection {
    pub(crate) levels: Vec<u8>,
    pub(crate) clusters_total: u64,
    pub(crate) clusters_selected: u64,
    pub(crate) max_error_px: f64,
    pub(crate) triangles_selected: u64,
}

/// Select a level per batch and aggregate the frame's cluster/triangle counts.
///
/// A batch with no LOD (small, textured, coloured, PBR or merged) contributes
/// its original clusters/triangles at level 0. `world_per_px` is the frame's
/// projection scale; `None` or non-positive disables LOD (level 0), never guesses.
pub(crate) fn plan_frame(
    batches: &[crate::GpuBatch],
    world_per_px: Option<f64>,
) -> MeshLodSelection {
    let mut selection = MeshLodSelection {
        levels: vec![0; batches.len()],
        ..MeshLodSelection::default()
    };
    for (index, batch) in batches.iter().enumerate() {
        if batch.topology != cad_scene::RenderTopology::Mesh {
            continue;
        }
        // A merged batch's `index_count` is its run total; a legacy batch's is
        // its original triangle index count. Both are the original mesh.
        let original_triangles = (batch.index_count as usize / 3) as u64;
        let Some(lod) = &batch.lod else {
            let clusters = cluster_count(original_triangles as usize);
            selection.clusters_total = selection.clusters_total.saturating_add(clusters);
            selection.clusters_selected = selection.clusters_selected.saturating_add(clusters);
            selection.triangles_selected = selection
                .triangles_selected
                .saturating_add(original_triangles);
            continue;
        };
        let wpp = world_per_px.filter(|value| value.is_finite() && *value > 0.0);
        let (level, error_px) = match wpp {
            Some(wpp) => {
                let mut chosen = 0u8;
                let mut error_px = 0.0;
                for (index, candidate) in lod.levels.iter().enumerate() {
                    let projected = f64::from(candidate.error_world) / wpp;
                    if projected > MAX_CLUSTER_ERROR_PX {
                        break;
                    }
                    chosen = (index + 1) as u8;
                    error_px = projected;
                }
                (chosen, error_px)
            }
            None => (0, 0.0),
        };
        selection.levels[index] = level;
        selection.clusters_total = selection
            .clusters_total
            .saturating_add(lod.original_clusters);
        if level == 0 {
            selection.clusters_selected = selection
                .clusters_selected
                .saturating_add(lod.original_clusters);
            selection.triangles_selected = selection
                .triangles_selected
                .saturating_add(original_triangles);
        } else if let Some(selected) = lod.levels.get(level as usize - 1) {
            selection.clusters_selected = selection
                .clusters_selected
                .saturating_add(selected.clusters);
            selection.triangles_selected = selection
                .triangles_selected
                .saturating_add(u64::from(selected.triangles));
            selection.max_error_px = selection.max_error_px.max(error_px);
        }
    }
    selection
}

/// World-space frustum planes for the native cluster-culling shader.
///
/// Plane `(n, d)` keeps a sphere when `dot(n, center) + d >= -radius`. Ortho uses
/// the exact x/y NDC bounds the chunk cull uses and leaves z unconstrained (the
/// depth band is derived from the scene, so culling by it would be redundant);
/// perspective extracts the six planes from the frame's view-projection. Normals
/// are normalised so the radius is in world units.
pub(crate) fn frustum_planes(projection: crate::FrameProjection) -> [[f32; 4]; 6] {
    match projection {
        crate::FrameProjection::Ortho { sx, sy, center, .. } => {
            let cx = center[0];
            let cy = center[1];
            let mut planes = [
                normalize_plane([sx as f32, 0.0, 0.0, (1.0 - sx * cx) as f32]),
                normalize_plane([-sx as f32, 0.0, 0.0, (1.0 + sx * cx) as f32]),
                normalize_plane([0.0, sy as f32, 0.0, (1.0 - sy * cy) as f32]),
                normalize_plane([0.0, -sy as f32, 0.0, (1.0 + sy * cy) as f32]),
                [0.0, 0.0, 0.0, 1.0],
                [0.0, 0.0, 0.0, 1.0],
            ];
            // Keep the array mutable only while filling; returning it by value
            // avoids a second allocation in the frame path.
            planes[4] = normalize_plane(planes[4]);
            planes[5] = normalize_plane(planes[5]);
            planes
        }
        crate::FrameProjection::Perspective { vp, .. } => {
            let row = |index: usize| [vp[0][index], vp[1][index], vp[2][index], vp[3][index]];
            let r0 = row(0);
            let r1 = row(1);
            let r2 = row(2);
            let r3 = row(3);
            [
                normalize_plane(add_plane(r3, r0)),
                normalize_plane(sub_plane(r3, r0)),
                normalize_plane(add_plane(r3, r1)),
                normalize_plane(sub_plane(r3, r1)),
                normalize_plane(r2),
                normalize_plane(sub_plane(r3, r2)),
            ]
        }
    }
}

fn add_plane(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

fn sub_plane(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

fn normalize_plane(plane: [f32; 4]) -> [f32; 4] {
    let length = (plane[0] * plane[0] + plane[1] * plane[1] + plane[2] * plane[2]).sqrt();
    if length.is_finite() && length > 1e-12 {
        [
            plane[0] / length,
            plane[1] / length,
            plane[2] / length,
            plane[3] / length,
        ]
    } else {
        [0.0, 0.0, 0.0, 1.0]
    }
}

/// Pack clusters for the native compute shader: 32 bytes each
/// (`center.xyz`, `radius`, `index_offset`, `index_count`, two zero words).
pub(crate) fn pack_clusters(clusters: &[LodCluster], origin: [f32; 3]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(clusters.len() * 32);
    for cluster in clusters {
        for value in [
            cluster.center[0] + origin[0],
            cluster.center[1] + origin[1],
            cluster.center[2] + origin[2],
            cluster.radius,
        ] {
            bytes.extend_from_slice(&value.to_ne_bytes());
        }
        bytes.extend_from_slice(&cluster.index_offset.to_ne_bytes());
        bytes.extend_from_slice(&cluster.index_count.to_ne_bytes());
        bytes.extend_from_slice(&0u32.to_ne_bytes());
        bytes.extend_from_slice(&0u32.to_ne_bytes());
    }
    bytes
}

/// Minimum triangles before a merged chunk gets its own LOD.
pub(crate) const MIN_CHUNK_LOD_TRIANGLES: usize = 10_000;

/// One simplified merged-chunk level. Vertices keep their pick key and baked
/// colour; the clustering key includes both, so no LOD vertex mixes two entities.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ChunkLodLevel {
    pub(crate) vertices: Vec<crate::MeshVertex>,
    /// Flat triangle indices (3 per triangle).
    pub(crate) indices: Vec<u32>,
    pub(crate) error_world: f32,
    pub(crate) clusters: u64,
}

impl ChunkLodLevel {
    pub(crate) fn triangles(&self) -> u32 {
        (self.indices.len() / 3) as u32
    }
}

/// Build chunk-level LOD after flat-merging, or `None` when ineligible.
///
/// The clustering key includes a vertex's `entity_flags` (pick key + flags) and
/// its 8-bit colour. That prevents welding across entities or colour boundaries,
/// which would corrupt picking/highlight and bake an averaged material. It also
/// limits how much a chunk of many tiny differently-coloured parts can reduce;
/// that is a deliberate correctness trade, not an optimization claim.
pub(crate) fn build_chunk_levels(
    vertices: &[crate::MeshVertex],
    indices: &[u32],
) -> Option<Vec<ChunkLodLevel>> {
    if indices.len() / 3 < MIN_CHUNK_LOD_TRIANGLES
        || indices.len() > MAX_LOD_SOURCE_TRIANGLES * 3
        || vertices.len() < 3
        || !indices.len().is_multiple_of(3)
    {
        return None;
    }
    let positions: Vec<[f32; 3]> = vertices.iter().map(|vertex| vertex.position).collect();
    let (min, max) = bounds(&positions)?;
    let extent = [
        f64::from(max[0] - min[0]),
        f64::from(max[1] - min[1]),
        f64::from(max[2] - min[2]),
    ];
    let diagonal = (extent[0] * extent[0] + extent[1] * extent[1] + extent[2] * extent[2]).sqrt();
    if !diagonal.is_finite() || diagonal <= 0.0 {
        return None;
    }
    let triangles: Vec<[u32; 3]> = indices.as_chunks::<3>().0.to_vec();
    let mut cell = average_edge_length(&positions, &triangles)
        .max(diagonal * 1e-6)
        .max(f64::MIN_POSITIVE);
    let mut previous = triangles.len();
    let mut levels = Vec::with_capacity(LOD_LEVELS);
    for _ in 0..LOD_LEVELS {
        let mut accepted = None;
        for _ in 0..8 {
            let simplified = simplify_chunk(vertices, &triangles, min, cell);
            if simplified.indices.is_empty()
                || simplified.indices.len() / 3 >= (previous as f64 * 0.9) as usize
            {
                cell *= 2.0;
                continue;
            }
            accepted = Some(simplified);
            break;
        }
        let Some(level) = accepted else {
            break;
        };
        previous = level.indices.len() / 3;
        levels.push(level);
        cell *= 2.0;
    }
    (!levels.is_empty()).then_some(levels)
}

fn simplify_chunk(
    vertices: &[crate::MeshVertex],
    triangles: &[[u32; 3]],
    min: [f32; 3],
    cell: f64,
) -> ChunkLodLevel {
    use std::collections::{HashMap, HashSet};

    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    struct Key {
        grid: (i64, i64, i64),
        pick_key: u32,
        flags: u32,
        color: [u8; 3],
    }
    let mut cells: HashMap<Key, u32> = HashMap::new();
    let mut sums: Vec<([f64; 3], [f64; 3], [f64; 3])> = Vec::new();
    let mut counts: Vec<u32> = Vec::new();
    let mut keys: Vec<Key> = Vec::new();
    let mut remap = vec![u32::MAX; vertices.len()];
    for (index, vertex) in vertices.iter().enumerate() {
        let color = [
            quantize_color(vertex.color[0]),
            quantize_color(vertex.color[1]),
            quantize_color(vertex.color[2]),
        ];
        let key = Key {
            grid: cell_key(vertex.position, min, cell),
            pick_key: vertex.entity_flags[0],
            flags: vertex.entity_flags[1],
            color,
        };
        let id = *cells.entry(key).or_insert_with(|| {
            sums.push(([0.0; 3], [0.0; 3], [0.0; 3]));
            counts.push(0);
            keys.push(key);
            (sums.len() - 1) as u32
        });
        remap[index] = id;
        for axis in 0..3 {
            sums[id as usize].0[axis] += f64::from(vertex.position[axis]);
            sums[id as usize].1[axis] += f64::from(vertex.normal[axis]);
            sums[id as usize].2[axis] += f64::from(vertex.color[axis]);
        }
        counts[id as usize] += 1;
    }
    let mut out_vertices = Vec::with_capacity(sums.len());
    for (index, (position, normal, color)) in sums.iter().enumerate() {
        let count = f64::from(counts[index]).max(1.0);
        let length = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
        let normal = if length > 1e-12 {
            [
                (normal[0] / length) as f32,
                (normal[1] / length) as f32,
                (normal[2] / length) as f32,
            ]
        } else {
            [0.0, 0.0, 1.0]
        };
        out_vertices.push(crate::MeshVertex {
            position: [
                (position[0] / count) as f32,
                (position[1] / count) as f32,
                (position[2] / count) as f32,
            ],
            normal,
            color: [
                (color[0] / count) as f32,
                (color[1] / count) as f32,
                (color[2] / count) as f32,
            ],
            entity_flags: [keys[index].pick_key, keys[index].flags],
        });
    }
    let mut seen: HashSet<(u32, u32, u32)> = HashSet::new();
    let mut out_indices = Vec::with_capacity(triangles.len() * 3);
    for triangle in triangles {
        let a = remap.get(triangle[0] as usize).copied();
        let b = remap.get(triangle[1] as usize).copied();
        let c = remap.get(triangle[2] as usize).copied();
        let (Some(a), Some(b), Some(c)) = (a, b, c) else {
            continue;
        };
        if a == u32::MAX || b == u32::MAX || c == u32::MAX || a == b || b == c || a == c {
            continue;
        }
        let mut sorted = [a, b, c];
        sorted.sort_unstable();
        if !seen.insert((sorted[0], sorted[1], sorted[2])) {
            continue;
        }
        out_indices.extend_from_slice(&[a, b, c]);
    }
    ChunkLodLevel {
        error_world: (cell * 3f64.sqrt() * 0.5) as f32,
        clusters: cluster_count(out_indices.len() / 3),
        vertices: out_vertices,
        indices: out_indices,
    }
}

fn quantize_color(value: f32) -> u8 {
    if value.is_finite() {
        (value.clamp(0.0, 1.0) * 255.0).round() as u8
    } else {
        0
    }
}

/// The frame's merged-chunk LOD selection.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct ChunkLodSelection {
    pub(crate) levels: Vec<u8>,
    pub(crate) triangles_selected: u64,
    pub(crate) clusters_total: u64,
    pub(crate) clusters_selected: u64,
    pub(crate) max_error_px: f64,
}

/// Select a level per merged chunk and aggregate the frame's counts.
pub(crate) fn plan_chunk_frame(
    chunks: &[crate::GpuMeshChunk],
    world_per_px: Option<f64>,
) -> ChunkLodSelection {
    let mut selection = ChunkLodSelection {
        levels: vec![0; chunks.len()],
        ..ChunkLodSelection::default()
    };
    let wpp = world_per_px.filter(|value| value.is_finite() && *value > 0.0);
    for (index, chunk) in chunks.iter().enumerate() {
        let original_triangles = u64::from(chunk.index_count / 3);
        let Some(lod) = &chunk.lod else {
            let clusters = cluster_count(original_triangles as usize);
            selection.clusters_total = selection.clusters_total.saturating_add(clusters);
            selection.clusters_selected = selection.clusters_selected.saturating_add(clusters);
            selection.triangles_selected = selection
                .triangles_selected
                .saturating_add(original_triangles);
            continue;
        };
        let mut level = 0u8;
        let mut error_px = 0.0;
        if let Some(wpp) = wpp {
            for (candidate_index, candidate) in lod.levels.iter().enumerate() {
                let projected = f64::from(candidate.error_world) / wpp;
                if projected > MAX_CLUSTER_ERROR_PX {
                    break;
                }
                level = (candidate_index + 1) as u8;
                error_px = projected;
            }
        }
        selection.levels[index] = level;
        selection.clusters_total = selection
            .clusters_total
            .saturating_add(lod.original_clusters);
        if level == 0 {
            selection.clusters_selected = selection
                .clusters_selected
                .saturating_add(lod.original_clusters);
            selection.triangles_selected = selection
                .triangles_selected
                .saturating_add(original_triangles);
        } else if let Some(candidate) = lod.levels.get(level as usize - 1) {
            selection.clusters_selected = selection
                .clusters_selected
                .saturating_add(candidate.clusters);
            selection.triangles_selected = selection
                .triangles_selected
                .saturating_add(u64::from(candidate.triangles));
            selection.max_error_px = selection.max_error_px.max(error_px);
        }
    }
    selection
}
