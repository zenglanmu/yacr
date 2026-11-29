#![allow(unused_imports, unused_macros)]
use super::*;

/// Whether a batch set still owns its CPU geometry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PayloadState {
    Resident,
    /// The GPU owns the committed geometry; only metadata-only batches remain
    /// and a re-materialisation is an explicit [`MissingCpuPayload`].
    GpuOnly,
}
/// A range of batches was requested from a released (GPU-only) payload.
///
/// This is a value, not an empty result: callers must rebuild the CPU base (or
/// surface the failure) instead of staging zero geometry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MissingCpuPayload;
impl fmt::Display for MissingCpuPayload {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the resident CPU batch payload was released after the GPU commit")
    }
}
impl std::error::Error for MissingCpuPayload {}
pub(crate) struct BatchPayload {
    state: PayloadState,
    batches: Vec<Arc<RenderBatch>>,
    vertex_counts: Vec<u32>,
}
/// One immutable batch allocation (prefix or appended segment).
///
/// `len` is immutable and lives outside the lock, so batch counts and offsets
/// never touch the payload. `vertex_counts` is guarded with the payload because
/// an in-place replacement may change a batch's vertex count; reading one count
/// is O(1) under a read lock and never reads geometry.
pub(crate) struct BatchSet {
    len: usize,
    /// Bumped by [`Self::replace`] only. A payload release must not bump it:
    /// identity (and append admission) must survive the release.
    generation: AtomicU64,
    payload: RwLock<BatchPayload>,
}
impl BatchSet {
    pub(crate) fn new(batches: Vec<Arc<RenderBatch>>) -> Self {
        let vertex_counts = batches
            .iter()
            .map(|batch| u32::try_from(batch.vertices.len()).unwrap_or(u32::MAX))
            .collect();
        let len = batches.len();
        Self {
            len,
            generation: AtomicU64::new(0),
            payload: RwLock::new(BatchPayload {
                state: PayloadState::Resident,
                batches,
                vertex_counts,
            }),
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.len
    }

    pub(crate) fn vertex_count(&self, index: usize) -> Option<usize> {
        self.payload
            .read()
            .expect("batch payload lock")
            .vertex_counts
            .get(index)
            .map(|count| *count as usize)
    }

    pub(crate) fn generation(&self) -> u64 {
        self.generation.load(Ordering::Acquire)
    }

    pub(crate) fn has_payload(&self) -> bool {
        self.payload.read().expect("batch payload lock").state == PayloadState::Resident
    }

    pub(crate) fn metadata(&self) -> Vec<Arc<RenderBatch>> {
        self.payload
            .read()
            .expect("batch payload lock")
            .batches
            .clone()
    }

    pub(crate) fn batch_at(&self, index: usize) -> Option<Arc<RenderBatch>> {
        self.payload
            .read()
            .expect("batch payload lock")
            .batches
            .get(index)
            .cloned()
    }

    pub(crate) fn resident(&self) -> Result<Vec<Arc<RenderBatch>>, MissingCpuPayload> {
        let payload = self.payload.read().expect("batch payload lock");
        if payload.state != PayloadState::Resident {
            return Err(MissingCpuPayload);
        }
        Ok(payload.batches.clone())
    }

    pub(crate) fn materialize(
        &self,
        start: usize,
        end: usize,
    ) -> Result<Vec<RenderBatch>, MissingCpuPayload> {
        let payload = self.payload.read().expect("batch payload lock");
        if start >= end {
            return Ok(Vec::new());
        }
        if payload.state != PayloadState::Resident {
            return Err(MissingCpuPayload);
        }
        Ok(payload.batches[start..end]
            .iter()
            .map(|batch| (**batch).clone())
            .collect())
    }

    pub(crate) fn replace(&self, index: usize, batch: Arc<RenderBatch>) -> bool {
        let mut payload = self.payload.write().expect("batch payload lock");
        if index >= payload.batches.len() {
            return false;
        }
        payload.vertex_counts[index] = u32::try_from(batch.vertices.len()).unwrap_or(u32::MAX);
        payload.batches[index] = batch;
        drop(payload);
        self.generation.fetch_add(1, Ordering::AcqRel);
        true
    }

    /// Drop every geometry payload, keeping metadata-only batches.
    ///
    /// Idempotent. Returns the approximate bytes released (for diagnostics).
    pub(crate) fn release(&self) -> usize {
        let mut payload = self.payload.write().expect("batch payload lock");
        if payload.state != PayloadState::Resident {
            return 0;
        }
        let mut released = 0usize;
        for batch in payload.batches.iter_mut() {
            released = released.saturating_add(batch.approx_bytes());
            *batch = Arc::new(batch.metadata_only());
        }
        payload.state = PayloadState::GpuOnly;
        drop(payload);
        // Replacing a batch Arc during release changes no identity: the
        // generation stays put, so append admission and flags-only publication
        // still see the same resident scene.
        released
    }
}
/// One segment appended after the prefix: the committed delta it came from
/// (retained for its stamp) plus its batches, one `Arc` per batch.
#[derive(Clone)]
pub(crate) struct Segment {
    pub(crate) delta: Arc<SceneDelta>,
    pub(crate) batches: Arc<BatchSet>,
    /// The set generation this scene saw when the segment was created or
    /// replaced. Shared sets mean a live generation read would be seen by every
    /// clone; the snapshot is what distinguishes a scene from a later mutation.
    pub(crate) generation: u64,
}
/// The committed base: one shared prefix plus the segments appended since it.
///
/// A full build produces a prefix and no segments. An accepted incremental
/// append pushes one segment; the prefix is never re-materialised, which is
/// what makes the append O(changed) instead of O(scene).
#[derive(Clone)]
pub struct ResidentScene {
    pub(crate) prefix: Arc<SceneDelta>,
    /// The prefix's batches, one `Arc` per batch, in resident order.
    pub(crate) prefix_batches: Arc<BatchSet>,
    /// The prefix set generation this scene saw (identity snapshot).
    pub(crate) prefix_generation: u64,
    pub(crate) appended: Vec<Segment>,
}
