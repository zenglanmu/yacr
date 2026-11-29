#![allow(unused_imports, unused_macros)]
use super::*;

/// Extra coverage an inverted mask's ring keeps beyond the region it must cover,
/// as a fraction of that region's largest side.
///
/// The margin lets a small pan or zoom reuse the resident triangulation instead
/// of rebuilding it; it also guarantees the ring strictly contains the boundary.
pub(crate) const MASK_RING_MARGIN: f64 = 0.25;
/// Perspective fallback multiplier for the visible footprint estimate.
///
/// A mask is a flat 2D entity, so the 3D path has no exact world-plane viewport
/// rect: the ring is grown to this many times the focus-plane half-extent, which
/// is deliberately generous. The limitation is named in the renderer docs rather
/// than claimed as exact.
pub(crate) const MASK_PERSPECTIVE_MARGIN: f64 = 64.0;
impl Renderer {
    /// Replace the resident WIPEOUT mask set from `masks`.
    ///
    /// A non-`inverted` boundary is tessellated immediately into a triangle list
    /// with [`cad_domain::hatch::fill_rings`] (even-odd, y-band trapezoid
    /// decomposition), which is the same fill solid HATCH uses: a **concave**
    /// boundary is filled exactly, so its notch is not wiped by a naive fan.
    ///
    /// An `inverted` mask keeps its world boundary here and builds its complement
    /// fill on the first frame that draws it (the ring needs the frame's visible
    /// world rect; see [`Renderer::ensure_inverted_mask_fill`]).
    ///
    /// A boundary that cannot be filled is **skipped and named** in
    /// [`Renderer::mask_skips`], never drawn as an approximate fill and never
    /// silently dropped.
    ///
    /// The fill is projected onto the world XY plane (a WIPEOUT is planar) and
    /// every emitted vertex takes the boundary's mean `z`, which only affects the
    /// clip-space position: the mask pass compares depth `Always` and writes no
    /// depth.
    ///
    /// Masks carry no **GPU** pick key: they are not in the id pass, so this does
    /// not touch the pick table or the key space. CPU picking is a different
    /// funnel and *does* hit a mask — `cad-spatial` tests its closed boundary
    /// ring (`FAMILY_MASK`), which is how a wipeout is selected and erased. The
    /// consequence here is only visual: the entity-flag path that tints a
    /// selected entity is keyed by pick key, so a selected mask gets no tint, and
    /// a highlight overlay drawn in a geometry pass would be repainted by the
    /// mask pass anyway (it runs last). A selected-mask highlight therefore has to
    /// be drawn in/after this pass.
    pub fn upload_masks(&mut self, masks: &[MaskBatch]) -> CadResult<()> {
        let device = self
            .gpu
            .device
            .as_ref()
            .ok_or_else(|| CadError::GpuFailure("renderer not initialized".into()))?
            .clone();
        let queue = self
            .gpu
            .queue
            .as_ref()
            .ok_or_else(|| CadError::GpuFailure("renderer not initialized".into()))?
            .clone();
        let mut staged = Vec::with_capacity(masks.len());
        let mut skips = Vec::new();
        for mask in masks {
            if mask.polygon.len() < 3 {
                skips.push("wipeout mask boundary has fewer than three vertices".to_string());
                continue;
            }
            let mut gpu = if mask.inverted {
                // The complement needs the frame's visible world rect; keep the
                // boundary and let the first frame build the ring.
                GpuMask {
                    vertices: None,
                    vertex_count: 0,
                    origin: [0.0; 3],
                    polygon: mask.polygon.clone(),
                    inverted: true,
                    covered: None,
                    vertex_charge: None,
                    frame_vertices: None,
                    frame_vertex_count: 0,
                    frame_origin: [0.0; 3],
                    frame_color: None,
                    frame_charge: None,
                }
            } else {
                match mask_fill(&mask.polygon) {
                    Ok(triangles) if !triangles.is_empty() => {
                        // Budget gate before the fill buffer exists (12 bytes per
                        // triangle, the exact packed size). A refusal leaves the
                        // resident mask set untouched.
                        self.admit_gpu_memory(&[(
                            GpuMemoryCategory::Mask,
                            (triangles.len() * 12) as u64,
                        )])?;
                        staged_mask(
                            &device,
                            &queue,
                            &mask.polygon,
                            triangles,
                            false,
                            None,
                            &self.gpu.gpu_memory,
                        )
                    }
                    // Empty or refused: report the named reason instead of drawing
                    // an approximate fill. The frame still follows the same rule
                    // as the fill: no drawable fill means no mask draw item.
                    Ok(_) => {
                        skips.push("wipeout mask boundary has no fillable area".to_string());
                        continue;
                    }
                    Err(reason) => {
                        skips.push(reason);
                        continue;
                    }
                }
            };
            // The boundary frame (`WIPEOUTFRAME` 1/2) is independent geometry with
            // its own uniform slot, so it is built even for an inverted mask whose
            // fill is not resident yet. It is emitted as pre-expanded AA line
            // quads so it rasterizes exactly like every other line.
            if let Some(color) = mask.frame {
                let origin = [mask.polygon[0].x, mask.polygon[0].y, mask.polygon[0].z];
                let quads = mask_frame_quads(&mask.polygon, origin);
                let bytes = line_quad_bytes(&quads);
                if let Err(refusal) = self
                    .gpu
                    .gpu_memory
                    .admit(&[(GpuMemoryCategory::Mask, bytes.len() as u64)])
                {
                    skips.push(format!(
                        "wipeout mask frame refused by the GPU budget: {}",
                        refusal.message()
                    ));
                } else if !quads.is_empty() {
                    let buffer = Renderer::vertex_buffer(&device, Some(&queue), &bytes);
                    let charge = self
                        .gpu
                        .gpu_memory
                        .charge(GpuMemoryCategory::Mask, buffer.size());
                    gpu.frame_vertices = Some(buffer);
                    gpu.frame_vertex_count = quads.len() as u32;
                    gpu.frame_origin = origin;
                    gpu.frame_color = Some(color);
                    gpu.frame_charge = Some(charge);
                }
            }
            staged.push(gpu);
        }
        self.scene.masks = staged;
        self.scene.mask_skips = skips;
        // Masks are scene data that change the frame's draw cost; the page-cost
        // knowledge is view-independent but scene-specific, like images.
        self.reset_pacing();
        Ok(())
    }

    /// Build (or rebuild) the complement fill of every resident `inverted` mask so
    /// it covers this frame's visible world rect.
    ///
    /// Called once per frame before the uniforms are written. A mask whose
    /// resident ring already contains the view is left untouched, so a steady
    /// camera or a small pan does no work. The ring is `view ∪ boundary AABB`
    /// grown by [`MASK_RING_MARGIN`], which guarantees it strictly contains the
    /// boundary: even-odd over the two rings is then exactly the complement inside
    /// the visible area.
    pub(crate) fn ensure_inverted_mask_fill(&mut self, view: MaskCoverage) {
        if !view.is_finite() || !self.scene.masks.iter().any(|mask| mask.inverted) {
            return;
        }
        let (Some(device), Some(queue)) = (self.gpu.device.clone(), self.gpu.queue.clone()) else {
            return;
        };
        for index in 0..self.scene.masks.len() {
            if !self.scene.masks[index].inverted {
                continue;
            }
            if self.scene.masks[index]
                .covered
                .is_some_and(|covered| covered.contains(view))
            {
                continue;
            }
            let boundary = self.scene.masks[index].polygon.clone();
            let required = view.union(MaskCoverage::boundary(&boundary));
            let extent = (required.max[0] - required.min[0])
                .max(required.max[1] - required.min[1])
                .max(1.0);
            let ring = required.expanded(extent * MASK_RING_MARGIN);
            match inverted_mask_fill(&boundary, ring) {
                Ok(triangles) if !triangles.is_empty() => {
                    // This runs on the frame path, so an over-budget ring cannot be
                    // a `RenderError`: it is reported as a named mask skip (the same
                    // surface a refused tessellation uses), never as a silent
                    // missing fill.
                    if let Err(refusal) = self
                        .gpu
                        .gpu_memory
                        .admit(&[(GpuMemoryCategory::Mask, (triangles.len() * 12) as u64)])
                    {
                        self.scene.masks[index].vertex_count = 0;
                        self.scene.masks[index].vertices = None;
                        self.scene.masks[index].vertex_charge = None;
                        self.scene.masks[index].covered = None;
                        if !self
                            .scene
                            .mask_skips
                            .contains(&refusal.message().to_string())
                        {
                            self.scene.mask_skips.push(refusal.message().to_string());
                        }
                        continue;
                    }
                    let built = staged_mask(
                        &device,
                        &queue,
                        &boundary,
                        triangles,
                        true,
                        Some(ring),
                        &self.gpu.gpu_memory,
                    );
                    // The frame is independent of the fill's origin (own slot), so
                    // a rebuilt complement ring keeps its resident frame.
                    let previous = &mut self.scene.masks[index];
                    let mut built = built;
                    built.frame_vertices = previous.frame_vertices.take();
                    built.frame_vertex_count = previous.frame_vertex_count;
                    built.frame_origin = previous.frame_origin;
                    built.frame_color = previous.frame_color;
                    built.frame_charge = previous.frame_charge.take();
                    self.scene.masks[index] = built;
                }
                Ok(_) => {
                    self.scene.masks[index].vertex_count = 0;
                    self.scene.masks[index].vertices = None;
                    self.scene.masks[index].covered = None;
                    let reason = "wipeout mask complement fill has no fillable area".to_string();
                    if !self.scene.mask_skips.contains(&reason) {
                        self.scene.mask_skips.push(reason);
                    }
                }
                Err(reason) => {
                    self.scene.masks[index].vertex_count = 0;
                    self.scene.masks[index].vertices = None;
                    self.scene.masks[index].covered = None;
                    if !self.scene.mask_skips.contains(&reason) {
                        self.scene.mask_skips.push(reason);
                    }
                }
            }
        }
    }

    /// Number of resident WIPEOUT masks.
    pub fn mask_count(&self) -> usize {
        self.scene.masks.len()
    }

    /// Named reasons for mask boundaries the last [`Renderer::upload_masks`] or
    /// [`Renderer::ensure_inverted_mask_fill`] call could not fill. Empty means
    /// every requested mask is resident and drawn.
    pub fn mask_skips(&self) -> &[String] {
        &self.scene.mask_skips
    }

    /// Total vertices the resident masks submit (diagnostics).
    pub fn mask_vertex_count(&self) -> u64 {
        self.scene
            .masks
            .iter()
            .map(|mask| u64::from(mask.vertex_count))
            .sum()
    }
}
/// Pack one tessellated mask into its device buffer and resident record.
pub(crate) fn staged_mask(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    boundary: &[Point3],
    triangles: Vec<[f64; 3]>,
    inverted: bool,
    covered: Option<MaskCoverage>,
    ledger: &Arc<GpuMemoryLedger>,
) -> GpuMask {
    let origin = triangles[0];
    let mut bytes = Vec::with_capacity(triangles.len() * 12);
    for point in &triangles {
        for component in [
            (point[0] - origin[0]) as f32,
            (point[1] - origin[1]) as f32,
            (point[2] - origin[2]) as f32,
        ] {
            bytes.extend_from_slice(&component.to_le_bytes());
        }
    }
    let vertices = Renderer::vertex_buffer(device, Some(queue), &bytes);
    let vertex_charge = Some(ledger.charge(GpuMemoryCategory::Mask, vertices.size()));
    GpuMask {
        vertices: Some(vertices),
        vertex_count: triangles.len() as u32,
        origin,
        polygon: Arc::from(boundary.to_vec().into_boxed_slice()),
        inverted,
        covered,
        vertex_charge,
        // The frame is attached by `upload_masks` after staging; it has its own
        // origin and uniform slot, so a rebuild of the fill never invalidates it.
        frame_vertices: None,
        frame_vertex_count: 0,
        frame_origin: [0.0; 3],
        frame_color: None,
        frame_charge: None,
    }
}
/// Closed-boundary frame as pre-expanded anti-aliased line quads.
///
/// Every boundary edge (including the closing one) is expanded with
/// [`plan::push_line_quad`], the exact expansion the line renderer uses, so the
/// frame's ink matches ADR-0009. Coordinates are relative to `origin` (the
/// boundary's first vertex), and the frame's own uniform slot carries that
/// origin's camera-relative matrix.
pub(crate) fn mask_frame_quads(boundary: &[Point3], origin: [f64; 3]) -> Vec<LineQuadVertex> {
    let mut out = Vec::with_capacity(boundary.len() * 6);
    if boundary.len() < 3 {
        return out;
    }
    let local = |point: &Point3| {
        [
            (point.x - origin[0]) as f32,
            (point.y - origin[1]) as f32,
            (point.z - origin[2]) as f32,
        ]
    };
    for index in 0..boundary.len() {
        let a = local(&boundary[index]);
        let b = local(&boundary[(index + 1) % boundary.len()]);
        push_line_quad(&mut out, a, b);
    }
    out
}
/// Submit one mask triangle list: bind its uniform slot, then draw.
///
/// The caller has already bound the mask pipeline (the final pass binds it once).
/// A mask whose fill was refused (or not built yet) has no vertex buffer and draws
/// nothing; the reason is reported through [`Renderer::mask_skips`].
pub(crate) fn draw_mask(
    pass: &mut wgpu::RenderPass<'_>,
    state: &mut EncodeState,
    mask: &GpuMask,
    bind_group: &wgpu::BindGroup,
    uniform_offset: u32,
) {
    let Some(vertices) = mask.vertices.as_ref() else {
        return;
    };
    state.set_bind_group0(pass, bind_group, uniform_offset);
    state.set_vertex_buffer(pass, 0, vertices);
    pass.draw(0..mask.vertex_count, 0..1);
}
/// `(fill draws, frame draws)` for this frame's resident masks.
pub(crate) fn mask_draw_counts(masks: &[GpuMask]) -> (u64, u64) {
    let frames = masks
        .iter()
        .filter(|mask| mask.frame_color.is_some() && mask.frame_vertex_count > 0)
        .count();
    (masks.len() as u64, frames as u64)
}
/// Uniform slots a framed mask needs beyond its fill slot.
pub(crate) fn framed_mask_slot_count(masks: &[GpuMask]) -> usize {
    masks
        .iter()
        .filter(|mask| mask.frame_color.is_some() && mask.frame_vertex_count > 0)
        .count()
}
