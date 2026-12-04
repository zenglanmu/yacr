use super::*;

/// One device-resident merged mesh chunk: an interleaved vertex buffer, a
/// triangle index buffer rebased onto it, and the `f64` reference origin its
/// stored positions are measured from.
///
/// Uploaded once (upload/commit) and never rewritten on pan/zoom: a camera move
/// is a small uniform write only. Like [`InstanceStream`], each chunk is
/// spatially bounded (see [`build_mesh_chunks`]), so a stored coordinate is
/// within [`MAX_STREAM_RADIUS`] of `origin` and the f32 ulp stays under ~1 µm.
pub(crate) struct GpuMeshChunk {
    pub(crate) vertex_buffer: wgpu::Buffer,
    pub(crate) index_buffer: wgpu::Buffer,
    pub(crate) vertex_count: u32,
    pub(crate) index_count: u32,
    pub(crate) origin: [f64; 3],
    /// World-space AABB of the chunk's vertices, retained from the builder for
    /// per-frame view culling (see [`cull`]). Never rewritten on a camera move.
    pub(crate) aabb: WorldAabb,
    pub(crate) mirrored: bool,
    /// CPU copy of the chunk's packed vertices and rebased indices, kept so the
    /// accelerated tier's whole-scene pulled buffers can be rebuilt on every
    /// commit (including an overlay append that keeps a prefix). Only populated
    /// when the accelerated tier is live; the universal tier leaves both empty.
    pub(crate) pulled_vertices: Vec<MeshVertex>,
    pub(crate) pulled_indices: Vec<u32>,
    /// GPU memory charge of this chunk's interleaved vertex buffer.
    // Held only for its `Drop` impl, which releases the ledger charge.
    #[allow(dead_code)]
    pub(crate) vertex_charge: GpuCharge,
    /// GPU memory charge of this chunk's rebased index buffer.
    // Held only for its `Drop` impl, which releases the ledger charge.
    #[allow(dead_code)]
    pub(crate) index_charge: GpuCharge,
    /// Optional merged-chunk LOD (ADR-0114 P3b). The original buffers remain
    /// resident for picking and level 0.
    pub(crate) lod: Option<GpuMeshChunkLod>,
}

/// One merged chunk's simplified levels, ordered by increasing error.
pub(crate) struct GpuMeshChunkLod {
    pub(crate) levels: Vec<GpuMeshChunkLodLevel>,
    pub(crate) original_clusters: u64,
}

/// One GPU-resident merged-chunk level.
pub(crate) struct GpuMeshChunkLodLevel {
    pub(crate) vertex_buffer: wgpu::Buffer,
    pub(crate) index_buffer: wgpu::Buffer,
    pub(crate) index_count: u32,
    pub(crate) triangles: u32,
    pub(crate) error_world: f32,
    pub(crate) clusters: u64,
    #[allow(dead_code)]
    pub(crate) vertex_charge: GpuCharge,
    #[allow(dead_code)]
    pub(crate) index_charge: GpuCharge,
}

/// One device-resident instanced line stream plus its `f64` reference origin.
///
/// Uploaded once and never rewritten on pan/zoom: a camera move is a small
/// uniform write. The orthographic path subtracts the camera centre from
/// `origin` in `f64` before narrowing; the perspective path narrows the origin
/// first (see `FrameProjection::batch_matrix_f64`), so the `f64` guarantee is
/// Ortho-only. Each stream covers a bounded chunk ([`build_instance_chunks`]),
/// so coordinates stay within [`MAX_STREAM_RADIUS`] of `origin` and the f32 ulp
/// stays under ~1 µm (deep-zoom precision floor). Not byte-exact against the
/// legacy per-batch path for arbitrary origins (deep-zoom parity fence).
pub(crate) struct InstanceStream {
    pub(crate) buffer: wgpu::Buffer,
    pub(crate) instance_count: u32,
    pub(crate) origin: [f64; 3],
    /// World-space AABB of the chunk's segments, retained from the builder for
    /// per-frame view culling (see [`cull`]). Never rewritten on a camera move.
    pub(crate) aabb: WorldAabb,
    /// First instance of this stream within its buffer. `0` on the universal
    /// tier (each stream owns its buffer); on the accelerated tier every stream
    /// in a storage segment shares one `VERTEX | STORAGE` buffer, so a run's
    /// global instance index is `base + run.offset`.
    pub(crate) base: u32,
    /// CPU copy of the stream's packed instances, kept so the accelerated tier's
    /// whole-scene pulled line buffer can be rebuilt on every commit. Only
    /// populated when the accelerated tier is live; the universal tier leaves it
    /// empty.
    pub(crate) pulled_instances: Vec<LineInstance>,
    /// GPU memory charge of this stream's own buffer, or `None` when the buffer is
    /// a handle to an accelerated pulled storage segment (the segment owns the
    /// charge, so the shared allocation is counted exactly once).
    // Held only for its `Drop` impl, which releases the ledger charge.
    #[allow(dead_code)]
    pub(crate) buffer_charge: Option<GpuCharge>,
}

/// One device-resident SDF conic stream plus its `f64` reference origin.
///
/// Uploaded once; a camera move is a small uniform write. Each stream covers a
/// bounded chunk ([`build_arc_chunks`]), so centers stay within
/// `MAX_STREAM_RADIUS` of `origin` (f32 ulp under ~1 µm). A conic overwrite
/// rewrites runs in place against this origin and unions their AABBs; the origin
/// itself is never rewritten. Universal-tier only (no pulled variant), so `base`
/// is kept for symmetry with [`InstanceStream`] and is always `0`.
pub(crate) struct ArcStream {
    pub(crate) buffer: wgpu::Buffer,
    pub(crate) instance_count: u32,
    pub(crate) origin: [f64; 3],
    /// World-space AABB of the chunk's conic full extents, retained from the
    /// builder for per-frame view culling (see [`cull`]). Never rewritten on a
    /// camera move.
    pub(crate) aabb: WorldAabb,
    /// First instance of this stream within its buffer (always `0`: each conic
    /// stream owns its buffer).
    #[allow(dead_code)]
    pub(crate) base: u32,
    /// GPU memory charge of this stream's conic instance buffer.
    // Held only for its `Drop` impl, which releases the ledger charge.
    #[allow(dead_code)]
    pub(crate) buffer_charge: GpuCharge,
}

/// One accelerated line storage segment: a bind group over a
/// `VERTEX | STORAGE` buffer holding the [`PulledLine`] records of a run of
/// whole instance streams. A real scene can exceed
/// `max_storage_buffer_binding_size`, so the class is split into segments and
/// drawn once per segment (still `O(1)` in the chunk count, not one per chunk).
/// The same buffer is bound as the per-run instance vertex buffer (64-byte
/// layout), so the accelerated tier keeps **one** copy of the line geometry —
/// not a per-run copy plus a pulled copy.
pub(crate) struct PulledLineSegment {
    /// Group 2 of the pulled line pipeline: this segment's instances + the shared
    /// chunk table.
    pub(crate) bind_group: wgpu::BindGroup,
    pub(crate) instance_count: u32,
    /// The segment's `VERTEX | STORAGE` geometry buffer (also the per-run instance
    /// vertex buffer). Retained across admitted suffix commits so the base
    /// geometry is not re-encoded/re-uploaded.
    pub(crate) geometry_buffer: wgpu::Buffer,
    /// GPU memory charge of the segment's geometry buffer.
    // Held only for its `Drop` impl, which releases the ledger charge.
    #[allow(dead_code)]
    pub(crate) buffer_charge: GpuCharge,
}

/// How a commit's pulled rebuild should proceed (see [`PulledPrefixCheckpoint`]).
pub(crate) enum PulledFastPath {
    /// Full rebuild of the pulled classes. `establish` is the surviving prefix
    /// length (`keep_prefix`) when a checkpoint should be recorded afterwards,
    /// else `None` (a base replacement or no prefix).
    Full { establish: Option<usize> },
    /// Reuse the retained base segments and build only the suffix.
    Reuse(Box<PulledPrefixCheckpoint>),
}

/// A retained pulled-buffer prefix checkpoint (accelerated tier only).
///
/// Established after a **full** pulled rebuild that retained a base batch prefix
/// (`keep_prefix > 0`). An admitted later suffix commit then reuses the retained
/// base geometry buffers and rebuilds only the suffix, instead of re-encoding and
/// re-uploading the whole base. Every field is verified before the fast path is
/// taken; anything unexpected falls back to a full rebuild (never a skip).
#[derive(Clone)]
pub(crate) struct PulledPrefixCheckpoint {
    /// Device generation the retained buffers were built on.
    pub(crate) device_generation: u64,
    /// Renderer pulled-cache epoch (bumped on every invalidation).
    pub(crate) cache_epoch: u64,
    /// Retained batch prefix length (the commit `keep_prefix`).
    pub(crate) retained_batches: usize,
    /// Retained resource prefix counts.
    pub(crate) instance_streams: usize,
    pub(crate) mesh_chunks: usize,
    pub(crate) arc_streams: usize,
    /// Retained pulled segment counts.
    pub(crate) line_segments: usize,
    pub(crate) mesh_segments: usize,
    /// Retained base segment resource ranges (whole-stream / whole-chunk ranges).
    pub(crate) line_base_ranges: Vec<(usize, usize)>,
    pub(crate) mesh_base_ranges: Vec<(usize, usize)>,
}

/// The accelerated tier's whole-scene line storage: every resident instance in
/// binding-sized segments, plus the per-chunk translation table rewritten each
/// frame.
pub(crate) struct PulledLines {
    pub(crate) segments: Vec<PulledLineSegment>,
    /// Per-chunk translation columns (one `vec4<f32>` per resident stream),
    /// rewritten each frame exactly like the universal path's per-stream uniform.
    pub(crate) chunk_table: wgpu::Buffer,
    /// GPU memory charge of the chunk table.
    // Held only for its `Drop` impl, which releases the ledger charge.
    #[allow(dead_code)]
    pub(crate) table_charge: GpuCharge,
}

/// One accelerated merged-mesh storage segment (see [`PulledLineSegment`]).
pub(crate) struct PulledMeshSegment {
    /// Group 2 of the pulled mesh pipeline: this segment's vertices + indices +
    /// the shared chunk table.
    pub(crate) bind_group: wgpu::BindGroup,
    pub(crate) vertex_count: u32,
    pub(crate) index_count: u32,
    /// Number of non-mirrored indices (the first `mirror_split` entries).
    pub(crate) mirror_split: u32,
    #[allow(dead_code)]
    pub(crate) vertex_buffer: wgpu::Buffer,
    #[allow(dead_code)]
    pub(crate) index_buffer: wgpu::Buffer,
    /// GPU memory charge of the segment's vertex buffer.
    // Held only for its `Drop` impl, which releases the ledger charge.
    #[allow(dead_code)]
    pub(crate) vertex_charge: GpuCharge,
    /// GPU memory charge of the segment's index buffer.
    // Held only for its `Drop` impl, which releases the ledger charge.
    #[allow(dead_code)]
    pub(crate) index_charge: GpuCharge,
}

/// The accelerated tier's whole-scene merged-mesh storage.
pub(crate) struct PulledMesh {
    pub(crate) segments: Vec<PulledMeshSegment>,
    /// Per-chunk translation columns, rewritten each frame.
    pub(crate) chunk_table: wgpu::Buffer,
    /// GPU memory charge of the chunk table.
    // Held only for its `Drop` impl, which releases the ledger charge.
    #[allow(dead_code)]
    pub(crate) table_charge: GpuCharge,
}

/// Geometry pipelines for one MSAA sample count.
///
/// The base pass uses the effective count; the overlay pass always uses a 1×
/// set (the same set is reused when MSAA is off). Masks and pick stay 1×.
pub(crate) struct GeometryPipelines {
    pub(crate) line: wgpu::RenderPipeline,
    pub(crate) line_instanced: wgpu::RenderPipeline,
    pub(crate) arc: wgpu::RenderPipeline,
    pub(crate) mesh: wgpu::RenderPipeline,
    pub(crate) mesh_mirrored: wgpu::RenderPipeline,
    pub(crate) mesh_transparent: wgpu::RenderPipeline,
    pub(crate) mesh_mirrored_transparent: wgpu::RenderPipeline,
    pub(crate) mesh_merged: wgpu::RenderPipeline,
    pub(crate) mesh_merged_mirrored: wgpu::RenderPipeline,
    pub(crate) image: wgpu::RenderPipeline,
}
