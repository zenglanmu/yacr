#![allow(unused_imports, unused_macros)]
use super::*;

/// Byte stride of one [`LineInstance`]. Two `vec4<f32>` (`p0`+width, `p1`+pad),
/// one `vec4<f32>` tint and one `vec2<u32>` pick key.
pub(crate) const LINE_INSTANCE_STRIDE: u32 = 56;
/// Default upper bound on instances per stream buffer. `1 << 20` instances is
/// 56 MiB, well inside every backend's `max_buffer_size`, and keeps a stream
/// draw's instance range legal. The bound is enforced **within** a batch too: a
/// single batch with more segments is split across several streams (and so
/// several draws), never uploaded as one oversized buffer. The value is a
/// `Renderer` field (injectable for tests); this is the default.
pub(crate) const MAX_INSTANCES_PER_STREAM: usize = 1 << 20;
/// Maximum distance (mm) a stored instance position may be from its stream's
/// origin. Each instance coordinate is stored as `(world - origin) as f32`, so
/// this bounds the f32 ulp of a stored coordinate: at `2^13` mm the ulp is
/// `2^-10` mm ≈ 0.98 µm, i.e. below the ~1 µm absolute precision floor the
/// `f64` fixed-point-relative contract is written to. Chunks split when their
/// world AABB grows past this radius, so stream positions stay small exactly
/// like the legacy per-batch path (which stores batch-local coordinates).
pub(crate) const MAX_STREAM_RADIUS: f64 = 8192.0;
/// Reserved instance flags, packed in the second component of
/// [`LineInstance::id_flags`] / [`MeshVertex::entity_flags`] and in
/// `Camera::key_flags.y` of the per-batch uniform. This slice sets
/// [`INSTANCE_FLAG_OPAQUE`], [`INSTANCE_FLAG_HAS_SOURCE`] and
/// [`INSTANCE_FLAG_LINEWEIGHT`] from the batch's own fields; they are
/// descriptive metadata (the selection bits live in the separate flags table,
/// see `FLAG_SELECTED`), never a pick key.
pub(crate) const INSTANCE_FLAG_OPAQUE: u32 = 1 << 0;
pub(crate) const INSTANCE_FLAG_HAS_SOURCE: u32 = 1 << 1;
pub(crate) const INSTANCE_FLAG_LINEWEIGHT: u32 = 1 << 2;
/// The [`INSTANCE_FLAG_*`] bitfield describing one scene batch.
///
/// Shared by the instanced/merged packers and the per-batch uniform, so the
/// three carriers cannot disagree.
pub(crate) fn batch_instance_flags(batch: &cad_scene::RenderBatch) -> u32 {
    INSTANCE_FLAG_OPAQUE
        | if batch.sources.is_empty() {
            0
        } else {
            INSTANCE_FLAG_HAS_SOURCE
        }
        | if batch.lineweight > 0.0 {
            INSTANCE_FLAG_LINEWEIGHT
        } else {
            0
        }
}
/// One instanced line segment (a single 2-vertex `LineList` pair).
///
/// `#[repr(C)]` + `Pod` so the packed bytes are exactly the GPU layout; a unit
/// test fences the stride against `size_of`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct LineInstance {
    /// `xyz` = segment start in the stream's fixed-point-relative world space,
    /// `w` = requested lineweight mm (carried, never rasterized).
    pub(crate) p0_width: [f32; 4],
    /// `xyz` = segment end in the same space, `w` reserved (0).
    pub(crate) p1_pad: [f32; 4],
    /// Sanitised linear sRGB colour (`rgb`) and clamped alpha (`a`).
    pub(crate) rgba: [f32; 4],
    /// `[0]` = the batch's renderer **pick key** (see [`PickTable`]; `0` = none);
    /// `[1]` = the batch's [`INSTANCE_FLAG_*`] bits. The key is deliberately a
    /// renderer key rather than a truncated `EntityId`, so the CPU-side table can
    /// preserve the full `u128` identity and report truncation collisions instead
    /// of mis-picking.
    pub(crate) id_flags: [u32; 2],
}
/// The exact packed bytes of `instances` (one contiguous GPU buffer payload).
pub(crate) fn line_instance_bytes(instances: &[LineInstance]) -> Vec<u8> {
    bytemuck::cast_slice(instances).to_vec()
}
/// Pack transient-cursor instances at the **pipeline's** instance stride.
///
/// The instanced line pipeline's slot-1 stride is tier-dependent: 56 bytes on the
/// universal tier ([`LINE_INSTANCE_STRIDE`]) and 64 on the accelerated tier
/// ([`PULLED_LINE_STRIDE`], because the same geometry buffers double as pulled
/// storage). The attribute offsets are identical; only the trailing padding
/// differs, so a 64-stride record is the 56-byte [`LineInstance`] followed by 8
/// zero bytes. `size` must equal `instances.len() * stride`.
pub(crate) fn transient_instance_bytes(instances: &[LineInstance], stride: u32) -> Vec<u8> {
    let stride = stride as usize;
    debug_assert!(stride >= std::mem::size_of::<LineInstance>());
    let mut bytes = vec![0u8; instances.len() * stride];
    for (index, instance) in instances.iter().enumerate() {
        let start = index * stride;
        let record = bytemuck::bytes_of(instance);
        bytes[start..start + record.len()].copy_from_slice(record);
    }
    bytes
}
/// Pack one transient cursor into line instances (ADR 0028 D3).
///
/// The reference origin is the first segment's start (`segments[0][0]`): every
/// stored coordinate is the world position reduced against it in `f64` and then
/// narrowed to `f32`, exactly like a scene batch's `local_origin` vertices. Each
/// segment is one instance; the set is truncated to
/// [`cad_scene::MAX_TRANSIENT_CURSOR_SEGMENTS`] (a caller that violates the
/// bounded-geometry contract can never overrun the fixed GPU buffer).
///
/// The instance carries **pick key `0`** (a transient is never resolvable), the
/// opaque instance flag, no lineweight, and the sanitised cursor colour/alpha.
pub(crate) fn pack_transient_cursor(cursor: &cad_scene::TransientCursor) -> Vec<LineInstance> {
    let Some(first) = cursor.segments.first() else {
        return Vec::new();
    };
    let origin = first[0];
    let [r, g, b] = renderer_color([cursor.color[0], cursor.color[1], cursor.color[2]]);
    let rgba = [r, g, b, clamp_alpha(cursor.color[3])];
    let local = |point: &cad_domain::Point3| -> [f32; 3] {
        [
            (point.x - origin.x) as f32,
            (point.y - origin.y) as f32,
            (point.z - origin.z) as f32,
        ]
    };
    cursor
        .segments
        .iter()
        .take(cad_scene::MAX_TRANSIENT_CURSOR_SEGMENTS)
        .map(|[start, end]| {
            let p0 = local(start);
            let p1 = local(end);
            LineInstance {
                // No lineweight: the transient uses the configured AA ramp width.
                p0_width: [p0[0], p0[1], p0[2], 0.0],
                p1_pad: [p1[0], p1[1], p1[2], 0.0],
                rgba,
                id_flags: [0, INSTANCE_FLAG_OPAQUE],
            }
        })
        .collect()
}
/// Per-instance vertex-buffer layout (slot 1 of the instanced line pipeline).
///
/// `shader_location` 1..=4 so the shared unit segment keeps `@location(0)`.
pub(crate) fn line_instance_layout() -> wgpu::VertexBufferLayout<'static> {
    const ATTRIBUTES: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![
        1 => Float32x4,
        2 => Float32x4,
        3 => Float32x4,
        4 => Uint32x2
    ];
    wgpu::VertexBufferLayout {
        array_stride: u64::from(LINE_INSTANCE_STRIDE),
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &ATTRIBUTES,
    }
}
/// Per-instance layout of the **accelerated** line buffer: the same attributes at
/// the same offsets, but a 64-byte stride so the same buffer is also a legal
/// `array<PulledLine>` storage binding (WGSL rounds the 56-byte struct up to its
/// 16-byte alignment). The extra 8 bytes are the per-chunk index the pulled
/// shader reads; the universal shaders ignore them.
pub(crate) fn line_instance_layout_64() -> wgpu::VertexBufferLayout<'static> {
    const ATTRIBUTES: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![
        1 => Float32x4,
        2 => Float32x4,
        3 => Float32x4,
        4 => Uint32x2
    ];
    wgpu::VertexBufferLayout {
        array_stride: u64::from(PULLED_LINE_STRIDE),
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &ATTRIBUTES,
    }
}
/// Byte stride of one [`LineQuadVertex`]: two `vec3<f32>` (`p0`, `p1`) plus one
/// `vec2<f32>` (quad corner).
pub(crate) const LINE_QUAD_STRIDE: u32 = 32;
/// One vertex of a pre-expanded anti-aliased line quad (the legacy per-batch
/// line path). One 2-vertex segment expands to six of these (two triangles); the
/// vertex stage rebuilds the world-space quad and the fragment stage computes the
/// distance to the segment — the same SDF the instanced/pulled paths use.
///
/// `#[repr(C)]` + `Pod` so the packed bytes are exactly the GPU layout.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct LineQuadVertex {
    /// `xyz` = segment start (batch-local, the same values the instanced path
    /// stores relative to its stream origin).
    pub(crate) p0: [f32; 3],
    /// `xyz` = segment end (batch-local).
    pub(crate) p1: [f32; 3],
    /// Quad corner in `[0, 1]^2`.
    pub(crate) corner: [f32; 2],
}
/// The shared unit quad's six corners (two triangles), matching the shared
/// `unit_quad_buffer` and the constant table in `line_pulled.wgsl`.
pub(crate) const LINE_QUAD_CORNERS: [[f32; 2]; 6] = [
    [0.0, 0.0],
    [1.0, 0.0],
    [1.0, 1.0],
    [0.0, 0.0],
    [1.0, 1.0],
    [0.0, 1.0],
];
/// Per-vertex layout of the pre-expanded line-quad buffer (slot 0 of the legacy
/// line pipeline). `shader_location` 0..=2, matching `line.wgsl` / `pick_line.wgsl`.
pub(crate) fn line_quad_layout() -> wgpu::VertexBufferLayout<'static> {
    const ATTRIBUTES: [wgpu::VertexAttribute; 3] = wgpu::vertex_attr_array![
        0 => Float32x3,
        1 => Float32x3,
        2 => Float32x2
    ];
    wgpu::VertexBufferLayout {
        array_stride: u64::from(LINE_QUAD_STRIDE),
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &ATTRIBUTES,
    }
}
/// The exact packed bytes of `vertices` (one contiguous GPU buffer payload).
pub(crate) fn line_quad_bytes(vertices: &[LineQuadVertex]) -> Vec<u8> {
    bytemuck::cast_slice(vertices).to_vec()
}
/// Push one segment `a -> b` as the six anti-aliased quad vertices.
///
/// Shared by [`expand_line_quads`] and the WIPEOUT boundary frame so both
/// rasterize the exact same AA band (`docs/adr/0009-antialiased-line-strokes.md`).
pub(crate) fn push_line_quad(out: &mut Vec<LineQuadVertex>, a: [f32; 3], b: [f32; 3]) {
    for corner in LINE_QUAD_CORNERS {
        out.push(LineQuadVertex {
            p0: a,
            p1: b,
            corner,
        });
    }
}
/// Expand one batch's line geometry into anti-aliased quad vertices.
///
/// With `edges = false` the segments are consecutive pairs of `batch.vertices`
/// (a `Lines`/`MeshEdges` batch). With `edges = true` they are consecutive pairs
/// of `batch.edges`, the mesh wireframe positions (`RenderBatch::edges` is a flat
/// list of independent endpoint pairs, either a body's stored edges or the legacy
/// triangle-derived overlay). The positions are drawn as they are stored; no
/// triangle index list is consulted.
///
/// The pairing rule is exactly [`push_line_instances`]'s, so the legacy per-batch
/// path and the instanced path rasterize the same segments (conversion-path
/// equivalence). A trailing unpaired vertex is dropped by both paths.
pub(crate) fn expand_line_quads(
    out: &mut Vec<LineQuadVertex>,
    batch: &cad_scene::RenderBatch,
    edges: bool,
) {
    let positions: &[[f32; 3]] = if edges { &batch.edges } else { &batch.vertices };
    for pair in positions.as_chunks::<2>().0 {
        push_line_quad(out, pair[0], pair[1]);
    }
}
/// Whether a scene batch is eligible for the instanced line path.
///
/// Opaque `Lines` **and** `MeshEdges` batches with a whole number of 2-vertex
/// segments are converted (an odd trailing vertex stays legacy so the pairing
/// rule is never reinterpreted; it is counted as a `line_odd_vertex_skip`).
/// Transparent batches stay legacy (their back-to-front order is camera-dependent
/// and is drawn per-batch); the legacy per-batch path rasterizes the same
/// anti-aliased quad strokes (`plan::expand_line_quads`), so every line class
/// carries identical AA ink either way.
///
/// `MeshEdges` used to be a documented silent no-op (the legacy `draw_batch`
/// read `GpuBatch::indices`, which is empty for `MeshEdges`). It is now converted
/// here — and its legacy fallback renders the same AA quads — so this topology
/// finally draws (backlog item G3).
pub(crate) fn line_batch_is_instanced(batch: &cad_scene::RenderBatch) -> bool {
    matches!(
        batch.topology,
        RenderTopology::Lines | RenderTopology::MeshEdges
    ) && batch.vertices.len() >= 2
        && batch.vertices.len().is_multiple_of(2)
        && classify_alpha(batch.alpha) == AlphaClass::Opaque
}
/// One batch converted to the instanced line path, plus how its 2-vertex
/// segments are derived.
///
/// `Lines`/`MeshEdges` batches contribute consecutive pairs of
/// `batch.vertices`; a mesh wireframe contributes consecutive pairs of
/// `batch.edges` (stored body edges or the legacy triangle-derived overlay).
/// Either way the packed instance is a plain 2-vertex segment, so the coalesced
/// run reproduces the legacy line-quad draw exactly.
pub(crate) struct ConvertedLine {
    /// Index into the full batch slice.
    pub(crate) batch: usize,
    /// Number of 2-vertex segments this batch contributes.
    pub(crate) segments: u32,
    /// `true` when the segment endpoints are consecutive pairs of
    /// `batch.edges` (a mesh wireframe); `false` for `batch.vertices`
    /// (`Lines`/`MeshEdges`).
    pub(crate) edges: bool,
}
/// The mesh wireframe overlay of an opaque `Mesh` batch converted to the
/// instanced line path, as a segment count, or `None` when the batch has no
/// overlay.
///
/// A mergeable opaque `Mesh` batch always instantiates its wireframe overlay when
/// it carries one: the triangles go to a merged mesh chunk and the `edges`
/// positions to an instance stream, so no legacy per-batch draw remains for it.
/// The overlay is a flat list of independent endpoint pairs, so its segment count
/// is `edges.len() / 2` (an odd trailing position is dropped by the same pairing
/// rule as `Lines`).
pub(crate) fn overlay_is_instanced(batch: &cad_scene::RenderBatch) -> Option<u32> {
    if batch.topology != RenderTopology::Mesh || batch.edges.is_empty() {
        return None;
    }
    if classify_alpha(batch.alpha) != AlphaClass::Opaque {
        return None;
    }
    let segments = (batch.edges.len() / 2) as u32;
    (segments > 0).then_some(segments)
}
/// Build the instanced-line conversion list for a batch set.
///
/// `Lines` batches are converted by [`line_batch_is_instanced`]. When
/// `mesh_merging` is on, a mergeable `Mesh` batch's edge overlay is converted
/// too: its triangles go to a merged chunk, so the overlay cannot remain a legacy
/// per-batch draw without either duplicating the mesh buffers or dropping the
/// wireframe.
pub(crate) fn convert_line_batches(
    batches: &[cad_scene::RenderBatch],
    line_instancing: bool,
    mesh_merging: bool,
) -> Vec<ConvertedLine> {
    let mut converted = Vec::new();
    for (index, batch) in batches.iter().enumerate() {
        if line_instancing && line_batch_is_instanced(batch) {
            converted.push(ConvertedLine {
                batch: index,
                segments: (batch.vertices.len() / 2) as u32,
                edges: false,
            });
        } else if mesh_merging && mesh_batch_is_mergeable(batch) {
            if let Some(segments) = overlay_is_instanced(batch) {
                converted.push(ConvertedLine {
                    batch: index,
                    segments,
                    edges: true,
                });
            }
        }
    }
    converted
}
/// Fixed-point reference for one static instance stream (one chunk).
///
/// A chunk groups consecutive converted batches that are spatially close (see
/// [`build_instance_chunks`]); this picks the single `f64` reference the chunk's
/// stored positions are measured from. When every batch in the chunk shares one
/// `local_origin`, that origin is used verbatim: each batch then stores its own
/// `f32` vertex values unchanged (see [`push_line_instances`]), so the
/// instanced stream reproduces the legacy per-batch path. Otherwise (mixed
/// origins) the `f64` midpoint of the chunk's world-space AABB is used, so
/// stream-relative positions stay small. On the **orthographic** path the
/// camera-relative term is still subtracted in `f64` on the CPU when the
/// per-frame matrix is built (see `FrameProjection::batch_matrix_f64`); the
/// **perspective** path narrows the origin to `f32` before `translate_left`, so
/// that `f64` subtraction claim is Ortho-only.
///
/// Byte-identity is only claimed for an `f32`-representable `local_origin`: the
/// legacy path narrows `local_origin` to `f32` before building its matrix, while
/// this keeps the exact `f64` origin (strictly better, not identical).
pub(crate) fn choose_instance_origin(batches: &[&cad_scene::RenderBatch]) -> [f64; 3] {
    let Some(first) = batches.first() else {
        return [0.0; 3];
    };
    if batches
        .iter()
        .all(|batch| batch.local_origin == first.local_origin)
    {
        return [
            first.local_origin.x,
            first.local_origin.y,
            first.local_origin.z,
        ];
    }
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for batch in batches {
        let o = [
            batch.local_origin.x,
            batch.local_origin.y,
            batch.local_origin.z,
        ];
        for vertex in &batch.vertices {
            for axis in 0..3 {
                let world = o[axis] + f64::from(vertex[axis]);
                min[axis] = min[axis].min(world);
                max[axis] = max[axis].max(world);
            }
        }
    }
    [
        (min[0] + max[0]) * 0.5,
        (min[1] + max[1]) * 0.5,
        (min[2] + max[2]) * 0.5,
    ]
}
