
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
