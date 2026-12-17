#![allow(unused_imports, unused_macros)]
use super::*;

/// Paint order of the first highlight batch.
///
/// Above the drawing geometry (`0`). A selection is a transient decoration of
/// the base drawing; tool previews use a still-higher order (see
/// `cad_app::render_scene::overlay::PREVIEW_DRAW_ORDER`).
pub const HIGHLIGHT_DRAW_ORDER: i64 = 900_000;
/// Default overlay alpha: visible but not opaque.
pub const DEFAULT_HIGHLIGHT_ALPHA: f32 = 0.55;
/// Default overlay tint: a warm selection highlight, distinct from the drawing's
/// normal per-entity colours.
///
/// This is the **sub-element overlay** tint only (via [`HighlightOptions::color`]).
/// Entity-level selection/hover is tinted by the renderer's in-stream flags path,
/// whose shader tint constants (`SELECTED_TINT`/`HOVERED_TINT` in
/// `cad-render-wgpu`) are a separate, mechanical choice — changing this constant
/// does not affect an entity-level selection.
pub const DEFAULT_HIGHLIGHT_COLOR: [f32; 3] = [1.0, 0.62, 0.19];
/// Selection/hover/visibility bits of the renderer's in-stream flags path.
///
/// These are the **canonical bit values**: the renderer (`cad-render-wgpu`)
/// re-exports them and its WGSL shaders declare the matching constants. A host
/// resolves an entity-level selection into `(SelectionRef, bits)` pairs and hands
/// them to the renderer, which maps each ref to the pick keys of the resident
/// whole-entity batches whose sources name it (see `Renderer::set_entity_flags`).
/// The *tint colours* those bits select are the renderer's shader constants, not
/// [`DEFAULT_HIGHLIGHT_COLOR`] (which is the sub-element overlay tint).
///
/// The bits are a *whole-entity* visual state, not a sub-element one: a merged
/// batch that concatenated several sources is tinted as a whole (documented
/// granularity limit), and a mesh face still needs the sub-element overlay above.
pub const FLAG_SELECTED: u32 = 1 << 0;
/// Hovered (lighter tint of the same mechanism).
pub const FLAG_HOVERED: u32 = 1 << 1;
/// Hidden: the fragment is discarded, so a flagged entity is not drawn.
pub const FLAG_HIDDEN: u32 = 1 << 2;
/// Overlay paint parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HighlightOptions {
    /// `draw_order` of the first emitted batch; each further batch increments
    /// it so the overlay is deterministic and stable under a sort.
    pub draw_order: i64,
    /// Constant per-batch alpha in `[0, 1]` (sanitised like every other batch).
    pub alpha: f32,
    /// Overlay tint as normalized sRGB in `[0, 1]`, carried onto every emitted
    /// batch's `color` (sanitised by [`crate::sanitize_color`]).
    pub color: [f32; 3],
}
impl Default for HighlightOptions {
    fn default() -> Self {
        HighlightOptions {
            draw_order: HIGHLIGHT_DRAW_ORDER,
            alpha: DEFAULT_HIGHLIGHT_ALPHA,
            color: DEFAULT_HIGHLIGHT_COLOR,
        }
    }
}
/// The generated highlight overlay.
#[derive(Debug, Clone, PartialEq)]
pub struct HighlightScene {
    /// Overlay batches, in deterministic selection order. Empty when nothing is
    /// highlighted; never a fabricated batch.
    pub batches: Vec<RenderBatch>,
    /// `Complete` when every visible, resolvable selection was drawn; `Partial`
    /// / `Missing` with one reason per selection that could not be.
    pub completeness: Completeness,
    /// Machine-keyed diagnostics (`highlight.*`); never translated prose.
    pub diagnostics: Vec<Diagnostic>,
    /// How many **entity-level** refs were seen and routed to the renderer's
    /// in-stream flags path instead of producing an overlay batch.
    ///
    /// An entity-level ref contributes no batch by design (it is tinted in-shader
    /// by `cad_render_wgpu`'s `set_entity_flags`), so it is not a gap and does not
    /// make the scene `Partial`. This count makes that shape explicit instead of
    /// an unexplained empty/`Complete` result; the caller is expected to route
    /// those refs to the flags path.
    pub entity_level_refs: usize,
}
impl HighlightScene {
    /// Number of overlay batches produced.
    pub fn drawn(&self) -> usize {
        self.batches.len()
    }

    /// Whether the overlay is empty.
    pub fn is_empty(&self) -> bool {
        self.batches.is_empty()
    }
}
/// Build the highlight overlay for `selection`.
///
/// * `selection` — the exact refs (entity + instance + sub-element) to draw.
/// * `representations` — the authoritative display representations, consumed
///   read-only; the caller keeps ownership and the scene cache untouched.
/// * `visible` — session visibility predicate; a ref it rejects contributes
///   nothing and is not an error.
///
/// The result is deterministic: selections are processed in the given order,
/// representations/fragments in iterator order, and triangles in ascending
/// index order. An empty selection or a selection whose refs are all hidden is
/// an explicit empty overlay, not an error.
pub fn highlight_batches<'a, I>(
    selection: &[SelectionRef],
    representations: I,
    visible: impl Fn(&SelectionRef) -> bool,
    options: &HighlightOptions,
) -> HighlightScene
where
    I: IntoIterator<Item = &'a DisplayRepresentation>,
{
    let fragments: Vec<&DisplayFragment> = representations
        .into_iter()
        .flat_map(|representation| representation.fragments.iter())
        .collect();

    let mut scene = HighlightScene {
        batches: Vec::new(),
        completeness: Completeness::Complete,
        diagnostics: Vec::new(),
        entity_level_refs: 0,
    };
    let mut order = options.draw_order;

    for reference in selection {
        if reference.sub_element.is_none() {
            // Whole-entity refs are the renderer's in-stream flags path, not an
            // overlay batch: count them so the result's shape is explicit and
            // they are never mistaken for a silently-dropped selection.
            scene.entity_level_refs += 1;
        }
        if !visible(reference) {
            // Hidden is a session choice: it is not `Partial`.
            continue;
        }
        let matching: Vec<&DisplayFragment> = fragments
            .iter()
            .copied()
            .filter(|fragment| same_entity_instance(&fragment.source, reference))
            .collect();
        // A block reference has no fragment of its own: its members are emitted
        // with an instance path rooted at the reference. Selecting the INSERT
        // row is the flags path (the renderer tints those members through the
        // pick sources), so a missing same-entity fragment here is not a
        // dangling selection. Only a ref with neither its own fragment nor a
        // descendant placement is unresolved.
        if matching.is_empty()
            && reference.sub_element.is_none()
            && fragments.iter().any(|fragment| {
                fragment.source.document == reference.document
                    && fragment.source.instance.0.first() == Some(&reference.entity)
            })
        {
            continue;
        }
        if matching.is_empty() {
            scene.missing(
                "highlight.unresolved",
                format!(
                    "selection {} is not present in the supplied representations",
                    SelectionLabel(reference)
                ),
            );
            continue;
        }

        // An edge sub-element has no face to tint. Falling through to the
        // face-only overlay would report `highlight.face-missing` as a
        // `Missing` scene, which the host promotes to its red error banner even
        // though the selection resolved fine. State the capability gap as a
        // display approximation instead (edge highlighting is not implemented).
        if let Some(id) = &reference.sub_element {
            if id.source_key.starts_with("mesh:edge:") {
                scene.partial(
                    "highlight.edge-unsupported",
                    format!(
                        "selection {} is a mesh edge; this build draws no edge overlay                          (face highlight only)",
                        SelectionLabel(reference)
                    ),
                );
                continue;
            }
        }
        let mut drawn = 0usize;
        let mut opaque = 0usize;
        let mut unsupported = false;
        let mut primitive_unsupported = false;
        for fragment in &matching {
            if sanitize_alpha(fragment.alpha) <= 0.0 {
                continue;
            }
            opaque += 1;
            // Entity-level refs are the renderer's in-stream flags path, not an
            // overlay batch: drawing one here would double-highlight the entity.
            // Only a sub-element (mesh face) still needs its own small draw.
            let batch = match &reference.sub_element {
                None => None,
                Some(id) => face_only(reference, fragment, id, order, options.alpha, options.color),
            };
            match batch {
                Some(batch) => {
                    scene.batches.push(batch);
                    order += 1;
                    drawn += 1;
                }
                None => {
                    if reference.sub_element.is_some() {
                        match &fragment.primitive {
                            DisplayPrimitive::Text { .. }
                            | DisplayPrimitive::Image { .. }
                            | DisplayPrimitive::Instance { .. } => {
                                unsupported = true;
                                scene.partial(
                                    "highlight.unsupported",
                                    format!(
                                        "selection {} is a primitive the scene cannot batch",
                                        SelectionLabel(reference)
                                    ),
                                );
                            }
                            // A drawable non-mesh fragment (wireframe line
                            // segments, a polyline, a conic) has no triangle to
                            // tint: the face highlight needs the shaded mesh.
                            DisplayPrimitive::Lines(_)
                            | DisplayPrimitive::LineSegments(_)
                            | DisplayPrimitive::Points(_)
                            | DisplayPrimitive::Conic(_)
                            | DisplayPrimitive::Mask { .. } => {
                                primitive_unsupported = true;
                            }
                            DisplayPrimitive::Mesh(_)
                            | DisplayPrimitive::MeshWithoutEdgeOverlay(_)
                            | DisplayPrimitive::MeshWithStoredEdges { .. } => {}
                        }
                    }
                }
            }
        }

        if drawn == 0 && !unsupported && reference.sub_element.is_some() {
            if opaque == 0 {
                scene.partial(
                    "highlight.invisible",
                    format!(
                        "selection {} is fully transparent and contributes no batch",
                        SelectionLabel(reference)
                    ),
                );
            } else if primitive_unsupported {
                scene.partial(
                    "highlight.primitive-unsupported",
                    format!(
                        "selection {} cannot be highlighted: the display fragment is not a mesh \
                         and this style cannot draw a sub-element overlay",
                        SelectionLabel(reference)
                    ),
                );
            } else {
                scene.missing(
                    "highlight.face-missing",
                    format!(
                        "selection {}: no mesh triangle carries that stable source id",
                        SelectionLabel(reference)
                    ),
                );
            }
        }
    }

    scene
}
/// Face-only overlay for a sub-element selection. Returns `None` when the
/// fragment is not a mesh or no triangle carries the selected source id.
pub(crate) fn face_only(
    reference: &SelectionRef,
    fragment: &DisplayFragment,
    id: &SubElementId,
    draw_order: i64,
    alpha: f32,
    color: [f32; 3],
) -> Option<RenderBatch> {
    match &fragment.primitive {
        DisplayPrimitive::Mesh(mesh) | DisplayPrimitive::MeshWithStoredEdges { mesh, .. } => {
            mesh_batch(reference, mesh, id, draw_order, alpha, color, false)
        }
        // A highlight over a text glyph must hide with the glyph during
        // navigation, so the overlay carries the source class.
        DisplayPrimitive::MeshWithoutEdgeOverlay(mesh) => {
            mesh_batch(reference, mesh, id, draw_order, alpha, color, true)
        }
        _ => None,
    }
}
/// Build a face-only overlay mesh batch.
///
/// Selects only the triangles whose `face_sources` equal `id`. Vertices are
/// compacted to those referenced by the selected triangles and rebased on a
/// local origin. Normals are carried only when the mesh has one per vertex;
/// otherwise they are left empty for the renderer's repair path. Returns `None`
/// when no in-range triangle carries the id.
pub(crate) fn mesh_batch(
    reference: &SelectionRef,
    mesh: &Mesh,
    id: &SubElementId,
    draw_order: i64,
    alpha: f32,
    color: [f32; 3],
    text_glyph: bool,
) -> Option<RenderBatch> {
    let selected: Vec<[u32; 3]> = mesh
        .triangles
        .iter()
        .enumerate()
        .filter(|(index, tri)| {
            let in_range = tri.iter().all(|&i| (i as usize) < mesh.vertices.len());
            if !in_range {
                return false;
            }
            matches!(mesh.face_sources.get(*index), Some(Some(s)) if s == id)
        })
        .map(|(_, tri)| *tri)
        .collect();
    if selected.is_empty() {
        return None;
    }

    let origin = mesh.vertices[selected[0][0] as usize];
    let carry_normals = mesh.normals.len() == mesh.vertices.len();
    let mut remap: Vec<Option<u32>> = vec![None; mesh.vertices.len()];
    let mut vertices: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<[u32; 3]> = Vec::with_capacity(selected.len());
    for tri in &selected {
        let mut out = [0u32; 3];
        for (slot, &vertex) in tri.iter().enumerate() {
            let vi = vertex as usize;
            let mapped = match remap[vi] {
                Some(mapped) => mapped,
                None => {
                    let mapped = vertices.len() as u32;
                    remap[vi] = Some(mapped);
                    let p = mesh.vertices[vi];
                    vertices.push([
                        (p.x - origin.x) as f32,
                        (p.y - origin.y) as f32,
                        (p.z - origin.z) as f32,
                    ]);
                    if carry_normals {
                        let n = mesh.normals[vi];
                        normals.push([n.x as f32, n.y as f32, n.z as f32]);
                    }
                    mapped
                }
            };
            out[slot] = mapped;
        }
        indices.push(out);
    }

    Some(RenderBatch {
        conics: Vec::new(),
        local_origin: origin,
        topology: RenderTopology::Mesh,
        vertices,
        normals,
        // A highlight recolours the whole overlay uniformly, so any per-vertex
        // gradient colour is intentionally dropped here.
        colors: Vec::new(),
        // A highlight is a **solid tint overlay**, never a textured draw: it must
        // stay visible over the surface it marks, so it carries no UV0 and no
        // texture key (ADR-0038 D8). Empty `uvs` with `texture: None` is the
        // documented untextured batch form, so the batch invariant holds.
        uvs: Vec::new(),
        texture: None,
        // A solid tint overlay is never a PBR draw either (ADR-0039, mirroring
        // the ADR-0038 D8 rule for textures).
        pbr: None,
        indices,
        edges: Vec::new(),
        mirrored: false,
        alpha: sanitize_alpha(alpha),
        color: crate::sanitize_color(color),
        color_unresolved: false,
        lineweight: 0.0,
        lineweight_unresolved: false,
        // The highlight overlay is solid: the fragment's dash pattern is not
        // reapplied to the tint so the selection stays fully visible.
        linetype: cad_db::LinetypePattern::continuous(),
        linetype_unresolved: false,
        sources: vec![reference.clone()],
        draw_order,
        // The tint overlay follows its source's display class: a highlighted
        // text glyph must hide with the glyph during navigation.
        text_glyph,
    })
}
/// Whether a fragment's source and a selection ref name the same object,
/// ignoring the sub-element (which the face filter applies separately).
///
/// Identity is `document + entity + instance`; two INSERT placements stay
/// distinct because their `InstancePath`s differ.
pub(crate) fn same_entity_instance(fragment: &SelectionRef, reference: &SelectionRef) -> bool {
    fragment.document == reference.document
        && fragment.entity == reference.entity
        && fragment.instance == reference.instance
}
/// Minimal identity for a diagnostic message: entity, instance path and
/// sub-element key.
pub(crate) struct SelectionLabel<'a>(&'a SelectionRef);
impl std::fmt::Display for SelectionLabel<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "entity {}", self.0.entity.0)?;
        if !self.0.instance.0.is_empty() {
            let path: Vec<String> = self.0.instance.0.iter().map(|e| e.0.to_string()).collect();
            write!(f, " @ [{}]", path.join(" > "))?;
        }
        if let Some(sub) = &self.0.sub_element {
            write!(f, " #{}", sub.source_key)?;
        }
        Ok(())
    }
}
