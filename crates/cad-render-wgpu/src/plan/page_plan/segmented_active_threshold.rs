#![allow(unused_imports, unused_macros)]
use super::*;

/// Above this many estimated active batches the segmented planner falls back to
/// the linear walk: the per-active work plus the gather/sort would no longer beat
/// walking `ordered`. `4096` keeps the gather allocation modest while covering
/// every page whose cull leaves a small visible set (the settled 1-draw page has
/// `m` in the single digits).
pub(crate) const SEGMENTED_ACTIVE_THRESHOLD: usize = 4096;
/// Batch-set facts for the segmented planner, derived once when the resident
/// batch set changes — the same invalidation as [`DrawOrderCache`]
/// (`Renderer::draw_plan = None`). Never rebuilt per frame.
///
/// [`DrawOrderCache`]: crate::DrawOrderCache
#[derive(Default)]
pub(crate) struct BatchFacts {
    /// Per class (`[instance, mesh, arc]`) and chunk index, the batch indices
    /// that own a run in that chunk. A batch listed under a **visible** chunk has
    /// a surviving run, so it charges the frame budget and is a candidate to
    /// terminate the accepted prefix.
    pub(crate) chunk_batches: [Vec<Vec<u32>>; 3],
    /// Batch indices that charge the frame budget **regardless of the cull**:
    /// legacy per-batch geometry with no runs (a per-batch quad line list or a
    /// non-converted mesh) and any batch with `line_quad_count > 0`.
    ///
    /// This must **not** be replaced by [`batch_has_visible_work`]: that predicate
    /// answers "does an accepted batch issue a draw", and a fully-culled converted
    /// batch with legacy per-batch quads is *not* free — its quads are charged
    /// unconditionally (`plan.rs` line-quad term) even though no run survives.
    pub(crate) always_active: Vec<u32>,
    /// Whether any batch has an instanced line run (the "line class" exists).
    pub(crate) has_line_class: bool,
    /// Whether any batch has a merged mesh run (the "mesh class" exists).
    pub(crate) has_mesh_class: bool,
    /// Number of batches converted to an instanced stream or a merged mesh chunk.
    pub(crate) converted_total: usize,
    /// Compact per-batch upload sizes, indexed by batch index. `OrderedPageIndex`
    /// reads this instead of `batches[batch]` so the per-restart byte prefix scan
    /// does not DRAM-miss on the large resident `GpuBatch` struct.
    pub(crate) upload_bytes: Vec<usize>,
    /// Compact per-batch run class, indexed by batch index: a bitfield of
    /// [`CLASS_INSTANCED`]/[`CLASS_MESH`]/[`CLASS_ARC`]. `0` means the batch owns
    /// **no runs** and therefore takes the legacy per-batch encode branch (it
    /// flushes the pending runs and draws its legacy buffers), so it always
    /// participates and always needs a per-batch uniform slot.
    ///
    /// Read instead of `batches[i]` in the uniform and encode loops: the class is
    /// one byte per batch (cache-resident) while the resident `GpuBatch` is ~200
    /// bytes (a DRAM miss when the frame order is not the upload order).
    pub(crate) class: Vec<u8>,
    /// Batch indices whose [`BatchFacts::class`] is `0` (they own no runs). These
    /// are the only batches that need a per-batch uniform slot and the only
    /// run-free participants in the encode loop; kept as a list so a frame can
    /// enumerate them without scanning every resident batch.
    pub(crate) legacy_batches: Vec<u32>,
    /// Compact bitset of the text-glyph display class ([`GpuBatch::text_glyph`]),
    /// indexed by batch index. Filled once when the batch set changes; read by
    /// the encode mask (to drop hidden text draws) and by tests.
    pub(crate) text_glyph: Vec<u64>,
}
/// Batch owns instanced line runs.
pub(crate) const CLASS_INSTANCED: u8 = 1;
/// Batch owns merged mesh runs.
pub(crate) const CLASS_MESH: u8 = 2;
/// Batch owns SDF conic runs.
pub(crate) const CLASS_ARC: u8 = 4;
impl BatchFacts {
    /// Derive the batch-set facts from the resident batches. O(total runs); run
    /// only when the batch set changes, never per frame.
    pub(crate) fn build(batches: &[GpuBatch]) -> Self {
        let instance_n = batches
            .iter()
            .flat_map(|batch| batch.instanced.iter())
            .map(|run| run.stream as usize + 1)
            .max()
            .unwrap_or(0);
        let mesh_n = batches
            .iter()
            .flat_map(|batch| batch.mesh_runs.iter())
            .map(|run| run.chunk as usize + 1)
            .max()
            .unwrap_or(0);
        let arc_n = batches
            .iter()
            .flat_map(|batch| batch.arc_runs.iter())
            .map(|run| run.stream as usize + 1)
            .max()
            .unwrap_or(0);
        let mut facts = BatchFacts {
            chunk_batches: [
                vec![Vec::new(); instance_n],
                vec![Vec::new(); mesh_n],
                vec![Vec::new(); arc_n],
            ],
            always_active: Vec::new(),
            has_line_class: false,
            has_mesh_class: false,
            converted_total: 0,
            upload_bytes: Vec::new(),
            class: Vec::new(),
            legacy_batches: Vec::new(),
            text_glyph: Vec::new(),
        };
        facts.upload_bytes = batches
            .iter()
            .map(|batch| batch.upload_size_bytes())
            .collect();
        facts.class = Vec::with_capacity(batches.len());
        facts.text_glyph = vec![0u64; batches.len().div_ceil(64)];
        for (i, batch) in batches.iter().enumerate() {
            let batch_index = i as u32;
            if batch.text_glyph {
                set_bit(&mut facts.text_glyph, batch_index);
            }
            let mut class = 0u8;
            if !batch.instanced.is_empty() {
                class |= CLASS_INSTANCED;
            }
            if !batch.mesh_runs.is_empty() {
                class |= CLASS_MESH;
            }
            if !batch.arc_runs.is_empty() {
                class |= CLASS_ARC;
            }
            facts.class.push(class);
            if class == 0 {
                facts.legacy_batches.push(batch_index);
            }
            for run in &batch.instanced {
                facts.chunk_batches[0][run.stream as usize].push(batch_index);
            }
            for run in &batch.mesh_runs {
                facts.chunk_batches[1][run.chunk as usize].push(batch_index);
            }
            for run in &batch.arc_runs {
                facts.chunk_batches[2][run.stream as usize].push(batch_index);
            }
            let converted = !batch.instanced.is_empty() || !batch.mesh_runs.is_empty();
            if converted {
                facts.converted_total += 1;
            }
            facts.has_line_class |= !batch.instanced.is_empty();
            facts.has_mesh_class |= !batch.mesh_runs.is_empty();
            // Charge independent of the cull: legacy line quads are always charged
            // (`batch_budget_vertices` line-quad term) and a legacy mesh
            // (`mesh_runs` empty) is never culled (`mesh_batch_visible`).
            if batch.line_quad_count > 0
                || (batch.mesh_runs.is_empty() && batch.topology == RenderTopology::Mesh)
            {
                facts.always_active.push(batch_index);
            }
        }
        facts
    }

    /// Whether batch `index` belongs to the text-glyph display class. An index
    /// past the batch-set table (an overlay batch) is not text.
    ///
    /// Production clears the bitset word-wise in [`EncodeEmitMask::rebuild`];
    /// this per-batch accessor is the contract used by tests.
    #[allow(dead_code)]
    pub(crate) fn is_text_glyph(&self, index: usize) -> bool {
        match self.text_glyph.get(index / 64) {
            Some(word) => (word >> (index % 64)) & 1 == 1,
            None => false,
        }
    }
}
/// The per-frame set of batches that participate in the encode pass.
///
/// A batch participates iff it owns **no runs** (it takes the legacy branch, which
/// flushes the pending coalesced runs and draws its legacy buffers) or at least
/// one of its runs survives this frame's cull. A batch with runs whose runs are
/// **all** culled is a pure no-op in the encode loop: its per-class branch only
/// bumps the reporting counters, issues no draw and touches no pending run, so
/// skipping it cannot change the emitted work.
///
/// This is exactly [`batch_has_visible_work`]. That predicate is the **right** one
/// here (unlike the segmented planner's gap logic, where a fully-culled converted
/// batch with legacy quads is still charged).
pub(crate) struct EncodeEmitMask {
    /// The cull removed nothing, so every batch keeps its runs and participates.
    /// The bitset stays empty and [`EncodeEmitMask::participates`] returns true.
    all: bool,
    bits: Vec<u64>,
    /// Number of batches the mask describes (the base-only `BatchFacts` length).
    /// An index at or past it is an overlay batch, which the mask intentionally
    /// admits; see [`EncodeEmitMask::participates`].
    len: usize,
}
impl Default for EncodeEmitMask {
    fn default() -> Self {
        // A never-rebuilt mask must not skip anything (and must not index an empty
        // bitset), so it starts in the `all` state.
        EncodeEmitMask {
            all: true,
            bits: Vec::new(),
            len: 0,
        }
    }
}
pub(crate) fn set_bit(bits: &mut [u64], index: u32) {
    bits[index as usize / 64] |= 1u64 << (index % 64);
}
impl EncodeEmitMask {
    /// Rebuild the mask for this frame's `cull`, reusing `self.bits`.
    pub(crate) fn rebuild(&mut self, facts: &BatchFacts, cull: &ChunkCull) {
        // The mask describes exactly the base-only facts; any larger index is an
        // overlay batch and is admitted by `participates`.
        self.len = facts.class.len();
        if !cull.any_culled() && !cull.hide_text {
            // Nothing was removed, so every run survives and every batch
            // participates: skip building the mask entirely.
            self.all = true;
            self.bits.clear();
            return;
        }
        self.all = false;
        self.bits.clear();
        self.bits.resize(facts.class.len().div_ceil(64), 0);
        // Run-free batches take the legacy branch; `always_active` covers the
        // cull-independent charge cases (legacy line quads, legacy mesh) so a batch
        // with `line_quad_count > 0` is never skipped even in the synthetic case
        // where it also owns runs. Both are supersets of "takes the legacy branch".
        for &b in &facts.legacy_batches {
            set_bit(&mut self.bits, b);
        }
        for &b in &facts.always_active {
            set_bit(&mut self.bits, b);
        }
        for c in 0..facts.chunk_batches[0].len() {
            if cull.stream_visible(c) {
                for &b in &facts.chunk_batches[0][c] {
                    set_bit(&mut self.bits, b);
                }
            }
        }
        for c in 0..facts.chunk_batches[1].len() {
            if cull.mesh_visible(c) {
                for &b in &facts.chunk_batches[1][c] {
                    set_bit(&mut self.bits, b);
                }
            }
        }
        for c in 0..facts.chunk_batches[2].len() {
            if cull.arc_visible(c) {
                for &b in &facts.chunk_batches[2][c] {
                    set_bit(&mut self.bits, b);
                }
            }
        }
        if cull.hide_text {
            // Navigation LOD: the glyph batches were admitted by the class/legacy
            // rules above, but this frame must not emit their draws. Clearing the
            // bits also drops them from `accepted_with_work`. The bitset and the
            // glyph table have the same word count (both `len.div_ceil(64)`).
            for (word, glyphs) in self.bits.iter_mut().zip(&facts.text_glyph) {
                *word &= !glyphs;
            }
        }
    }

    /// Whether batch `index` participates in the encode pass this frame.
    ///
    /// The mask describes the **base-only** [`BatchFacts`] (indices
    /// `0..len`), but the same encoder also serves the **overlay** pass with
    /// absolute overlay indices (`>= len`). An index past the table is an overlay
    /// batch: overlay batches are staged legacy (run-free), always participate,
    /// and must never panic or read out of bounds here.
    pub(crate) fn participates(&self, index: usize) -> bool {
        self.all
            || index >= self.len
            || match self.bits.get(index / 64) {
                Some(word) => (word >> (index % 64)) & 1 == 1,
                None => true,
            }
    }
}
/// Per-`ordered` index for the segmented planner, rebuilt whenever `ordered` is
/// rebuilt (the progressive restart / camera move). Derived from the same
/// restart, not a second invalidation truth.
///
/// The buffers are retained across restarts (the previous frame's index is taken
/// and refilled) so a camera move does not allocate ~2 MB of fresh, page-faulting
/// memory every frame.
#[derive(Default)]
pub(crate) struct OrderedPageIndex {
    /// Batch index -> its position in `ordered`, or `u32::MAX` when the batch is
    /// not drawn this frame (invisible, or outside the ordered set).
    pub(crate) batch_pos: Vec<u32>,
    /// Prefix sums of upload bytes over `ordered`: `bytes_prefix[i]` is the total
    /// upload bytes of `ordered[..i]`. Lets a page's byte charge be a range sum.
    pub(crate) bytes_prefix: Vec<usize>,
}
impl OrderedPageIndex {
    /// Build a fresh index (test/standalone use).
    #[cfg(test)]
    pub(crate) fn build(batches: &[GpuBatch], ordered: &[usize]) -> Self {
        let upload_bytes: Vec<usize> = batches
            .iter()
            .map(|batch| batch.upload_size_bytes())
            .collect();
        let mut index = OrderedPageIndex::default();
        index.rebuild(&upload_bytes, ordered);
        index
    }

    /// Refill the index for `ordered`, reusing the existing allocations.
    ///
    /// `upload_bytes` is [`BatchFacts::upload_bytes`] — the compact per-batch
    /// upload sizes, indexed by batch index.
    pub(crate) fn rebuild(&mut self, upload_bytes: &[usize], ordered: &[usize]) {
        self.batch_pos.clear();
        self.batch_pos.resize(upload_bytes.len(), u32::MAX);
        self.bytes_prefix.clear();
        self.bytes_prefix.reserve(ordered.len() + 1);
        self.bytes_prefix.push(0usize);
        for (pos, &batch) in ordered.iter().enumerate() {
            self.batch_pos[batch] = pos as u32;
            // Read from the compact `upload_bytes` table, not `batches[batch]`:
            // the resident `GpuBatch` is ~200 bytes, so a scattered read of it
            // (the frame order is not the upload order) is a DRAM miss per batch,
            // while the table is a few MB and stays in cache.
            self.bytes_prefix
                .push(self.bytes_prefix[pos] + upload_bytes[batch]);
        }
    }
}
/// Upper bound on the active-batch count for this cull: the sum of the
/// per-visible-chunk batch lists plus the always-active set. Counts a batch once
/// per visible chunk it appears in (so it over-estimates), which is exactly what
/// the fallback threshold needs.
pub(crate) fn estimated_active(facts: &BatchFacts, cull: &ChunkCull) -> usize {
    let mut count = facts.always_active.len();
    // Index by the chunk lists, not the mask: a chunk index beyond the mask is
    // reported visible by `stream_visible`/`mesh_visible`/`arc_visible`, so it
    // must be counted here too.
    for c in 0..facts.chunk_batches[0].len() {
        if cull.stream_visible(c) {
            count += facts.chunk_batches[0][c].len();
        }
    }
    for c in 0..facts.chunk_batches[1].len() {
        if cull.mesh_visible(c) {
            count += facts.chunk_batches[1][c].len();
        }
    }
    for c in 0..facts.chunk_batches[2].len() {
        if cull.arc_visible(c) {
            count += facts.chunk_batches[2][c].len();
        }
    }
    count
}
