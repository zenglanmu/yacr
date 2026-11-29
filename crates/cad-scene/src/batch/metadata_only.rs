#![allow(unused_imports, unused_macros)]
use super::*;

impl RenderBatch {
    /// A metadata-only copy: every geometry payload is dropped, every scalar and
    /// style field is kept.
    ///
    /// A resident scene may release this CPU geometry once the GPU owns a
    /// committed upload. What survives is exactly what non-upload readers need:
    /// counts/topology/origin, style and draw order, the texture/PBR keys
    /// (`mesh_texture_keys`), and the pick-source metadata is **dropped** because
    /// the renderer's `PickTable` already owns it after upload. Geometry readers
    /// must never treat this copy as an empty batch; the scene marks the payload
    /// released and refuses a re-materialisation explicitly.
    pub fn metadata_only(&self) -> Self {
        Self {
            local_origin: self.local_origin,
            topology: self.topology,
            vertices: Vec::new(),
            normals: Vec::new(),
            colors: Vec::new(),
            uvs: Vec::new(),
            texture: self.texture.clone(),
            pbr: self.pbr.clone(),
            indices: Vec::new(),
            edges: Vec::new(),
            text_glyph: self.text_glyph,
            conics: Vec::new(),
            mirrored: self.mirrored,
            alpha: self.alpha,
            color: self.color,
            color_unresolved: self.color_unresolved,
            lineweight: self.lineweight,
            lineweight_unresolved: self.lineweight_unresolved,
            linetype: self.linetype.clone(),
            linetype_unresolved: self.linetype_unresolved,
            sources: Vec::new(),
            draw_order: self.draw_order,
        }
    }

    pub fn triangle_count(&self) -> usize {
        if self.topology != RenderTopology::Mesh {
            0
        } else if !self.indices.is_empty() {
            self.indices.len()
        } else {
            self.vertices.len() / 3
        }
    }

    /// Whether this is the display class of a shaped text glyph.
    ///
    /// The renderer uses this to hide text during camera motion (navigation
    /// LOD). The representation primitive owns the decision: only
    /// [`cad_representation::DisplayPrimitive::MeshWithoutEdgeOverlay`] (standard
    /// and vendor text shaping) sets [`RenderBatch::text_glyph`], so this reads
    /// the explicit class instead of inferring it from `edges`/`pbr`.
    ///
    /// The inference is gone because an imported closed mesh has no boundary
    /// edges either (its every edge is shared) and would otherwise be hidden as
    /// text during navigation.
    pub fn is_text_glyph(&self) -> bool {
        self.text_glyph
    }

    pub fn approx_bytes(&self) -> usize {
        (self.vertices.len() + self.normals.len() + self.edges.len() + self.colors.len()) * 12
            + self.uvs.len() * 8
            + self.indices.len() * 12
            + self.conics.len() * std::mem::size_of::<RenderConic>()
            // PBR: the four texture-key strings plus the generated tangent stream
            // (16 B per vertex when the normal map needs a tangent frame).
            + self
                .pbr
                .as_ref()
                .map_or(0, |pbr| pbr.approx_bytes(self.vertices.len()))
    }

    /// The exact packed GPU upload size of this batch, in bytes.
    ///
    /// This mirrors `cad-render-wgpu::Renderer::upload`: positions and edge
    /// positions are 12 bytes per vertex; a mesh **always** uploads one normal
    /// per vertex (repaired when the scene's normals are missing or wrong), so
    /// that normal buffer is `vertices.len()` vectors even when
    /// [`RenderBatch::normals`] is empty; and triangle indices are `[u32; 3]`.
    /// [`SceneBudget::upload_bytes_per_frame`] is charged this amount.
    ///
    /// An enabled wireframe overlay charges its **positions** here (12 bytes
    /// each, already counted in `edges`), not a derived `u32` index buffer: the
    /// renderer draws the `edges` positions directly (as anti-aliased line quads
    /// or packed instances).
    ///
    /// A textured batch additionally uploads its UV0 stream (`@location(3)`,
    /// `Float32x2`, 8 bytes per vertex); it is counted only when the batch
    /// actually carries a texture, mirroring the exact upload in
    /// `Renderer::prepare_upload_batches`.
    pub fn upload_size_bytes(&self) -> usize {
        if self.topology == RenderTopology::Conics {
            // One 72-byte SDF instance per conic (see `ArcInstance` in
            // `cad-render-wgpu`); mirrors `CONIC_INSTANCE_BYTES`.
            return self.conics.len() * CONIC_INSTANCE_BYTES as usize;
        }
        let positions = self.vertices.len() * 12;
        let edges = self.edges.len() * 12;
        let normals = if self.topology == RenderTopology::Mesh {
            self.vertices.len() * 12
        } else {
            self.normals.len() * 12
        };
        let triangle_index_bytes = self.indices.len() * 12;
        // A mesh always binds a per-vertex colour attribute (white when the
        // batch carries no gradient), so its 12 bytes/vertex are uploaded too.
        let vertex_color_bytes = if self.topology == RenderTopology::Mesh {
            self.vertices.len() * 12
        } else {
            0
        };
        // Textured meshes upload one `Float32x2` per vertex; untextured batches
        // upload no UV buffer at all (this is exactly 0 for them).
        let uv_bytes = self.uvs.len() * 8;
        // A PBR batch additionally uploads a `Float32x4` tangent stream (16 B per
        // vertex) when its normal map needs a tangent frame; the four texture-key
        // strings are charged too, so the residency accounting covers the whole
        // material record (ADR-0039 D6).
        let pbr_bytes = self
            .pbr
            .as_ref()
            .map_or(0, |pbr| pbr.approx_bytes(self.vertices.len()));
        positions
            + normals
            + edges
            + triangle_index_bytes
            + vertex_color_bytes
            + uv_bytes
            + pbr_bytes
    }

    /// Vertex-space bytes: positions, normals and edge positions (12 bytes each),
    /// plus UV0 (8 bytes) for a textured batch, plus the PBR material record
    /// (four key strings and the 16-byte tangent stream when one is generated).
    pub fn vertex_bytes(&self) -> usize {
        (self.vertices.len() + self.normals.len() + self.edges.len()) * 12
            + self.uvs.len() * 8
            + self
                .pbr
                .as_ref()
                .map_or(0, |pbr| pbr.approx_bytes(self.vertices.len()))
    }

    /// World-space centroid used as the transparent-pass depth-sort key.
    ///
    /// It is `local_origin + mean(vertices)`. The mean is taken in `f64` before
    /// narrowing so large coordinates do not lose precision. A batch with no
    /// vertices falls back to its `local_origin`. A conic batch (empty vertices)
    /// uses the mean of its conic centers.
    pub fn centroid(&self) -> [f32; 3] {
        if self.vertices.is_empty() && !self.conics.is_empty() {
            let n = self.conics.len() as f64;
            let mut sx = 0.0f64;
            let mut sy = 0.0f64;
            let mut sz = 0.0f64;
            for conic in &self.conics {
                sx += conic.center.x;
                sy += conic.center.y;
                sz += conic.center.z;
            }
            return [(sx / n) as f32, (sy / n) as f32, (sz / n) as f32];
        }
        let n = self.vertices.len();
        if n == 0 {
            return [
                self.local_origin.x as f32,
                self.local_origin.y as f32,
                self.local_origin.z as f32,
            ];
        }
        let mut sx = 0.0f64;
        let mut sy = 0.0f64;
        let mut sz = 0.0f64;
        for v in &self.vertices {
            sx += v[0] as f64;
            sy += v[1] as f64;
            sz += v[2] as f64;
        }
        let inv = 1.0 / n as f64;
        [
            (self.local_origin.x + sx * inv) as f32,
            (self.local_origin.y + sy * inv) as f32,
            (self.local_origin.z + sz * inv) as f32,
        ]
    }
}
/// Every distinct texture key the given batches reference, deduplicated and
/// sorted, so an uploader can resolve exactly the resident set.
///
/// This is the single source of truth the host uses before
/// `Renderer::upload_mesh_textures`: it walks the batches it already holds
/// instead of keeping a second texture table that could drift. A batch
/// contributes its base-colour key plus the four PBR slots it declared
/// (metallic-roughness, normal, emissive, occlusion — ADR-0039 D7). The result is
/// sorted (a [`BTreeSet`] first) so an upload report, a diagnostic listing and a
/// test assertion are all deterministic; an untextured, non-PBR scene yields an
/// empty vector.
pub fn mesh_texture_keys<'a>(
    batches: impl IntoIterator<Item = &'a RenderBatch>,
) -> Vec<ResourceKey> {
    let mut keys = std::collections::BTreeSet::new();
    for batch in batches {
        if let Some(texture) = &batch.texture {
            keys.insert(texture.clone());
        }
        if let Some(pbr) = &batch.pbr {
            for key in pbr.texture_keys() {
                keys.insert(key.clone());
            }
        }
    }
    keys.into_iter().collect()
}
/// Sanitise a raw alpha value from a display fragment into `[0, 1]`.
/// Policy (kept in lockstep with `cad-render-wgpu::geometry::clamp_alpha`, which
/// re-clamps before upload): a non-finite value is treated as **opaque** so an
/// unreadable opacity never deletes geometry; otherwise the value is clamped to
/// `[0, 1]`. `alpha <= 0` is preserved (the renderer classifies it invisible)
/// rather than being silently turned opaque.
pub fn sanitize_alpha(alpha: f32) -> f32 {
    if alpha.is_nan() {
        return 1.0;
    }
    alpha.clamp(0.0, 1.0)
}
/// Default batch colour when a fragment carries none: white, matching
/// `cad_representation::DEFAULT_RENDER_COLOR`.
pub const DEFAULT_BATCH_COLOR: [f32; 3] = cad_representation::DEFAULT_RENDER_COLOR;
/// Default batch lineweight in millimetres, matching
/// `cad_representation::DEFAULT_LINEWEIGHT_MM`.
pub const DEFAULT_BATCH_LINEWEIGHT_MM: f32 = cad_representation::DEFAULT_LINEWEIGHT_MM;
/// Byte size of one packed SDF conic instance on the GPU (`ArcInstance` in
/// `cad-render-wgpu`: four `vec4<f32>` + one `vec2<u32>`).
///
/// Public so a caller can reason about the exact conic-stream byte charge
/// without duplicating the layout; the renderer's `ARC_INSTANCE_STRIDE` is
/// fenced against it by a compile-time assertion.
pub const CONIC_INSTANCE_BYTES: u32 = 72;
/// Sanitise one colour channel into `[0, 1]`.
///
/// Policy (kept in lockstep with `cad-render-wgpu`): a non-finite channel
/// becomes `1.0`, the documented default, so an unreadable colour never blanks
/// geometry; otherwise the channel is clamped.
pub fn sanitize_color_channel(channel: f32) -> f32 {
    if channel.is_finite() {
        channel.clamp(0.0, 1.0)
    } else {
        1.0
    }
}
/// Sanitise a fragment colour into finite `[0, 1]` channels.
pub fn sanitize_color(color: [f32; 3]) -> [f32; 3] {
    [
        sanitize_color_channel(color[0]),
        sanitize_color_channel(color[1]),
        sanitize_color_channel(color[2]),
    ]
}
/// Sanitise a fragment lineweight (millimetres) into a finite, non-negative
/// value; a non-finite value becomes the documented default.
pub fn sanitize_lineweight(mm: f32) -> f32 {
    if mm.is_finite() {
        mm.max(0.0)
    } else {
        DEFAULT_BATCH_LINEWEIGHT_MM
    }
}
/// A WIPEOUT mask carried separately from geometry batches.
///
/// A mask is not triangle/line geometry the frame plan orders: it must paint
/// **last**, with `depth_compare: Always` and no depth write, in the renderer's
/// clear colour (ADR 0022 D1). The scene therefore carries the world-space
/// boundary polygon and lets the renderer tessellate it (even-odd, concave-safe)
/// and issue its own final pass.
///
/// The polygon is preserved exactly as the representation produced it (no
/// fan-triangulation here, which would leak a concave boundary), and the
/// draw-order interleaving promised by ADR 0022 D2 is **not** implemented yet:
/// masks always paint after every other class. `draw_order` carries the WIPEOUT
/// entity's real display order — no longer a constant — so the follow-up can
/// segment the mask pass at the right position without another data-loss fix.
///
/// `inverted` (DXF clip mode Inside) is carried through unchanged. The renderer
/// expresses the complement by adding a viewport-covering ring to the same
/// even-odd fill, so the scene never needs the viewport and stays view-independent.
#[derive(Debug, Clone, PartialEq)]
pub struct MaskBatch {
    /// Closed world-space boundary polygon (three or more vertices).
    pub polygon: Arc<[Point3]>,
    /// `true` for clip mode Inside: mask everything *outside* the polygon.
    pub inverted: bool,
    /// Resolved boundary-frame colour (`WIPEOUTFRAME` 1/2). `None` means the
    /// frame is not drawn (`WIPEOUTFRAME 0`); `Some(rgb)` is the sanitised
    /// linear colour the renderer strokes the closed boundary with, after the
    /// fill. The fill itself always paints the clear colour, never this.
    pub frame: Option<[f32; 3]>,
    pub draw_order: i64,
    pub sources: Vec<SelectionRef>,
}
impl MaskBatch {
    /// CPU bytes this mask holds in the scene cache.
    pub fn approx_bytes(&self) -> usize {
        self.polygon.len() * std::mem::size_of::<Point3>()
            + self.sources.len() * std::mem::size_of::<SelectionRef>()
            + self.frame.map_or(0, |_| std::mem::size_of::<[f32; 3]>())
    }
}
/// A GPU-ready image draw item, carried separately from [`RenderBatch`].
///
/// Raster images are not triangle/line geometry: the renderer must bind a
/// texture sampled from `resource` and draw `transform`'s unit square (or the
/// `clip` polygon) rather than upload vertices. The scene therefore carries
/// them in their own list so the renderer can upload textures in a later lane
/// without a placeholder geometry batch faking a draw.
///
/// The fields mirror `DisplayPrimitive::Image`: `transform` maps the texture
/// unit square `[0, 1]^2` to world space and `clip` is the surviving convex
/// polygon (with per-vertex UVs) once a viewport clipped the image. `alpha` is
/// the fragment's sanitised opacity and `sources` is the picking reference, so
/// a change invalidates the image exactly like a chunk.
#[derive(Debug, Clone, PartialEq)]
pub struct ImageBatch {
    pub resource: ResourceKey,
    pub transform: Transform3,
    pub clip: Option<Arc<[ImageVertex]>>,
    pub alpha: f32,
    pub draw_order: i64,
    pub sources: Vec<SelectionRef>,
    /// Display-only brightness/contrast/fade/monochrome transfer, copied from
    /// the entity's [`ImageAdjust`] so the image pass can apply it.
    pub adjust: ImageAdjust,
}
impl ImageBatch {
    /// CPU bytes this draw item holds in the scene cache.
    ///
    /// The transform is a fixed 16-`f64` matrix; the resource key and selection
    /// sources are small strings/ids; the clip polygon is the only
    /// size-dependent part (one [`ImageVertex`] per vertex).
    pub fn approx_bytes(&self) -> usize {
        let clip_bytes = self
            .clip
            .as_ref()
            .map_or(0, |clip| clip.len() * std::mem::size_of::<ImageVertex>());
        std::mem::size_of::<Transform3>()
            + self.resource.as_str().len()
            + clip_bytes
            + self.sources.len() * std::mem::size_of::<SelectionRef>()
    }
}
