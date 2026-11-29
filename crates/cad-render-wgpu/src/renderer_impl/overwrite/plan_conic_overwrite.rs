#![allow(unused_imports, unused_macros)]
use super::*;

impl Renderer {
    /// The SDF conic path: re-pack this batch's conics against each run's
    /// **stream's stored `f64` origin** and write the packed 72-byte
    /// [`ArcInstance`]s at the run's instance offset in the existing stream
    /// buffer.
    ///
    /// The rebuilt batch is the CPU mirror the old refusal claimed was missing:
    /// the caller supplies exactly the [`cad_scene::RenderBatch`] a rebuild would
    /// have staged, so its `conics` are the records the packer consumed. The run
    /// list carries the missing conic-index range too — a batch contributes its
    /// conics to its runs **in order**, so `run.count` is each run's slice length
    /// and the batch's conic order is the order. Packing is the upload path's own
    /// routine ([`push_arc_instance`]) against the stream's stored origin, so the
    /// written bytes are what a fresh upload would have produced.
    ///
    /// The batch-level gates (topology, alpha class, `mirrored`, `draw_order`)
    /// ran before this dispatch, so the conic path cannot bypass them.
    pub(crate) fn plan_conic_overwrite(
        &self,
        existing: &GpuBatch,
        batch: &cad_scene::RenderBatch,
    ) -> Result<OverwritePlan, BatchOverwriteRefusal> {
        // The conic draw path is opaque-only (`arc_batch_is_instanced`), so a
        // rebuilt batch that would no longer convert (transparent, invisible or
        // empty) is not interchangeable with a resident conic stream.
        if !arc_batch_is_instanced(batch) {
            return Err(BatchOverwriteRefusal::ConicNotUpdatable);
        }
        // One packed instance per conic in batch order, so the run coverage *is*
        // the conic count. A different count is a different conic list.
        let coverage: u64 = existing
            .arc_runs
            .iter()
            .map(|run| u64::from(run.count))
            .sum();
        if coverage != batch.conics.len() as u64 {
            return Err(BatchOverwriteRefusal::ConicNotUpdatable);
        }
        // The rebuilt conics' full extents, for the stream AABB widening. Computed
        // once: the same box is unioned into every stream the batch touches.
        let widened = batch_world_conic_aabb(batch);
        let mut writes = Vec::new();
        let mut arc_aabbs = Vec::new();
        let mut next_conic = 0usize;
        for run in &existing.arc_runs {
            let stream = self
                .scene
                .arc_streams
                .get(run.stream as usize)
                .ok_or(BatchOverwriteRefusal::ConicNotUpdatable)?;
            let end = run
                .offset
                .checked_add(run.count)
                .ok_or(BatchOverwriteRefusal::ConicNotUpdatable)?;
            if end > stream.instance_count {
                return Err(BatchOverwriteRefusal::ConicNotUpdatable);
            }
            let last = next_conic + run.count as usize;
            let mut packed = Vec::with_capacity(run.count as usize);
            for conic_index in next_conic..last {
                // The packer skips a degenerate conic (`sweep == 0` without
                // `full`, or a zero-length major axis), so a rebuild that produced
                // one would shrink the run. Refuse instead of writing a short run
                // that leaves a stale instance behind.
                if !push_arc_instance(
                    &mut packed,
                    batch,
                    conic_index,
                    stream.origin,
                    existing.pick_key,
                ) {
                    return Err(BatchOverwriteRefusal::ConicNotUpdatable);
                }
            }
            next_conic = last;
            if packed.len() != run.count as usize {
                return Err(BatchOverwriteRefusal::ConicNotUpdatable);
            }
            if !arc_instances_finite(&packed) {
                return Err(BatchOverwriteRefusal::InvalidGeometry);
            }
            // Fixed-point gate, identical to the line path: the stream's stored
            // origin is never rewritten (that would move every other batch sharing
            // the stream), so a stored coordinate beyond `MAX_STREAM_RADIUS` means
            // a rebuild would have chosen a different origin and possibly a
            // different split.
            if !arc_instances_within_stream_radius(&packed) {
                return Err(BatchOverwriteRefusal::ConicNotUpdatable);
            }
            let first = stream
                .base
                .checked_add(run.offset)
                .ok_or(BatchOverwriteRefusal::ConicNotUpdatable)?;
            let offset = u64::from(first) * u64::from(ARC_INSTANCE_STRIDE);
            let payload = arc_instance_bytes(&packed);
            let needed = offset
                .checked_add(payload.len() as u64)
                .ok_or(BatchOverwriteRefusal::ConicNotUpdatable)?;
            if stream.buffer.size() < needed {
                return Err(BatchOverwriteRefusal::ConicNotUpdatable);
            }
            writes.push((stream.buffer.clone(), offset, payload));
            if let Some(aabb) = widened {
                arc_aabbs.push((run.stream, aabb));
            }
        }
        Ok(OverwritePlan {
            writes,
            mirrors: Vec::new(),
            aabbs: Vec::new(),
            arc_aabbs,
        })
    }

    /// The resident pulled segment that owns `stream` and the whole-scene record
    /// index of its first instance, resolved by walking the pulled segments.
    ///
    /// The pulled payload is the concatenation of the resident instance streams
    /// in stream-index order, split into binding-sized segments at **whole-stream**
    /// boundaries (see `rebuild_pulled`). Each segment records its own record
    /// count, so the segment boundaries are exactly the prefix sums of
    /// `PulledLineSegment::instance_count`; a segment owns the streams whose
    /// `instance_count`s add up to that count. Every step is verified — a segment
    /// whose count does not match the streams it would cover, an out-of-range
    /// stream, or a walk that ends before the target returns `None`, and the
    /// caller refuses rather than writing a mismatched pulled record.
    ///
    /// The returned segment index is used for the containment check. The write
    /// offset itself is segment-relative (`stream.base + run.offset`): on this
    /// tier the segment's geometry buffer **is** the stream's per-run instance
    /// buffer, so there is no second whole-scene copy to address.
    pub(crate) fn pulled_stream_record_base(&self, stream: u32) -> Option<(usize, u32)> {
        let pulled = self.scene.pulled_lines.as_ref()?;
        let target = stream as usize;
        if target >= self.scene.instance_streams.len() {
            return None;
        }
        let mut cursor = 0usize;
        let mut base = 0u32;
        for (index, segment) in pulled.segments.iter().enumerate() {
            let mut covered = 0u32;
            while cursor < self.scene.instance_streams.len() && covered < segment.instance_count {
                covered =
                    covered.checked_add(self.scene.instance_streams[cursor].instance_count)?;
                cursor += 1;
            }
            if covered != segment.instance_count {
                return None;
            }
            if target < cursor {
                return Some((index, base));
            }
            base = base.checked_add(segment.instance_count)?;
        }
        None
    }
}
/// Append a whole-buffer vertex/attribute write, refusing a presence or size
/// mismatch instead of writing a short (or over-long) buffer.
pub(crate) fn push_shape_write(
    writes: &mut Vec<(wgpu::Buffer, u64, Vec<u8>)>,
    buffer: &Option<wgpu::Buffer>,
    data: &[u8],
    attribute: &'static str,
) -> Result<(), BatchOverwriteRefusal> {
    match (buffer.as_ref(), data.is_empty()) {
        (None, true) => Ok(()),
        (Some(buffer), false) if buffer.size() >= data.len() as u64 => {
            writes.push((buffer.clone(), 0, data.to_vec()));
            Ok(())
        }
        (existing, rebuilt) => Err(BatchOverwriteRefusal::AttributeShapeChanged {
            attribute,
            existing: existing.is_some(),
            rebuilt: !rebuilt,
        }),
    }
}
/// Append the triangle-index buffer write (a `u32` per index).
pub(crate) fn push_index_write(
    writes: &mut Vec<(wgpu::Buffer, u64, Vec<u8>)>,
    buffer: &Option<wgpu::Buffer>,
    indices: &[u32],
    attribute: &'static str,
) -> Result<(), BatchOverwriteRefusal> {
    let bytes: Vec<u8> = indices
        .iter()
        .flat_map(|index| index.to_le_bytes())
        .collect();
    push_shape_write(writes, buffer, &bytes, attribute)
}
/// Whether every packed instance coordinate is inside `MAX_STREAM_RADIUS` of its
/// stream origin. The stored value **is** the already-reduced `world - origin`.
pub(crate) fn instances_within_stream_radius(instances: &[LineInstance]) -> bool {
    instances.iter().all(|instance| {
        instance.p0_width[..3]
            .iter()
            .chain(&instance.p1_pad[..3])
            .all(|value| f64::from(*value).abs() <= MAX_STREAM_RADIUS)
    })
}
/// World-space AABB of an instanced line batch's vertices.
pub(crate) fn batch_world_line_aabb(batch: &cad_scene::RenderBatch) -> Option<WorldAabb> {
    let origin = [
        batch.local_origin.x,
        batch.local_origin.y,
        batch.local_origin.z,
    ];
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for vertex in &batch.vertices {
        for axis in 0..3 {
            let world = origin[axis] + f64::from(vertex[axis]);
            if !world.is_finite() {
                continue;
            }
            min[axis] = min[axis].min(world);
            max[axis] = max[axis].max(world);
        }
    }
    (0..3)
        .all(|axis| min[axis] <= max[axis])
        .then_some(WorldAabb { min, max })
}
/// Whether every packed conic field is finite. [`push_arc_instance`] narrows the
/// `f64` center/axes to `f32`; a non-finite source would become a NaN/inf
/// instance the SDF shader silently discards (after writing depth). Refused like
/// the legacy and line paths refuse non-finite geometry.
pub(crate) fn arc_instances_finite(instances: &[ArcInstance]) -> bool {
    instances.iter().all(|instance| {
        instance.center_r.iter().all(|value| value.is_finite())
            && instance.uvec.iter().all(|value| value.is_finite())
            && instance.vvec.iter().all(|value| value.is_finite())
    })
}
/// Whether every packed conic local coordinate stays inside `MAX_STREAM_RADIUS` of
/// its stream origin: the stored center offset, the major radius and the minor
/// semi-axis vector. These **are** the already-reduced `world - origin` values, or
/// magnitudes in the same units.
pub(crate) fn arc_instances_within_stream_radius(instances: &[ArcInstance]) -> bool {
    instances.iter().all(|instance| {
        instance.center_r[..3]
            .iter()
            .chain(&instance.center_r[3..4])
            .chain(&instance.vvec[..3])
            .all(|value| f64::from(*value).abs() <= MAX_STREAM_RADIUS)
    })
}
/// World-space AABB of a conic batch's full conic extents: the union of each
/// `RenderConic::world_aabb`, i.e. exactly the extent [`build_arc_chunks`] splits
/// on. `None` when no conic has a finite extent.
pub(crate) fn batch_world_conic_aabb(batch: &cad_scene::RenderBatch) -> Option<WorldAabb> {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    let mut any = false;
    for conic in &batch.conics {
        let Some((low, high)) = conic.world_aabb() else {
            continue;
        };
        any = true;
        for axis in 0..3 {
            min[axis] = min[axis].min(low[axis]);
            max[axis] = max[axis].max(high[axis]);
        }
    }
    any.then_some(WorldAabb { min, max })
}
/// Union of two world AABBs; non-finite boxes are ignored, and the result is
/// never allowed to shrink (the frame cull must stay conservative).
pub(crate) fn widen_aabb(current: WorldAabb, widened: WorldAabb) -> WorldAabb {
    let finite = |aabb: &WorldAabb| {
        aabb.min
            .iter()
            .chain(&aabb.max)
            .all(|value| value.is_finite())
    };
    if !finite(&current) {
        return widened;
    }
    if !finite(&widened) {
        return current;
    }
    WorldAabb {
        min: [
            current.min[0].min(widened.min[0]),
            current.min[1].min(widened.min[1]),
            current.min[2].min(widened.min[2]),
        ],
        max: [
            current.max[0].max(widened.max[0]),
            current.max[1].max(widened.max[1]),
            current.max[2].max(widened.max[2]),
        ],
    }
}
