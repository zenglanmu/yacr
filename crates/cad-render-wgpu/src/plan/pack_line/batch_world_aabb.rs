#![allow(unused_imports, unused_macros)]
use super::*;

/// World-space AABB of one batch (`local_origin + vertex`), as `(min, max)`.
///
/// The wireframe `edges` positions are included too: for a body they are the
/// stored edge set, which can reach outside the display triangles, and the
/// instance chunk's AABB drives per-frame culling.
pub(crate) fn batch_world_aabb(batch: &cad_scene::RenderBatch) -> ([f64; 3], [f64; 3]) {
    let o = [
        batch.local_origin.x,
        batch.local_origin.y,
        batch.local_origin.z,
    ];
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for vertex in batch.vertices.iter().chain(batch.edges.iter()) {
        for axis in 0..3 {
            let world = o[axis] + f64::from(vertex[axis]);
            min[axis] = min[axis].min(world);
            max[axis] = max[axis].max(world);
        }
    }
    (min, max)
}
/// Half the AABB diagonal: the radius of the sphere about the AABB midpoint
/// that contains the whole box, and so the largest `|world - midpoint|`.
pub(crate) fn aabb_half_diagonal(min: [f64; 3], max: [f64; 3]) -> f64 {
    let dx = max[0] - min[0];
    let dy = max[1] - min[1];
    let dz = max[2] - min[2];
    0.5 * (dx * dx + dy * dy + dz * dz).sqrt()
}
/// One memory- and precision-bounded static instance stream, ready to upload.
pub(crate) struct InstanceChunk {
    /// The stream's fixed-point reference ([`choose_instance_origin`]).
    pub(crate) origin: [f64; 3],
    /// Packed instances, in original batch order.
    pub(crate) instances: Vec<LineInstance>,
    /// World-space AABB of the chunk's segments, retained from the builder for
    /// per-frame view culling (see [`cull`]). A source split across several
    /// chunks carries the whole-batch AABB in every piece (conservative).
    pub(crate) aabb: WorldAabb,
}
/// A chunk under construction.
pub(crate) struct ChunkBuilder {
    /// Distinct batch indices contributing to this chunk (for the origin).
    batch_indices: Vec<usize>,
    /// `Some(origin)` while every batch shares that exact `local_origin`;
    /// `None` once two differ (the chunk is then "mixed").
    shared_origin: Option<[f64; 3]>,
    min: [f64; 3],
    max: [f64; 3],
    instances: usize,
    /// `(converted position, first segment, segment count)` in append order.
    slices: Vec<(usize, u32, u32)>,
}
impl ChunkBuilder {
    pub(crate) fn new(
        pos: usize,
        batch: usize,
        first_segment: u32,
        count: u32,
        origin: [f64; 3],
        min: [f64; 3],
        max: [f64; 3],
    ) -> Self {
        Self {
            batch_indices: vec![batch],
            shared_origin: Some(origin),
            min,
            max,
            instances: count as usize,
            slices: vec![(pos, first_segment, count)],
        }
    }

    /// Would adding `count` segments of a batch with this origin/AABB keep the
    /// chunk inside `cap` instances and — only when the result would be a
    /// mixed-origin chunk — inside `max_radius` of its midpoint? A shared-origin
    /// chunk stores batch-local coordinates, so it is never split on radius.
    pub(super) fn accepts(
        &self,
        count: u32,
        origin: [f64; 3],
        min: [f64; 3],
        max: [f64; 3],
        cap: usize,
        max_radius: f64,
    ) -> bool {
        if self.instances + count as usize > cap {
            return false;
        }
        if self.shared_origin == Some(origin) {
            return true;
        }
        let union_min = [
            self.min[0].min(min[0]),
            self.min[1].min(min[1]),
            self.min[2].min(min[2]),
        ];
        let union_max = [
            self.max[0].max(max[0]),
            self.max[1].max(max[1]),
            self.max[2].max(max[2]),
        ];
        aabb_half_diagonal(union_min, union_max) <= max_radius
    }

    pub(super) fn push(
        &mut self,
        pos: usize,
        batch: usize,
        count: u32,
        origin: [f64; 3],
        min: [f64; 3],
        max: [f64; 3],
    ) {
        if self.shared_origin != Some(origin) {
            self.shared_origin = None;
        }
        for axis in 0..3 {
            self.min[axis] = self.min[axis].min(min[axis]);
            self.max[axis] = self.max[axis].max(max[axis]);
        }
        self.batch_indices.push(batch);
        self.slices.push((pos, 0, count));
        self.instances += count as usize;
    }
}
/// Partition the converted line sources into instance-stream chunks and pack
/// them.
///
/// Chunks are built in converted order (original batch order among the converted
/// batches), so instance order preserves the draw order and adjacent runs stay
/// coalescible, but each chunk gets its own [`choose_instance_origin`] reference.
/// A source joins the current chunk only while that keeps the chunk within
/// `max_instances` segments and — for a mixed-origin chunk — within `max_radius`
/// of its AABB midpoint; otherwise it starts a new chunk. A single source with
/// more than `max_instances` segments is itself split across several chunks (one
/// run per piece). No empty chunk is ever produced.
///
/// Returns the chunks (each with its chosen origin and packed instances) and,
/// per input batch, its run list (`None` for a batch that was not converted).
///
/// `keys[i]` is `batches[i]`'s renderer pick key, packed into every instance it
/// contributes.
pub(crate) fn build_instance_chunks(
    batches: &[cad_scene::RenderBatch],
    converted: &[ConvertedLine],
    keys: &[u32],
    max_instances: usize,
    max_radius: f64,
) -> (Vec<InstanceChunk>, Vec<Option<Vec<InstanceRun>>>) {
    debug_assert_eq!(batches.len(), keys.len());
    let cap = max_instances.max(1);
    let mut builders: Vec<ChunkBuilder> = Vec::new();
    let mut current: Option<ChunkBuilder> = None;

    for (pos, source) in converted.iter().enumerate() {
        let index = source.batch;
        let batch = &batches[index];
        let count = source.segments;
        let origin = [
            batch.local_origin.x,
            batch.local_origin.y,
            batch.local_origin.z,
        ];
        let (min, max) = batch_world_aabb(batch);

        if count as usize > cap {
            // A single source beyond the cap: split it into dedicated chunks of
            // at most `cap` segments, so no stream is oversized. Each piece is a
            // separate run of the same batch.
            if let Some(chunk) = current.take() {
                builders.push(chunk);
            }
            let mut first = 0u32;
            while first < count {
                let take = (count - first).min(cap as u32);
                builders.push(ChunkBuilder::new(pos, index, first, take, origin, min, max));
                first += take;
            }
            continue;
        }

        if let Some(chunk) = current.as_mut() {
            if chunk.accepts(count, origin, min, max, cap, max_radius) {
                chunk.push(pos, index, count, origin, min, max);
                continue;
            }
        }
        if let Some(chunk) = current.take() {
            builders.push(chunk);
        }
        current = Some(ChunkBuilder::new(pos, index, 0, count, origin, min, max));
    }
    if let Some(chunk) = current.take() {
        builders.push(chunk);
    }

    let mut runs: Vec<Option<Vec<InstanceRun>>> = vec![None; batches.len()];
    let mut chunks = Vec::with_capacity(builders.len());
    for (stream, chunk) in builders.iter().enumerate() {
        let refs: Vec<&cad_scene::RenderBatch> = chunk
            .batch_indices
            .iter()
            .map(|&index| &batches[index])
            .collect();
        let origin = choose_instance_origin(&refs);
        let mut instances = Vec::with_capacity(chunk.instances);
        for &(pos, first, count) in &chunk.slices {
            let source = &converted[pos];
            let offset = instances.len() as u32;
            push_line_instances(
                &mut instances,
                &batches[source.batch],
                source.edges,
                origin,
                first,
                count,
                keys[source.batch],
            );
            runs[source.batch]
                .get_or_insert_with(Vec::new)
                .push(InstanceRun {
                    stream: stream as u32,
                    offset,
                    count,
                });
        }
        chunks.push(InstanceChunk {
            origin,
            instances,
            aabb: WorldAabb {
                min: chunk.min,
                max: chunk.max,
            },
        });
    }
    (chunks, runs)
}
/// Append one [`LineInstance`] per 2-vertex pair in the segment range
/// `[first_segment, first_segment + segment_count)` of a batch's line geometry.
///
/// With `edges = false` the pairs are consecutive entries of `batch.vertices`
/// (a `Lines`/`MeshEdges` batch). With `edges = true` they are consecutive pairs
/// of `batch.edges`, the mesh wireframe positions (`RenderBatch::edges` is a flat
/// list of independent endpoint pairs; no triangle index list is consulted).
///
/// A vertex is stored as the batch-local `f32` value when the batch's origin is
/// the stream `origin` (exact), and otherwise as `world - origin` reduced in
/// `f64` before narrowing to `f32`. Either way the camera-relative subtraction
/// never happens in the shader at large magnitudes. `origin` is the chunk's
/// [`choose_instance_origin`]. The range lets a batch larger than a stream's
/// instance cap be split across chunks. `pick_key` is the batch's renderer pick
/// key, packed per instance so the id pass and the flag tint can resolve a
/// fragment without a per-batch draw.
pub(crate) fn push_line_instances(
    out: &mut Vec<LineInstance>,
    batch: &cad_scene::RenderBatch,
    edges: bool,
    origin: [f64; 3],
    first_segment: u32,
    segment_count: u32,
    pick_key: u32,
) {
    let [r, g, b] = renderer_color(batch.color);
    let rgba = [r, g, b, clamp_alpha(batch.alpha)];
    let width = if batch.lineweight.is_finite() {
        batch.lineweight.max(0.0)
    } else {
        0.0
    };
    let flags = batch_instance_flags(batch);
    let o = [
        batch.local_origin.x,
        batch.local_origin.y,
        batch.local_origin.z,
    ];
    // When the batch's own origin is the stream origin, the batch-local `f32`
    // vertex is already the stream-relative position and is stored verbatim
    // (`(o + v - o)` would round at large `o` for sub-ULP `v`). Otherwise the
    // world position is reduced against the stream origin in `f64` before
    // narrowing, so the camera-relative subtraction never happens in the shader.
    let exact = o == origin;
    let position = |axis: usize, v: f32| -> f32 {
        if exact {
            v
        } else {
            (o[axis] + f64::from(v) - origin[axis]) as f32
        }
    };
    let start = first_segment as usize * 2;
    let end = start + segment_count as usize * 2;
    let push_pair = |out: &mut Vec<LineInstance>, a: [f32; 3], b: [f32; 3]| {
        let p0 = [position(0, a[0]), position(1, a[1]), position(2, a[2])];
        let p1 = [position(0, b[0]), position(1, b[1]), position(2, b[2])];
        out.push(LineInstance {
            p0_width: [p0[0], p0[1], p0[2], width],
            p1_pad: [p1[0], p1[1], p1[2], 0.0],
            rgba,
            id_flags: [pick_key, flags],
        });
    };
    let positions: &[[f32; 3]] = if edges { &batch.edges } else { &batch.vertices };
    for pair in positions[start..end].as_chunks::<2>().0 {
        push_pair(out, pair[0], pair[1]);
    }
}

// ---------------------------------------------------------------------------
// Instanced SDF conic stream (slice B: analytic circles/arcs)
// ---------------------------------------------------------------------------
//
// An eligible circle/arc travels as a `RenderTopology::Conics` batch and is
// packed into a static instance stream exactly like the instanced line path: one
// `ArcInstance` (72 B) per conic, packed as **instance-rate vertex attributes**
// (WebGL2-safe, no vertex-stage storage buffer). The vertex shader expands a
// shared unit quad to the conic's full-circle extent; the fragment shader
// computes the signed distance and discards outside the anti-aliased band (see
// `shaders/arc.wgsl` and `docs/adr/0008-sdf-conic-rendering.md`).
