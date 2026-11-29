#![allow(unused_imports, unused_macros)]
use super::*;

/// Which topology a [`RenderBatch`]'s vertex stream carries.
///
/// The renderer needs this because a mesh job is a triangle list *plus* an
/// optional wireframe line list, while a polyline job is only lines. The audit
/// (F14) found the scene carried no topology marker at all, so the GPU could
/// only ever submit `LineList`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderTopology {
    /// Vertices form disconnected line segments (2 per segment).
    Lines,
    /// Vertices form triangles (3 per triangle); has a topology index list.
    Mesh,
    /// A mesh displayed as its edges: one line segment per edge.
    MeshEdges,
    /// Analytic circles/arcs carried in [`RenderBatch::conics`] and drawn as
    /// anti-aliased SDF instances (slice B; see
    /// `docs/adr/0008-sdf-conic-rendering.md`). `vertices` is empty; the
    /// renderer packs each conic into a 72-byte `ArcInstance`.
    Conics,
}
/// One analytic circle/arc a [`RenderTopology::Conics`] batch draws as an SDF
/// instance.
///
/// This is the **f64 semantic record**; the renderer packs it into a 72-byte
/// `ArcInstance` (center reduced against the chunk origin, unit major direction,
/// minor semi-diameter vector, start angle and signed sweep). Only slice-1
/// circles/arcs reach here — an ellipse (`|major| != |minor|`) stays
/// chord-tessellated (slice 2, see `docs/adr/0008-sdf-conic-rendering.md`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderConic {
    /// Circle center in world space.
    pub center: Point3,
    /// Semi-diameter vector along `cos(t)`.
    pub major: Point3,
    /// Conjugate semi-diameter vector along `sin(t)`.
    pub minor: Point3,
    /// Parameter angle (radians) at `t = 0`.
    pub start: f64,
    /// Signed sweep (radians); negative is a clockwise arc.
    pub sweep: f64,
    /// `true` for a closed full circle.
    pub full: bool,
}
impl RenderConic {
    /// World-space AABB `(min, max)` of the full conic extent.
    ///
    /// Every point is `center + major·cos t + minor·sin t`, so per axis the
    /// extent is `center ± (|major_k| + |minor_k|)` (a superset of the arc's own
    /// extent, which is what the chunk splitter needs). `None` when any
    /// component is non-finite.
    pub fn world_aabb(&self) -> Option<([f64; 3], [f64; 3])> {
        let values = [
            self.center.x,
            self.center.y,
            self.center.z,
            self.major.x,
            self.major.y,
            self.major.z,
            self.minor.x,
            self.minor.y,
            self.minor.z,
        ];
        if !values.iter().all(|v| v.is_finite()) {
            return None;
        }
        let mut min = [0.0f64; 3];
        let mut max = [0.0f64; 3];
        let center = [self.center.x, self.center.y, self.center.z];
        let major = [self.major.x, self.major.y, self.major.z];
        let minor = [self.minor.x, self.minor.y, self.minor.z];
        for axis in 0..3 {
            let extent = major[axis].abs() + minor[axis].abs();
            min[axis] = center[axis] - extent;
            max[axis] = center[axis] + extent;
        }
        Some((min, max))
    }
}
/// The PBR channels a mesh batch draws with (ADR-0039 D6).
///
/// This is the GPU-facing form of [`cad_domain::MeshPbr`]: the `f64` domain
/// values are narrowed to `f32` and the four document texture keys become
/// [`ResourceKey`]s (exactly like [`RenderBatch::texture`]). It exists **only**
/// when the domain mesh declared PBR — `None` means "the source declared no
/// PBR", never "the default material" (a glTF material with only a base colour
/// stays on the unlit `mesh_textured` path).
///
/// Absent texture slots are **channel-disabled**: the renderer binds the exact
/// multiplicative identity for that slot (white for base colour / occlusion,
/// black for emissive, flat `(0.5, 0.5, 1)` for the normal map), so a missing
/// channel is a mathematically neutral sample, not fabricated data.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderPbr {
    /// Metallic factor in `[0, 1]`.
    pub metallic: f32,
    /// Roughness factor in `[0, 1]`.
    pub roughness: f32,
    /// **Linear** RGB emissive factor, each component in `[0, 1]`.
    pub emissive: [f32; 3],
    /// Ambient-occlusion strength in `[0, 1]`.
    pub occlusion_strength: f32,
    /// Metallic-roughness map key (`g` = roughness, `b` = metallic), or `None`.
    pub metallic_roughness: Option<ResourceKey>,
    /// Tangent-space normal map key (UV0), or `None`.
    pub normal: Option<ResourceKey>,
    /// Emissive map key (sRGB), or `None`.
    pub emissive_texture: Option<ResourceKey>,
    /// Ambient-occlusion map key (`r`), or `None`.
    pub occlusion: Option<ResourceKey>,
}
impl RenderPbr {
    /// Every distinct texture key this material references (four slots, so at
    /// most four entries; slot order, not sorted).
    pub fn texture_keys(&self) -> impl Iterator<Item = &ResourceKey> {
        [
            &self.metallic_roughness,
            &self.normal,
            &self.emissive_texture,
            &self.occlusion,
        ]
        .into_iter()
        .flatten()
    }

    /// `true` when no texture slot is set (scalar factors only).
    pub fn has_textures(&self) -> bool {
        self.texture_keys().next().is_some()
    }

    /// `true` when the shader needs a per-vertex tangent frame: only the normal
    /// map perturbs a normal, so only it requires tangents (ADR-0039 D6). The
    /// renderer generates them at pack time; a batch without them draws with the
    /// normal-map channel disabled.
    pub fn needs_tangents(&self) -> bool {
        self.normal.is_some()
    }

    /// Bytes of the four texture keys' UTF-8 strings (safe relative names, so
    /// bounded and exact).
    pub fn key_bytes(&self) -> usize {
        self.texture_keys().map(|key| key.as_str().len()).sum()
    }

    /// Tangent-stream bytes for a batch of `vertex_count` vertices: one
    /// `Float32x4` per vertex, and only when the material needs tangents.
    pub fn tangent_bytes(&self, vertex_count: usize) -> usize {
        if self.needs_tangents() {
            vertex_count * TANGENT_STRIDE as usize
        } else {
            0
        }
    }

    /// CPU/upload bytes this material adds beyond the mesh geometry: the four
    /// key strings plus the tangent stream when the normal map needs one.
    pub fn approx_bytes(&self, vertex_count: usize) -> usize {
        self.key_bytes() + self.tangent_bytes(vertex_count)
    }
}
/// Bytes of one packed tangent: `Float32x4` (`xyz` = tangent, `w` = handedness).
pub const TANGENT_STRIDE: u32 = 16;
/// A GPU-ready batch. `vertices` are relative to `local_origin`.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderBatch {
    pub local_origin: Point3,
    pub topology: RenderTopology,
    pub vertices: Vec<[f32; 3]>,
    /// Per-vertex normals, present only for [`RenderTopology::Mesh`] and always
    /// the same length as `vertices`. Empty for line topologies.
    pub normals: Vec<[f32; 3]>,
    /// Optional per-vertex sRGB colours in `[0, 1]`, one entry per `vertices`
    /// entry. Empty (the default) means "use the batch `color`", so every
    /// existing solid mesh is unchanged. Non-empty is the gradient HATCH path:
    /// the shader modulates the batch colour by this value, and the scene
    /// sanitises each channel with [`sanitize_color`].
    pub colors: Vec<[f32; 3]>,
    /// Per-vertex UV0 in texture space, one entry per `vertices` entry.
    ///
    /// Only a batch with a sampler carries UVs — the base-colour texture
    /// ([`Self::texture`], ADR-0038 D8) or any surviving PBR map (ADR-0039 D6).
    /// An untextured, non-PBR batch keeps this empty (its UVs, if a source had
    /// any, would be unreadable by the GPU anyway). The invariant is
    /// `(texture.is_some() || pbr has a texture) ⇒ uvs.len() == vertices.len()`,
    /// and otherwise both are empty; [`SceneCache::build`] sanitises a violating
    /// mesh into the untextured form instead of panicking.
    pub uvs: Vec<[f32; 2]>,
    /// The document-owned base-colour texture key, or `None` for an untextured
    /// batch.
    ///
    /// The domain `Mesh` carries the key as a `String`; this boundary converts it
    /// to a [`ResourceKey`] (the type the renderer's decoded-image cache is keyed
    /// by). A textured batch is a per-batch draw: it is never flat-merged into a
    /// shared vertex stream and never enters the pulled mesh class, because both
    /// bind one uniform for the whole draw and cannot express a per-batch texture
    /// (ADR-0038 D8 — a documented batching regression, not a silent one).
    pub texture: Option<ResourceKey>,
    /// The declared PBR channel set, or `None` when the source declared no PBR
    /// material (ADR-0039 D6).
    ///
    /// A batch with `pbr.is_some()` is drawn through the separate `mesh_pbr`
    /// channel: it is never flat-merged into a shared vertex stream and never
    /// enters the pulled mesh class (both bake one uniform per draw and cannot
    /// express a per-batch PBR material). That is a documented batching
    /// regression, exactly like the ADR-0038 D8 texture rule.
    ///
    /// Sanitised by [`SceneCache::build`]: a non-finite or out-of-range scalar
    /// drops the whole `pbr` (there is no honest partial value); a PBR texture
    /// slot without a non-empty UV0 stream drops just that key and keeps the
    /// scalar factors.
    pub pbr: Option<RenderPbr>,
    /// Triangle topology indices (`[i0, i1, i2]` into `vertices`). Empty for
    /// line topologies; for meshes it lets the renderer index rather than repeat
    /// vertices.
    pub indices: Vec<[u32; 3]>,
    /// Edge positions for the optional wireframe overlay, relative to
    /// `local_origin`. Empty when no wireframe is requested. The list is a flat
    /// set of **independent endpoint pairs** (two consecutive positions = one
    /// segment, the `LineSegments` pairing rule), not a polyline: the renderer
    /// draws exactly these positions and never joins adjacent pairs.
    ///
    /// For a plain mesh batch the scene derives them from the triangle topology
    /// as the mesh's **surface boundary**: an edge is emitted only when the kept
    /// triangles use it an odd number of times, so a tessellation diagonal
    /// (shared by the two triangles of one face) cancels and is never drawn. For
    /// a body (`DisplayPrimitive::MeshWithStoredEdges`) it copies the body's
    /// stored edges instead. An imported PBR mesh ([`RenderBatch::pbr`] set)
    /// deliberately carries **none** (ADR-0044): its shaded surface is the draw,
    /// so even a boundary wireframe is not emitted.
    pub edges: Vec<[f32; 3]>,
    /// Whether this batch is the display class of a shaped text glyph.
    ///
    /// Set by [`SceneCache`] from
    /// [`cad_representation::DisplayPrimitive::MeshWithoutEdgeOverlay`] only.
    /// It is an explicit field because a mesh with no wireframe is no longer
    /// distinguishable from a glyph by its edge list: an imported closed mesh
    /// (a welded STL/glTF/OBJ surface) legitimately has **no boundary edges** and
    /// must stay visible during camera motion instead of being hidden as text.
    pub text_glyph: bool,
    /// Analytic circles/arcs drawn as SDF instances. Non-empty only for
    /// [`RenderTopology::Conics`], whose `vertices` is empty. Each entry is a
    /// slice-1 circle/arc (see [`RenderConic`]).
    pub conics: Vec<RenderConic>,
    /// `true` when the source transform has a negative determinant, so triangle
    /// winding is mirrored and the renderer must flip back-face culling.
    pub mirrored: bool,
    /// Constant per-object alpha in `[0, 1]`. This is the one transparency
    /// channel the batch carries; [`SceneCache::build`] takes it from
    /// `DisplayFragment::alpha`, which the importer resolved from the source
    /// entity/layer/block (see `docs/render-order.md`). The renderer clamps and
    /// classifies it (see `cad-render-wgpu::geometry::classify_alpha`).
    pub alpha: f32,
    /// Per-batch colour as normalized sRGB in `[0, 1]`. [`SceneCache::build`]
    /// takes it from `DisplayFragment::color` and sanitises it with
    /// [`sanitize_color`]; `[1, 1, 1]` is the documented default when the source
    /// carried no resolved colour.
    pub color: [f32; 3],
    /// `true` when the source colour was symbolic (`ByLayer`/`ByBlock`) and no
    /// concrete value was available, so `color` is the fallback default rather
    /// than a source value.
    pub color_unresolved: bool,
    /// Per-batch lineweight in millimetres. The renderer carries this into its
    /// uniform but **does not draw wide lines**; it reports
    /// `render.lineweight_not_drawn` for every submitted batch with a non-zero
    /// weight (see `docs/entity-style.md`).
    pub lineweight: f32,
    /// `true` when the source lineweight was symbolic and unresolved, so
    /// `lineweight` is the fallback default.
    pub lineweight_unresolved: bool,
    /// Resolved linetype dash pattern carried for diagnostics. An empty
    /// `elements` list means continuous. Line geometry is already subdivided
    /// into dash sub-polylines in `cad-representation`, so the renderer does
    /// not consume this field; it is recorded so a host can explain why a batch
    /// is dashed (and so an unresolved `ByLayer`/`ByBlock` is visible).
    pub linetype: cad_db::LinetypePattern,
    /// `true` when the source linetype was symbolic and unresolved, so the
    /// batch is drawn continuous.
    pub linetype_unresolved: bool,
    pub sources: Vec<SelectionRef>,
    /// Paint order relative to sibling batches: larger values are drawn later
    /// (on top). The renderer performs a stable sort on this key, so batches with
    /// equal `draw_order` keep the upload order as the final tie-break.
    ///
    /// The scene copies this from [`cad_representation::DisplayFragment::draw_order`],
    /// i.e. the source entity's `DbEntity::draw_order`. Compact merging requires
    /// an equal order, so a batch never mixes fragments at different orders.
    pub draw_order: i64,
}
