#![allow(unused_imports, unused_macros)]
use super::*;

impl ResidentScene {
    /// A resident scene made of one prefix and no appended segments (a full
    /// build), **consuming** the delta.
    ///
    /// The batches move into their per-batch `Arc`s (no deep copy), and the
    /// retained prefix `SceneDelta` keeps the whole-segment facts (`stamp`,
    /// `images`, `masks`) with `added` emptied: the batch payload is the
    /// per-batch `Arc` list, so the scene never stores every batch twice.
    pub fn from_owned(delta: SceneDelta) -> Self {
        let SceneDelta {
            stamp,
            added,
            images,
            masks,
        } = delta;
        let prefix_batches = Arc::new(BatchSet::new(added.into_iter().map(Arc::new).collect()));
        Self {
            prefix: Arc::new(SceneDelta {
                stamp,
                added: Vec::new(),
                images,
                masks,
            }),
            prefix_batches,
            prefix_generation: 0,
            appended: Vec::new(),
        }
    }

    /// [`Self::from_owned`] for callers that hold the delta behind an `Arc`.
    ///
    /// The batches are cloned once (the `Arc` cannot be consumed), so the
    /// controller's full build uses [`Self::from_owned`] instead. The retained
    /// prefix delta still has `added` emptied — see [`Self::from_owned`].
    pub fn from_prefix(prefix: Arc<SceneDelta>) -> Self {
        Self::from_owned((*prefix).clone())
    }

    /// Append one committed segment without touching the prefix.
    ///
    /// The segment must not grow the resident raster sets: the engine does not
    /// re-upload images/masks on an append, so an appended `ImageBatch`/
    /// `MaskBatch` would be a silent partial success.
    ///
    /// The per-entity delta is converted to one `Arc` per batch. The retained
    /// segment delta is reduced to its stamp: keeping the original
    /// `Arc<SceneDelta>` would retain a second copy of the same `added`
    /// geometry for the lifetime of the segment.
    pub fn push_appended(&mut self, segment: Arc<SceneDelta>) {
        debug_assert!(
            segment.images.is_empty() && segment.masks.is_empty(),
            "an appended segment must not carry images/masks (the append path never \
             re-uploads them)"
        );
        let batches = Arc::new(BatchSet::new(
            segment.added.iter().cloned().map(Arc::new).collect(),
        ));
        let delta = Arc::new(SceneDelta {
            stamp: segment.stamp.clone(),
            added: Vec::new(),
            images: Vec::new(),
            masks: Vec::new(),
        });
        self.appended.push(Segment {
            delta,
            batches,
            generation: 0,
        });
    }

    /// The shared prefix's whole-segment facts. The engine retains this exact
    /// `Arc` as its applied base identity, and the renderer reads `images`/
    /// `masks` from it.
    ///
    /// Its `added` list is **empty by construction**: the batch payload is the
    /// per-batch `Arc` list (see [`Self::from_owned`]).
    pub fn prefix_delta(&self) -> &Arc<SceneDelta> {
        &self.prefix
    }

    /// Number of segments appended after the prefix.
    pub fn appended_len(&self) -> usize {
        self.appended.len()
    }

    /// Total number of resident base batches across the prefix and every segment.
    pub fn batch_len(&self) -> usize {
        self.prefix_batches.len()
            + self
                .appended
                .iter()
                .map(|segment| segment.batches.len())
                .sum::<usize>()
    }

    /// Vertex count of the batch at a resident index, without touching geometry.
    pub fn vertex_count(&self, index: usize) -> Option<usize> {
        if let Some(count) = self.prefix_batches.vertex_count(index) {
            return Some(count);
        }
        let mut cursor = self.prefix_batches.len();
        for segment in &self.appended {
            if index < cursor + segment.batches.len() {
                return segment.batches.vertex_count(index - cursor);
            }
            cursor += segment.batches.len();
        }
        None
    }

    /// Every resident batch's metadata, in resident order.
    ///
    /// Works after a payload release (the released sets keep metadata-only
    /// batches). Geometry readers must use [`Self::resident_batches`] or
    /// [`Self::materialized`], which report [`MissingCpuPayload`].
    pub fn metadata(&self) -> Vec<Arc<RenderBatch>> {
        let mut batches = self.prefix_batches.metadata();
        for segment in &self.appended {
            batches.extend(segment.batches.metadata());
        }
        batches
    }

    /// Every resident batch with its CPU geometry, or [`MissingCpuPayload`].
    pub fn resident_batches(&self) -> Result<Vec<Arc<RenderBatch>>, MissingCpuPayload> {
        let mut batches = self.prefix_batches.resident()?;
        for segment in &self.appended {
            batches.extend(segment.batches.resident()?);
        }
        Ok(batches)
    }

    /// Materialise a bounded batch range as owned [`RenderBatch`] values.
    ///
    /// The engine stages at most 256 batches / 262,144 vertices per piece, so
    /// cloning the contents of one bounded piece costs O(piece) and is accepted.
    /// A released range is an explicit [`MissingCpuPayload`], never an empty
    /// piece; a requested range past the end is clipped (never fabricated).
    pub fn materialized(&self, range: Range<usize>) -> Result<Vec<RenderBatch>, MissingCpuPayload> {
        let len = self.batch_len();
        let start = range.start.min(len);
        let end = range.end.min(len);
        if start >= end {
            return Ok(Vec::new());
        }
        let mut out = Vec::with_capacity(end - start);
        let mut cursor = 0usize;
        let prefix_end = self.prefix_batches.len();
        if start < prefix_end {
            let local_end = end.min(prefix_end);
            out.extend(self.prefix_batches.materialize(start, local_end)?);
        }
        cursor += prefix_end;
        for segment in &self.appended {
            if cursor >= end {
                break;
            }
            let segment_end = cursor + segment.batches.len();
            if end > cursor {
                let local_start = start.saturating_sub(cursor);
                let local_end = end.min(segment_end) - cursor;
                if local_start < local_end {
                    out.extend(segment.batches.materialize(local_start, local_end)?);
                }
            }
            cursor = segment_end;
        }
        Ok(out)
    }

    /// The resident batch at `index`, in resident order.
    pub(crate) fn batch_at(&self, index: usize) -> Option<Arc<RenderBatch>> {
        if let Some(batch) = self.prefix_batches.batch_at(index) {
            return Some(batch);
        }
        let mut cursor = self.prefix_batches.len();
        for segment in &self.appended {
            if index < cursor + segment.batches.len() {
                return segment.batches.batch_at(index - cursor);
            }
            cursor += segment.batches.len();
        }
        None
    }

    /// The resident batch at `index`, in resident order.
    ///
    /// Test/bookkeeping helper; production staging uses [`Self::materialized`].
    pub fn batch_metadata_at(&self, index: usize) -> Option<Arc<RenderBatch>> {
        self.batch_at(index)
    }

    /// Replace the resident batch at `index` with `batch`, in O(1) (plus the
    /// O(#segments) segment lookup): no other batch is cloned or moved.
    ///
    /// Returns `false` when `index` is out of range, in which case nothing is
    /// modified. The caller must have validated the whole replacement first: a
    /// batch swap is not reversible from here.
    ///
    /// A replacement changes the resident scene's identity ([`Self::same_as`])
    /// because the owning `BatchSet`'s content generation advances. That is
    /// deliberate: the engine's exact-predecessor append admission must not
    /// treat a scene whose geometry was overwritten as the allocation it last
    /// committed.
    pub fn replace_batch(&mut self, index: usize, batch: Arc<RenderBatch>) -> bool {
        let mut cursor = self.prefix_batches.len();
        if index < cursor {
            let replaced = self.prefix_batches.replace(index, batch);
            if replaced {
                self.prefix_generation = self.prefix_batches.generation();
            }
            return replaced;
        }
        for segment in &mut self.appended {
            if index < cursor + segment.batches.len() {
                let replaced = segment.batches.replace(index - cursor, batch);
                if replaced {
                    segment.generation = segment.batches.generation();
                }
                return replaced;
            }
            cursor += segment.batches.len();
        }
        false
    }

    /// Release every CPU geometry payload (prefix and appended segments).
    ///
    /// Idempotent. The scene's identity and batch counts are unchanged; only
    /// [`Self::materialized`]/[`Self::resident_batches`] start reporting
    /// [`MissingCpuPayload`]. Returns the approximate bytes released.
    pub fn release_payload(&self) -> usize {
        let mut released = self.prefix_batches.release();
        for segment in &self.appended {
            released = released.saturating_add(segment.batches.release());
        }
        released
    }

    /// Whether every resident batch still owns its CPU geometry.
    pub fn has_cpu_payload(&self) -> bool {
        self.prefix_has_cpu_payload()
            && self
                .appended
                .iter()
                .all(|segment| segment.batches.has_payload())
    }

    /// Whether the prefix (the part a full re-stage must materialise first)
    /// still owns its CPU geometry. An append only stages its tail, so a
    /// released prefix is still a valid append predecessor.
    pub fn prefix_has_cpu_payload(&self) -> bool {
        self.prefix_batches.has_payload()
    }

    /// Current payload state (mixed scenes report `GpuOnly`).
    pub fn payload_state(&self) -> PayloadState {
        if self.has_cpu_payload() {
            PayloadState::Resident
        } else {
            PayloadState::GpuOnly
        }
    }

    /// The resident image draw items. Always the prefix's: an appended segment
    /// never carries any.
    pub fn images(&self) -> &[ImageBatch] {
        &self.prefix.images
    }

    /// The resident wipeout masks. Always the prefix's: an appended segment never
    /// carries any.
    pub fn masks(&self) -> &[MaskBatch] {
        &self.prefix.masks
    }

    /// The stamp of the newest committed content: the last appended segment's
    /// stamp, or the prefix's when nothing was appended.
    pub fn stamp(&self) -> &TaskStamp {
        self.appended
            .last()
            .map_or(&self.prefix.stamp, |segment| &segment.delta.stamp)
    }

    /// Whether `other` is the **same** resident scene: the same prefix
    /// allocation, the same segment allocations in the same order, the same
    /// `BatchSet` allocations, and the same per-set content generation.
    ///
    /// A payload release changes none of those. A replaced batch advances its
    /// set's generation, so the scene is a different base; an accepted append
    /// keeps the predecessor's prefix and adds one segment.
    pub fn same_as(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.prefix, &other.prefix)
            && Arc::ptr_eq(&self.prefix_batches, &other.prefix_batches)
            && self.prefix_generation == other.prefix_generation
            && self.appended.len() == other.appended.len()
            && self
                .appended
                .iter()
                .zip(&other.appended)
                .all(|(left, right)| {
                    Arc::ptr_eq(&left.delta, &right.delta)
                        && Arc::ptr_eq(&left.batches, &right.batches)
                        && left.generation == right.generation
                })
    }

    /// Materialise the whole resident scene as one [`SceneDelta`].
    ///
    /// O(scene) by construction: for byte-identity checks against a full build
    /// (tests, exporters), never on the append path. A released payload is an
    /// explicit error rather than an empty delta.
    pub fn to_delta(&self) -> Result<SceneDelta, MissingCpuPayload> {
        let added = self
            .resident_batches()?
            .into_iter()
            .map(|batch| (*batch).clone())
            .collect();
        Ok(SceneDelta {
            stamp: self.stamp().clone(),
            added,
            images: self.prefix.images.clone(),
            masks: self.prefix.masks.clone(),
        })
    }
}
