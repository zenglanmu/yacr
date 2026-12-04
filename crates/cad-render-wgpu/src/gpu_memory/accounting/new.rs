#![allow(unused_imports, unused_macros)]
use super::*;

impl GpuMemoryLedger {
    /// A ledger policing a resolved policy: the budget in force plus the rule that
    /// produced it and the probed VRAM it was derived from.
    pub(crate) fn new(resolved: ResolvedBudget, vram: Option<VramSummary>) -> Self {
        Self {
            categories: std::array::from_fn(|_| AtomicU64::new(0)),
            total_bytes: AtomicU64::new(0),
            peak_bytes: AtomicU64::new(0),
            cap_bytes: AtomicU64::new(resolved.budget.cap_bytes.unwrap_or(u64::MAX)),
            refuse_at_bits: AtomicU32::new(resolved.budget.refuse_at.to_bits()),
            budget_source: AtomicU8::new(resolved.source.code()),
            budget_percent: AtomicU8::new(resolved.percent.unwrap_or(0)),
            vram_bytes: AtomicU64::new(vram.map_or(u64::MAX, |vram| vram.total_bytes)),
            vram_all_heaps_bytes: AtomicU64::new(
                vram.map_or(u64::MAX, |vram| vram.all_device_local_bytes),
            ),
            last_refusal: Mutex::new(None),
        }
    }

    /// Charge `bytes` against `category` and return the drop guard that releases
    /// it again.
    ///
    /// Called immediately after the resource is created, so the ledger's peak
    /// includes the transient of a re-upload (old resident scene + staged one).
    pub(crate) fn charge(self: &Arc<Self>, category: GpuMemoryCategory, bytes: u64) -> GpuCharge {
        self.add(category, bytes);
        GpuCharge {
            ledger: Arc::clone(self),
            category,
            bytes,
        }
    }

    fn add(&self, category: GpuMemoryCategory, bytes: u64) {
        if bytes == 0 {
            return;
        }
        self.categories[category.index()].fetch_add(bytes, Ordering::Relaxed);
        let total = self.total_bytes.fetch_add(bytes, Ordering::Relaxed) + bytes;
        self.peak_bytes.fetch_max(total, Ordering::Relaxed);
    }

    fn release(&self, category: GpuMemoryCategory, bytes: u64) {
        if bytes == 0 {
            return;
        }
        // Saturating: a release can never drive the counter below zero, even if a
        // future charge site is ever mismatched. A saturated counter is a bug in
        // the charge sites, not a reason to underflow in a status report.
        saturating_sub(&self.categories[category.index()], bytes);
        saturating_sub(&self.total_bytes, bytes);
    }

    /// Renderer-accounted device bytes right now.
    pub(crate) fn used_bytes(&self) -> u64 {
        self.total_bytes.load(Ordering::Relaxed)
    }

    /// Highest renderer-accounted total observed so far.
    pub(crate) fn peak_bytes(&self) -> u64 {
        self.peak_bytes.load(Ordering::Relaxed)
    }

    /// Per-category accounting, indexed by [`GpuMemoryCategory::index`].
    pub(crate) fn category_bytes(&self) -> [u64; GpuMemoryCategory::COUNT] {
        std::array::from_fn(|index| self.categories[index].load(Ordering::Relaxed))
    }

    /// The live budget policy.
    pub(crate) fn budget(&self) -> GpuBudget {
        let cap = self.cap_bytes.load(Ordering::Relaxed);
        GpuBudget {
            cap_bytes: (cap != u64::MAX).then_some(cap),
            refuse_at: f32::from_bits(self.refuse_at_bits.load(Ordering::Relaxed)),
        }
    }

    /// The live policy together with the rule that produced its cap.
    pub(crate) fn resolved(&self) -> ResolvedBudget {
        let percent = self.budget_percent.load(Ordering::Relaxed);
        ResolvedBudget {
            budget: self.budget(),
            source: BudgetSource::from_code(self.budget_source.load(Ordering::Relaxed)),
            percent: (percent != 0).then_some(percent),
        }
    }

    /// The probed VRAM proxy (largest device-local heap), if the backend answered.
    pub(crate) fn vram_bytes(&self) -> Option<u64> {
        let vram = self.vram_bytes.load(Ordering::Relaxed);
        (vram != u64::MAX).then_some(vram)
    }

    /// The probed sum of every device-local heap, if the backend answered.
    pub(crate) fn vram_all_heaps_bytes(&self) -> Option<u64> {
        let vram = self.vram_all_heaps_bytes.load(Ordering::Relaxed);
        (vram != u64::MAX).then_some(vram)
    }

    /// Both probed VRAM numbers (the proxy and the transparency sum).
    fn vram_summary(&self) -> Option<VramSummary> {
        Some(VramSummary {
            total_bytes: self.vram_bytes()?,
            all_device_local_bytes: self.vram_all_heaps_bytes()?,
        })
    }

    /// Replace the budget policy **and** its provenance (see
    /// [`GpuBudgetConfig::resolve`](super::super::GpuBudgetConfig::resolve)).
    pub(crate) fn set_resolved(&self, resolved: ResolvedBudget, vram: Option<VramSummary>) {
        self.cap_bytes.store(
            resolved.budget.cap_bytes.unwrap_or(u64::MAX),
            Ordering::Relaxed,
        );
        self.refuse_at_bits
            .store(resolved.budget.refuse_at.to_bits(), Ordering::Relaxed);
        self.budget_source
            .store(resolved.source.code(), Ordering::Relaxed);
        self.budget_percent
            .store(resolved.percent.unwrap_or(0), Ordering::Relaxed);
        self.vram_bytes.store(
            vram.map_or(u64::MAX, |vram| vram.total_bytes),
            Ordering::Relaxed,
        );
        self.vram_all_heaps_bytes.store(
            vram.map_or(u64::MAX, |vram| vram.all_device_local_bytes),
            Ordering::Relaxed,
        );
    }

    /// Replace the budget policy verbatim (the legacy
    /// [`Renderer::set_gpu_budget`](crate::Renderer::set_gpu_budget) shape).
    ///
    /// The provenance becomes [`BudgetSource::ExplicitBytes`] (the caller chose
    /// the number) and the percentage is cleared. A previously probed VRAM view is
    /// retained: it still describes the card, even though the cap no longer
    /// derives from it.
    pub(crate) fn set_budget(&self, budget: GpuBudget) {
        self.set_resolved(ResolvedBudget::explicit(budget), self.vram_summary());
    }

    /// Admit (or refuse) an allocation of `parts` **before** it is created.
    ///
    /// `parts` are the `(category, bytes)` pieces the caller is about to allocate.
    /// The verdict is taken against `used + Σ bytes > limit`, where `limit` is the
    /// effective threshold of the configured budget; an uncapped budget always
    /// admits.
    ///
    /// A refusal is recorded ([`Self::refusal`]) so a caller on a `Result<_,
    /// CadError>` path (where the crate cannot widen the error type) can still
    /// read the structured facts instead of parsing a message.
    pub(crate) fn admit(&self, parts: &[(GpuMemoryCategory, u64)]) -> Result<(), GpuMemoryRefusal> {
        let resolved = self.resolved();
        let budget = resolved.budget;
        let Some(limit_bytes) = budget.effective_limit_bytes() else {
            return Ok(());
        };
        let requested_bytes = parts
            .iter()
            .fold(0u64, |sum, (_, bytes)| sum.saturating_add(*bytes));
        if requested_bytes == 0 {
            // Nothing is being allocated, so there is nothing to refuse: a ledger
            // already past a tightened cap must not reject every empty request
            // (a converted batch owns no per-batch buffers at all).
            return Ok(());
        }
        let used_bytes = self.used_bytes();
        if used_bytes.saturating_add(requested_bytes) <= limit_bytes {
            return Ok(());
        }
        // Name the heaviest part: that is the allocation a reader should look at.
        let category = parts
            .iter()
            .max_by_key(|(_, bytes)| *bytes)
            .map(|(category, _)| *category)
            .unwrap_or(GpuMemoryCategory::Other);
        let refusal = GpuMemoryRefusal::budget(
            category,
            used_bytes,
            requested_bytes,
            &budget,
            resolved.source,
            limit_bytes,
        );
        self.record_refusal(refusal.clone());
        Err(refusal)
    }

    /// Record a device-reported out-of-memory refusal and return it.
    ///
    /// That is the classification of a wgpu `Error::OutOfMemory` (wgpu-core maps
    /// its internal `CreateBufferError::OutOfMemory` / `CreateTextureError::OutOfMemory`
    /// to `ErrorType::OutOfMemory`, wgpu-core-30.0.1
    /// `src/device/resource.rs:712-717`), so it is never reported as a generic
    /// frame error.
    pub(crate) fn device_out_of_memory(
        &self,
        category: GpuMemoryCategory,
        requested_bytes: u64,
        device_message: String,
    ) -> GpuMemoryRefusal {
        let refusal = GpuMemoryRefusal::device_oom(
            category,
            self.used_bytes(),
            requested_bytes,
            &self.budget(),
            device_message,
        );
        self.record_refusal(refusal.clone());
        refusal
    }

    /// The most recent refusal (application budget or device OOM), if the
    /// following operations have not cleared it.
    pub(crate) fn refusal(&self) -> Option<GpuMemoryRefusal> {
        self.last_refusal
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    /// Drop the recorded refusal (called when a staging attempt succeeds, so a
    /// stale verdict is never reported as the current one).
    pub(crate) fn clear_refusal(&self) {
        *self
            .last_refusal
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
    }

    fn record_refusal(&self, refusal: GpuMemoryRefusal) {
        *self
            .last_refusal
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(refusal);
    }

    /// Build the public report.
    ///
    /// `device_present` selects [`GpuMemorySource::Accounted`];
    /// `allocator` (when the backend produced one) is attached as the cross-check
    /// for the whole `Device`, never substituted for the accounting.
    pub(crate) fn report(
        &self,
        device_present: bool,
        allocator: Option<AllocatorFacts>,
    ) -> GpuMemoryReport {
        let category_bytes = self.category_bytes();
        let texture_bytes: u64 = GpuMemoryCategory::ALL
            .iter()
            .filter(|category| category.is_texture())
            .map(|category| category_bytes[category.index()])
            .sum();
        let total_bytes = self.used_bytes();
        let resolved = self.resolved();
        let source = if device_present {
            GpuMemorySource::Accounted
        } else if allocator.is_some() {
            GpuMemorySource::AllocatorReport
        } else {
            GpuMemorySource::Estimate
        };
        GpuMemoryReport {
            buffer_bytes: total_bytes.saturating_sub(texture_bytes),
            texture_bytes,
            total_bytes,
            peak_bytes: self.peak_bytes(),
            reserved_bytes: allocator.map(|facts| facts.reserved_bytes),
            allocator_total_bytes: allocator.map(|facts| facts.allocated_bytes),
            budget_bytes: resolved.budget.effective_limit_bytes(),
            cap_bytes: resolved.budget.cap_bytes,
            budget_source: resolved.source,
            vram_bytes: self.vram_bytes(),
            vram_all_heaps_bytes: self.vram_all_heaps_bytes(),
            budget_percent: resolved.percent,
            source,
            category_bytes,
        }
    }
}
/// `atomic -= bytes`, saturating at zero (the standard library's `fetch_update`
/// equivalent without the deprecated name).
pub(crate) fn saturating_sub(atomic: &AtomicU64, bytes: u64) {
    let mut current = atomic.load(Ordering::Relaxed);
    loop {
        let next = current.saturating_sub(bytes);
        match atomic.compare_exchange_weak(current, next, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return,
            Err(observed) => current = observed,
        }
    }
}
/// A charge against one ledger category, released when dropped.
///
/// Holds the bytes it added, so the release is exactly symmetric with the charge
/// and never re-derives a size from a resource that may have been resized. It is
/// deliberately **not** `Clone`: one GPU allocation has exactly one owner, and a
/// cloned handle (an image quad's copy of its shared texture handle, or an
/// accelerated stream pointing at a segment's buffer) must not double-count it.
#[derive(Debug)]
pub(crate) struct GpuCharge {
    ledger: Arc<GpuMemoryLedger>,
    category: GpuMemoryCategory,
    bytes: u64,
}
impl Drop for GpuCharge {
    fn drop(&mut self) {
        self.ledger.release(self.category, self.bytes);
    }
}
/// Exact device bytes one texture occupies: the **sum over every mip level** of
/// `block copy size × blocks × layers × samples`.
///
/// Derived from the **created handle** (`Texture::size`/`format`/…), so it cannot
/// drift from the descriptor that produced it. A full chain is approximately
/// `4/3` of level 0, never `level 0 × mip_level_count`: the old multiplication
/// charged a 5143×5148 RGBA chain `1.38 GB` where the real allocation is
/// `~140 MB`, which made the application budget refuse drawings that fit.
pub fn texture_bytes(texture: &wgpu::Texture) -> u64 {
    texture_alloc_bytes(
        texture.format(),
        texture.size(),
        texture.mip_level_count(),
        texture.sample_count(),
    )
}
/// The same arithmetic over a descriptor's parts, for a **pre-flight** budget
/// request (before the texture exists).
pub(crate) fn texture_alloc_bytes(
    format: wgpu::TextureFormat,
    size: wgpu::Extent3d,
    mip_level_count: u32,
    sample_count: u32,
) -> u64 {
    let Some(block_bytes) = format.block_copy_size(None) else {
        return 0;
    };
    let (block_width, block_height) = format.block_dimensions();
    let levels = mip_level_count.max(1);
    let mut texel_bytes = 0u64;
    for level in 0..levels {
        let width = (size.width >> level).max(1);
        let height = (size.height >> level).max(1);
        let width_blocks = u64::from(width).div_ceil(u64::from(block_width));
        let height_blocks = u64::from(height).div_ceil(u64::from(block_height));
        texel_bytes = texel_bytes.saturating_add(
            width_blocks
                .saturating_mul(height_blocks)
                .saturating_mul(u64::from(block_bytes)),
        );
    }
    texel_bytes
        .saturating_mul(u64::from(size.depth_or_array_layers))
        .saturating_mul(u64::from(sample_count))
}
