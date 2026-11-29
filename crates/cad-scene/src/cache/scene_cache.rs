#![allow(unused_imports, unused_macros)]
use super::*;

/// Bounds and caching for the CPU-side scene.
pub struct SceneCache {
    pub budget: SceneBudget,
    pub(crate) chunks: BTreeMap<u64, RenderBatch>,
    pub(crate) next_chunk: u64,
    pub(crate) used_bytes: usize,
    /// Image draw items, in insertion order (oldest first for eviction).
    pub(crate) images: Vec<ImageBatch>,
    pub(crate) images_used_bytes: usize,
    /// Count of image draw items dropped by [`SceneCache::evict_images`] to stay
    /// under [`SceneBudget::image_bytes`]. This makes the eviction observable
    /// instead of a silent drop; it only ever increases.
    pub(crate) image_evictions: u64,
    /// WIPEOUT mask draw items, in insertion order. Masks are painted last by the
    /// renderer (ADR 0022), so the order here is the order among masks only.
    pub(crate) masks: Vec<MaskBatch>,
}
impl Default for SceneCache {
    fn default() -> Self {
        SceneCache::new(SceneBudget::default())
    }
}
impl SceneCache {
    pub fn new(budget: SceneBudget) -> Self {
        SceneCache {
            budget,
            chunks: BTreeMap::new(),
            next_chunk: 1,
            used_bytes: 0,
            images: Vec::new(),
            images_used_bytes: 0,
            image_evictions: 0,
            masks: Vec::new(),
        }
    }

    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    pub fn used_bytes(&self) -> usize {
        self.used_bytes
    }

    pub fn chunks(&self) -> impl Iterator<Item = &RenderBatch> {
        self.chunks.values()
    }

    /// The cached image draw items, in insertion order.
    pub fn image_batches(&self) -> &[ImageBatch] {
        &self.images
    }

    /// The cached WIPEOUT mask draw items, in insertion order.
    ///
    /// A host re-uploads these to the renderer exactly like images: they are
    /// resident scene data, not part of the ordered geometry batch set.
    pub fn mask_batches(&self) -> &[MaskBatch] {
        &self.masks
    }

    /// Every distinct mesh texture key held by this cache — base-colour keys and
    /// the four PBR channel slots — deduplicated and sorted (see
    /// [`mesh_texture_keys`]).
    ///
    /// The host calls this on a base change to resolve exactly the textures the
    /// resident batches reference; the renderer prunes any key outside the set it
    /// is given, so this is also the "live set" contract.
    pub fn mesh_texture_keys(&self) -> Vec<ResourceKey> {
        mesh_texture_keys(self.chunks())
    }

    /// Number of cached mask draw items.
    pub fn mask_count(&self) -> usize {
        self.masks.len()
    }

    /// Number of cached image draw items.
    pub fn image_count(&self) -> usize {
        self.images.len()
    }

    /// CPU bytes the cached image draw items count toward
    /// [`SceneBudget::image_bytes`].
    pub fn image_used_bytes(&self) -> usize {
        self.images_used_bytes
    }

    /// Total image draw items evicted from the cache since construction to stay
    /// under [`SceneBudget::image_bytes`].
    ///
    /// Image batches dropped by [`SceneCache::evict_images`] (including the
    /// maintenance call at the end of [`SceneCache::publish`]) are counted here
    /// so a host can surface them instead of losing the draw silently. The
    /// counter is monotonic; it is not reset by eviction.
    pub fn image_evictions(&self) -> u64 {
        self.image_evictions
    }

    /// Drop one cached chunk and its accounted bytes.
    ///
    /// Only [`SceneCache::evict`] calls this; there is no change-set or
    /// scene-delta removal channel (a published delta only adds content).
    pub(crate) fn remove_chunk(&mut self, key: u64) {
        if let Some(batch) = self.chunks.remove(&key) {
            self.used_bytes = self.used_bytes.saturating_sub(batch.approx_bytes());
        }
    }

    /// Convert a display representation into render batches.
    ///
    /// Every fragment's `alpha` (effective entity opacity in `[0, 1]`) is
    /// sanitised and carried onto [`RenderBatch::alpha`]; the renderer then
    /// clamps/classifies it into the opaque, transparent or invisible pass
    /// (`cad-render-wgpu::geometry::classify_alpha`).
    pub fn build(
        &mut self,
        representation: &DisplayRepresentation,
        stamp: TaskStamp,
    ) -> CadResult<SceneDelta> {
        self.build_internal(representation, stamp, false)
    }

    /// Pack adjacent opaque polylines with identical style into line-list
    /// batches, retaining their selection sources without introducing connectors.
    /// Merges stop at 65,536 vertices and a local extent of 8,192 world units
    /// (f32 rebasing roundoff below 0.0005). Transparent fragments stay separate
    /// rather than sharing a combined centroid-based depth key.
    pub fn build_compact(
        &mut self,
        representation: &DisplayRepresentation,
        stamp: TaskStamp,
    ) -> CadResult<SceneDelta> {
        self.build_internal(representation, stamp, true)
    }
}
