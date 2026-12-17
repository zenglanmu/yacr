#![allow(unused_imports, unused_macros)]
use super::*;

impl SceneCache {
    /// Commit a delta if its stamp still matches the current task context.
    ///
    /// A committed delta only appends: batches get the next chunk key, images
    /// and masks are pushed onto their own lists. Nothing is removed here —
    /// removals are the host's retire path (suppress by flag, then compact on a
    /// full rebuild) plus this cache's own budget eviction.
    pub fn publish(&mut self, delta: SceneDelta, current: &TaskStamp) -> CadResult<()> {
        delta
            .stamp
            .validate(current)
            .map_err(|_| CadError::StaleResult)?;
        for batch in delta.added {
            let key = self.next_chunk;
            self.next_chunk += 1;
            self.used_bytes += batch.approx_bytes();
            self.chunks.insert(key, batch);
        }
        for image in delta.images {
            self.images_used_bytes += image.approx_bytes();
            self.images.push(image);
        }
        self.masks.extend(delta.masks);
        // Maintenance eviction after publishing: keep the CPU/image caches under
        // budget. Image evictions are recorded in `image_evictions()` so the
        // drop is observable rather than silent.
        let _ = self.evict(0)?;
        let _ = self.evict_images(0)?;
        Ok(())
    }

    /// Drop oldest chunks until the cache is under budget.
    ///
    /// Returns the number of chunks evicted. `evict(0)` is the maintenance call
    /// after publishing; a caller that needs room for a known batch passes its
    /// byte size so the cache is made to fit first. A request larger than the
    /// entire budget is rejected without evicting any chunks. Eviction is what makes
    /// [`SceneBudget::cpu_bytes`] a hard ceiling: the live cache never holds
    /// more than `used_bytes()` bytes counting toward the budget.
    pub fn evict(&mut self, required_bytes: usize) -> CadResult<usize> {
        if required_bytes > self.budget.cpu_bytes {
            return Err(CadError::InvalidInput(format!(
                "scene cache reservation of {required_bytes} bytes exceeds CPU budget of {} bytes",
                self.budget.cpu_bytes
            )));
        }
        let available_bytes = self.budget.cpu_bytes - required_bytes;
        let mut evicted = 0usize;
        while self.used_bytes > available_bytes {
            let Some(oldest) = self.chunks.keys().next().copied() else {
                break;
            };
            self.remove_chunk(oldest);
            evicted += 1;
        }
        Ok(evicted)
    }

    /// Drop oldest image draw items until the image cache is under budget.
    ///
    /// Mirrors [`SceneCache::evict`] for the image list: it keeps
    /// [`SceneBudget::image_bytes`] a hard ceiling so image batches never grow
    /// unbounded. A reservation larger than the whole image budget is rejected
    /// without evicting anything. Each evicted draw item is counted in
    /// [`SceneCache::image_evictions`], so the drop is observable rather than
    /// silent.
    pub fn evict_images(&mut self, required_bytes: usize) -> CadResult<usize> {
        if required_bytes > self.budget.image_bytes {
            return Err(CadError::InvalidInput(format!(
                "image cache reservation of {required_bytes} bytes exceeds image budget of {} bytes",
                self.budget.image_bytes
            )));
        }
        let available_bytes = self.budget.image_bytes - required_bytes;
        let mut evicted = 0usize;
        while self.images_used_bytes > available_bytes {
            if self.images.is_empty() {
                break;
            }
            let oldest = self.images.remove(0);
            self.images_used_bytes = self.images_used_bytes.saturating_sub(oldest.approx_bytes());
            evicted += 1;
        }
        self.image_evictions = self.image_evictions.saturating_add(evicted as u64);
        Ok(evicted)
    }

    /// CPU bytes currently held by the live cache, counted toward
    /// [`SceneBudget::cpu_bytes`].
    ///
    /// This is the cache's own accounting (sum of [`RenderBatch::approx_bytes`]
    /// over live chunks). It is the CPU-cache slice of `MemoryBudget`, not the
    /// whole-process geometry footprint: the per-chunk bytes are counted here
    /// and the source representation/domain data lives elsewhere.
    pub fn total_cpu_bytes(&self) -> usize {
        self.used_bytes
    }
}
/// The shared GPU streams of a [`RenderTopology::Mesh`] batch.
pub(crate) struct MeshStreams {
    /// World-space reference the vertex and edge positions are reduced against.
    pub(crate) origin: Point3,
    /// De-duplicated vertex stream (one entry per mesh vertex).
    pub(crate) verts: Vec<[f32; 3]>,
    /// The triangle topology whose indices are all in range.
    pub(crate) kept: Vec<[u32; 3]>,
    /// Per-vertex normals, carried verbatim.
    pub(crate) normals: Vec<[f32; 3]>,
    /// Per-vertex colours, empty unless exactly one entry per vertex exists.
    pub(crate) colors: Vec<[f32; 3]>,
    /// Per-vertex UV0 in texture space, empty unless the mesh is textured.
    pub(crate) uvs: Vec<[f32; 2]>,
    /// The document-owned texture key (already converted to a [`ResourceKey`]).
    pub(crate) texture: Option<ResourceKey>,
    /// The sanitised PBR channel set, or `None` when the source declared none.
    pub(crate) pbr: Option<RenderPbr>,
}
/// Build a mesh batch's shared streams.
///
/// De-duplication means one vertex per mesh vertex, indexed by topology, instead
/// of repeating each shared corner (audit F14: linear indexing, not ideal). A
/// triangle with an out-of-range index is dropped; normals are carried verbatim
/// and per-vertex colours are only meaningful when exactly one entry per vertex
/// exists.
///
/// Texture state is carried under the ADR-0038 D8 invariant, sanitised rather
/// than trusted: a mesh only becomes a textured batch when it has a **valid**
/// texture key and exactly one finite UV per vertex. Anything else is sanitised
/// into the untextured form (both fields empty/`None`) instead of panicking — a
/// half-declared texture can never reach the GPU as a fabricated sampling state.
/// `cad-db` validation is the authority that refuses such a mesh at import; this
/// is the last-line defensive filter for a hand-built scene.
pub(crate) fn mesh_streams(mesh: &Mesh) -> MeshStreams {
    let origin = mesh.vertices.first().copied().unwrap_or(Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    });
    let verts: Vec<[f32; 3]> = mesh
        .vertices
        .iter()
        .map(|p| {
            [
                (p.x - origin.x) as f32,
                (p.y - origin.y) as f32,
                (p.z - origin.z) as f32,
            ]
        })
        .collect();
    let mut kept = Vec::with_capacity(mesh.triangles.len());
    for tri in &mesh.triangles {
        let (a, b, c) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        if a < verts.len() && b < verts.len() && c < verts.len() {
            kept.push(*tri);
        }
    }
    let normals = mesh
        .normals
        .iter()
        .map(|n| [n.x as f32, n.y as f32, n.z as f32])
        .collect();
    let colors: Vec<[f32; 3]> = if mesh.colors.len() == mesh.vertices.len() {
        mesh.colors
            .iter()
            .map(|c| sanitize_color([c[0] as f32, c[1] as f32, c[2] as f32]))
            .collect()
    } else {
        Vec::new()
    };
    let textured = mesh
        .texture
        .as_deref()
        .filter(|key| is_valid_texture_key(key))
        .filter(|_| mesh.uvs.len() == mesh.vertices.len() && !mesh.uvs.is_empty())
        .filter(|_| {
            mesh.uvs
                .iter()
                .flatten()
                .all(|component| component.is_finite())
        });
    let texture = textured.map(|key| Some(ResourceKey(key.to_owned())));
    // PBR channels (ADR-0039 D6), sanitised rather than trusted:
    //
    // * every scalar must be finite and inside `[0, 1]` — a violating value drops
    //   the whole `pbr` (there is no honest partial material), matching the
    //   `cad-db` rule that refuses such a mesh at import;
    // * a texture slot needs a valid document key **and** a non-empty, finite,
    //   vertex-aligned UV0 stream, because every PBR map samples UV0. A slot
    //   without a parameterisation is dropped (channel disabled) and the scalar
    //   factors are kept — sampling it would need invented UVs.
    let uvs_usable = !mesh.uvs.is_empty()
        && mesh.uvs.len() == mesh.vertices.len()
        && mesh
            .uvs
            .iter()
            .flatten()
            .all(|component| component.is_finite());
    let pbr = mesh.pbr.as_ref().and_then(|pbr| {
        let unit = |value: f64| value.is_finite() && (0.0..=1.0).contains(&value);
        if !unit(pbr.metallic)
            || !unit(pbr.roughness)
            || !unit(pbr.occlusion_strength)
            || !pbr.emissive.iter().copied().all(unit)
        {
            return None;
        }
        let slot = |key: &Option<String>| {
            key.as_deref()
                .filter(|key| is_valid_texture_key(key))
                .filter(|_| uvs_usable)
                .map(|key| ResourceKey(key.to_owned()))
        };
        Some(RenderPbr {
            metallic: pbr.metallic as f32,
            roughness: pbr.roughness as f32,
            emissive: [
                pbr.emissive[0] as f32,
                pbr.emissive[1] as f32,
                pbr.emissive[2] as f32,
            ],
            occlusion_strength: pbr.occlusion_strength as f32,
            metallic_roughness: slot(&pbr.metallic_roughness_texture),
            normal: slot(&pbr.normal_texture),
            emissive_texture: slot(&pbr.emissive_texture),
            occlusion: slot(&pbr.occlusion_texture),
        })
    });
    // UV0 is uploaded when any channel that samples it is active: the base colour
    // texture or any surviving PBR map.
    let needs_uvs = texture.is_some() || pbr.as_ref().is_some_and(RenderPbr::has_textures);
    let uvs = if needs_uvs {
        mesh.uvs
            .iter()
            .map(|uv| [uv[0] as f32, uv[1] as f32])
            .collect()
    } else {
        Vec::new()
    };
    MeshStreams {
        origin,
        verts,
        kept,
        normals,
        colors,
        uvs,
        texture: texture.flatten(),
        pbr,
    }
}
/// Whether a compactable line `fragment` may be absorbed into the adjacent
/// `batch` (the predicate behind [`SceneCache::build_compact`]).
///
/// The merge is deliberately conservative: it only joins when every attribute
/// the renderer reads matches, **including the paint order**.
/// `incoming_draw_order` is the order of the fragment being appended
/// (`DisplayFragment::draw_order`); the batch's own order is the key it was
/// built with. Requiring equality is what stops a merged batch from silently
/// losing the order of some of its geometry: fragments at different display
/// orders must stay in separate batches so the renderer can sort them
/// individually. It also keeps a batch carrying a distinct order — e.g. a
/// selection-highlight batch ([`crate::HIGHLIGHT_DRAW_ORDER`]) — from absorbing
/// a normal scene fragment.
pub(crate) fn line_fragment_merges_into(
    batch: &RenderBatch,
    fragment: &DisplayFragment,
    paired: bool,
    points: &[Point3],
    incoming_draw_order: i64,
) -> bool {
    let vertex_cost = if paired {
        points.len()
    } else {
        points.len().saturating_sub(1).saturating_mul(2)
    };
    batch.draw_order == incoming_draw_order
        && batch.vertices.len().saturating_add(vertex_cost) <= 65_536
        && batch.alpha == 1.0
        && batch.alpha == sanitize_alpha(fragment.alpha)
        && batch.color == sanitize_color(fragment.color)
        && batch.color_unresolved == fragment.color_unresolved
        && batch.lineweight == sanitize_lineweight(fragment.lineweight)
        && batch.lineweight_unresolved == fragment.lineweight_unresolved
        && batch.linetype == fragment.linetype
        && batch.linetype_unresolved == fragment.linetype_unresolved
        && points.iter().all(|p| {
            [
                p.x - batch.local_origin.x,
                p.y - batch.local_origin.y,
                p.z - batch.local_origin.z,
            ]
            .iter()
            .all(|v| v.is_finite() && v.abs() <= 8192.0)
        })
}
/// Whether a point-cloud `fragment` may be absorbed into the adjacent line
/// `batch` (the point half of [`SceneCache::build_compact`]).
///
/// Mirrors [`line_fragment_merges_into`] but each point becomes a
/// zero-length pair (`2` vertices) and it may only join a `Lines` batch.
/// Points are never represented as `LineSegments`: the pairing is an internal
/// renderer encoding, not an endpoint-pair list.
pub(crate) fn point_fragment_merges_into(
    batch: &RenderBatch,
    fragment: &DisplayFragment,
    points: &[Point3],
    incoming_draw_order: i64,
) -> bool {
    let vertex_cost = points.len().saturating_mul(2);
    batch.topology == RenderTopology::Lines
        && batch.draw_order == incoming_draw_order
        && batch.vertices.len().saturating_add(vertex_cost) <= 65_536
        && batch.alpha == 1.0
        && batch.alpha == sanitize_alpha(fragment.alpha)
        && batch.color == sanitize_color(fragment.color)
        && batch.color_unresolved == fragment.color_unresolved
        && batch.lineweight == sanitize_lineweight(fragment.lineweight)
        && batch.lineweight_unresolved == fragment.lineweight_unresolved
        && batch.linetype == fragment.linetype
        && batch.linetype_unresolved == fragment.linetype_unresolved
        && points.iter().all(|p| {
            [
                p.x - batch.local_origin.x,
                p.y - batch.local_origin.y,
                p.z - batch.local_origin.z,
            ]
            .iter()
            .all(|v| v.is_finite() && v.abs() <= 8192.0)
        })
}

/// Whether an eligible conic `fragment` may be absorbed into the adjacent conic
/// `batch` (the conic half of [`SceneCache::build_compact`]).
///
/// Mirrors [`line_fragment_merges_into`]: it joins only when every attribute the
/// renderer reads matches (including [`cad_representation::DisplayFragment::draw_order`]),
/// the batch is a conic batch and
/// the conic's whole extent stays within the 8,192-unit stream radius of the
/// batch origin. A conic never merges into a line batch and vice versa.
pub(crate) fn conic_fragment_merges_into(
    batch: &RenderBatch,
    fragment: &DisplayFragment,
    record: RenderConic,
    incoming_draw_order: i64,
) -> bool {
    batch.topology == RenderTopology::Conics
        && batch.draw_order == incoming_draw_order
        && batch.alpha == 1.0
        && batch.alpha == sanitize_alpha(fragment.alpha)
        && batch.color == sanitize_color(fragment.color)
        && batch.color_unresolved == fragment.color_unresolved
        && batch.lineweight == sanitize_lineweight(fragment.lineweight)
        && batch.lineweight_unresolved == fragment.lineweight_unresolved
        && batch.linetype == fragment.linetype
        && batch.linetype_unresolved == fragment.linetype_unresolved
        && record.world_aabb().is_some_and(|(min, max)| {
            let origin = batch.local_origin;
            [min, max].iter().all(|corner| {
                [
                    corner[0] - origin.x,
                    corner[1] - origin.y,
                    corner[2] - origin.z,
                ]
                .iter()
                .all(|v| v.is_finite() && v.abs() <= 8192.0)
            })
        })
}
