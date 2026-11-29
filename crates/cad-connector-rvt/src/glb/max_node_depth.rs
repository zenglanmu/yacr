#![allow(unused_imports, unused_macros)]
use super::*;

/// The maximum node-hierarchy depth accepted before a recursion guard trips.
/// glTF trees are shallow; this bounds recursion on hostile input.
pub(crate) const MAX_NODE_DEPTH: usize = 64;
/// The identity affine. Scene roots are visited with it so their local matrix
/// is applied exactly once inside [`visit_node`].
pub(crate) const IDENTITY: [[f64; 4]; 4] = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];
/// One converted node/mesh instance: the caller writes one `DbEntity` for it.
#[derive(Debug)]
pub struct PlacedMesh {
    /// The glTF node name, when the file carries one.
    pub name: Option<String>,
    /// Index into the intermediate model's `entities`, from the node's
    /// `extras.entityIndex` (`rvt`'s viewer identity). One source element split
    /// into several nodes carries the same index on each; `None` when the node
    /// declares no extras (a synthetic fixture, or a non-element node).
    pub entity_index: Option<usize>,
    pub mesh: Mesh,
    /// sRGB colour from the primitive's `baseColorFactor`, or `None` when the
    /// node's triangles carry no usable material (the caller then stores
    /// [`cad_db::EntityColor::ByLayer`]). Never a fabricated colour.
    pub color: Option<[u8; 3]>,
    /// Stored opacity in `[0, 1]` (`1.0` opaque), or `None` when the material
    /// is opaque (the caller stores `ByLayer`, which resolves to opaque) or
    /// carried no usable material.
    pub opacity: Option<f32>,
}
/// Counts of primitive materials that could not become a stored colour.
///
/// Every one of these leaves the affected faces `ByLayer`; none is silently
/// replaced by an invented colour. The importer turns each non-zero count into
/// one `import.rvt.material_ignored` diagnostic.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MaterialLosses {
    /// `primitive.material` named an index past `document.materials`.
    ///
    /// `Gltf::from_slice` validation refuses such a file as
    /// `import.rvt.invalid_glb` before this reader sees it, so this counter is
    /// defence in depth (the lookup must never panic); it is reported if a
    /// future validation path lets the index through.
    pub index_out_of_range: usize,
    /// A `baseColorFactor` component was NaN or infinite.
    pub non_finite: usize,
    /// A `baseColorFactor` component fell outside glTF's `[0, 1]` range.
    pub out_of_range: usize,
    /// Triangle primitives of one node named different materials. The node's
    /// triangles become a single entity (this reader merges a node's
    /// primitives), so picking one would silently recolour the others.
    pub conflicting: usize,
}
impl MaterialLosses {
    /// `true` when no material was dropped.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}
/// A usable material, already converted to stored units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct MaterialStyle {
    pub(crate) color: [u8; 3],
    pub(crate) opacity: Option<f32>,
    /// The exporter chose this opacity instead of reading it for the body's own
    /// single material: a category default, or a body drawn whole taking its
    /// most transparent constituent material's opacity.
    pub(crate) alpha_chosen: bool,
    /// The material's `metallicFactor`/`roughnessFactor`, when it declared at
    /// least one and both survived validation. `None` means the material
    /// declares no PBR scalar: the mesh then keeps `Mesh.pbr = None` and no
    /// spec default is filled in.
    pub(crate) pbr: Option<(f32, f32)>,
}
/// What one primitive's `material` reference resolved to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum PrimitiveMaterial {
    /// The primitive has no material: keep `ByLayer`.
    Absent,
    /// A usable material.
    Usable(MaterialStyle),
    /// A material was named but cannot be trusted; already counted.
    Unusable,
}
/// Aggregate losses from one GLB read, for stable diagnostics.
#[derive(Debug, Default)]
pub struct GlbScene {
    pub meshes: Vec<PlacedMesh>,
    pub nodes_visited: usize,
    pub primitives_skipped: usize,
    pub empty_nodes: usize,
    pub degenerate_triangles: usize,
    pub normals_dropped: usize,
    pub material_losses: MaterialLosses,
    /// Texture references the intermediate GLB carries: one per primitive with a
    /// `TEXCOORD_*` attribute, plus one per document-level `images`/`textures`
    /// entry.
    ///
    /// `rvt` 0.24.0 emits none of these (ADR-0038 D6), so a non-zero count means
    /// the vendored writer changed. The importer reports it as
    /// `import.rvt.texture_not_imported` and imports no UVs/texture: decoding the
    /// images is out of phase-A scope and `vendor/rvt` must not gain a texture
    /// patch (ADR-0035).
    pub texture_references: usize,
    /// Meshes whose stored opacity the exporter **chose** (`extras.alphaSource =
    /// "rvt-rs"`, ADR-0035) rather than read for the body's own single material:
    /// a category's default alpha (e.g. `IFCSPACE` 0.12), or a body drawn whole
    /// that took its most transparent constituent material's opacity. Reported
    /// so neither is mistaken for the file's own transparency of that body.
    pub alpha_chosen: usize,
    /// Meshes that stored a `MeshPbr` from the intermediate glTF.
    ///
    /// Reported once as `import.rvt.pbr_heuristic` (ADR-0039 D4): `rvt` 0.24.0
    /// derives `metallicFactor`/`roughnessFactor` heuristically from the
    /// material **name** (`rvt` `src/ifc/pbr.rs`), not from Revit-authored
    /// material data. That is a note about provenance, not a loss, so it does
    /// not change completeness.
    pub pbr_meshes: usize,
    /// Primitives whose material declared a `metallicFactor`/`roughnessFactor`
    /// that is non-finite or outside glTF's `[0, 1]` range. No `MeshPbr` was
    /// stored for them (never clamped, ADR-0039 D4) and the loss is reported as
    /// `import.rvt.pbr_ignored`, which marks the import `Partial`.
    pub pbr_ignored: usize,
}
/// Read a GLB and return every drawable node/mesh instance in world space.
pub fn read_glb(
    bytes: &[u8],
    limits: &ImportLimits,
    cancelled: &dyn Fn() -> bool,
) -> CadResult<GlbScene> {
    if !bytes.starts_with(b"glTF") {
        return Err(CadError::CorruptData(format!(
            "{EMPTY_GLB}: the intermediate is not a binary glTF (missing the `glTF` magic)"
        )));
    }
    let gltf = Gltf::from_slice(bytes).map_err(|error| {
        CadError::CorruptData(format!(
            "{GLB_INVALID}: the intermediate GLB is invalid: {error}"
        ))
    })?;
    let document = &gltf.document;

    // A GLB produced by `rvt` is self-contained: one binary buffer in the BIN
    // chunk and no external URI. This adapter may not fetch bytes, so an
    // external buffer is refused instead of half-read.
    for buffer in document.buffers() {
        if matches!(buffer.source(), Source::Uri(_)) {
            return Err(CadError::Unsupported(format!(
                "{EXTERNAL_BUFFER}: the GLB references an external buffer URI; only the \
                 self-contained binary chunk `rvt` emits is read"
            )));
        }
    }
    let blob = gltf.blob.as_deref();

    let Some(scene) = document
        .default_scene()
        .or_else(|| document.scenes().next())
    else {
        return Err(CadError::CorruptData(format!(
            "{NO_SCENE}: the GLB declares no scene"
        )));
    };

    let mut scene_out = GlbScene::default();
    // ADR-0038 D6: `rvt` 0.24.0 writes no `images`/`textures`; seeing them means
    // the vendored writer changed. Count them once per document and report the
    // loss instead of ignoring the entries.
    scene_out.texture_references += document.images().len() + document.textures().len();
    // Presence of `metallicFactor`/`roughnessFactor` is invisible in the typed
    // document (see `json_chunk`), so the raw chunk is kept for it.
    let raw = json_chunk(bytes);
    let mut stack = Vec::new();
    for node in scene.nodes() {
        if cancelled() {
            return Err(CadError::Cancelled);
        }
        visit_node(
            document,
            raw.as_ref(),
            blob,
            &node,
            IDENTITY,
            &mut stack,
            limits,
            cancelled,
            &mut scene_out,
        )?;
    }
    Ok(scene_out)
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn visit_node(
    document: &Document,
    raw: Option<&serde_json::Value>,
    blob: Option<&[u8]>,
    node: &Node<'_>,
    parent_world: [[f64; 4]; 4],
    stack: &mut Vec<usize>,
    limits: &ImportLimits,
    cancelled: &dyn Fn() -> bool,
    out: &mut GlbScene,
) -> CadResult<()> {
    if cancelled() {
        return Err(CadError::Cancelled);
    }
    let index = node.index();
    if stack.contains(&index) {
        return Err(CadError::CorruptData(format!(
            "{NODE_CYCLE}: glTF node {index} closes a hierarchy cycle"
        )));
    }
    if stack.len() >= MAX_NODE_DEPTH {
        return Err(CadError::CorruptData(format!(
            "{INVALID_TRANSFORM}: glTF hierarchy is deeper than {MAX_NODE_DEPTH} nodes"
        )));
    }
    out.nodes_visited += 1;
    stack.push(index);

    let world = multiply(parent_world, &local_matrix(node)?);
    if !world.iter().flatten().all(|value| value.is_finite()) {
        return Err(CadError::CorruptData(format!(
            "{INVALID_TRANSFORM}: the world transform of glTF node {index} is not finite"
        )));
    }

    if let Some(mesh) = node.mesh() {
        let mut built = MeshBuild::default();
        // Every triangle primitive of one node becomes a single entity, so a
        // material is used only when all of them agree on it. Differing
        // materials keep the layer colour and are counted (`conflicting`):
        // silently applying one primitive's colour to the others would invent
        // a colour for geometry the source did not give it. `rvt` 0.24.0 emits
        // exactly one primitive per mesh, so this only fires on foreign input.
        let mut agreed: Option<PrimitiveMaterial> = None;
        let mut conflict = false;
        for primitive in mesh.primitives() {
            if cancelled() {
                return Err(CadError::Cancelled);
            }
            // ADR-0038 D6: no `TEXCOORD_*` is emitted by `rvt` 0.24.0 and none
            // is imported here, so a present attribute is counted (once per
            // visited primitive instance) rather than silently ignored.
            if primitive
                .attributes()
                .any(|(semantic, _)| matches!(semantic, Semantic::TexCoords(_)))
            {
                out.texture_references += 1;
            }
            if primitive.mode() == Mode::Triangles {
                build_primitive(blob, &primitive, &world, &mut built)?;
                let style = resolve_material(
                    document,
                    raw,
                    mesh.index(),
                    &primitive,
                    &mut out.material_losses,
                    &mut out.pbr_ignored,
                );
                match agreed {
                    None => agreed = Some(style),
                    Some(previous) if previous != style => conflict = true,
                    _ => {}
                }
            } else {
                out.primitives_skipped += 1;
            }
        }
        let style = match (conflict, agreed) {
            (true, _) => {
                out.material_losses.conflicting += 1;
                None
            }
            (false, Some(PrimitiveMaterial::Usable(style))) => Some(style),
            _ => None,
        };
        if style.is_some_and(|style| style.alpha_chosen) {
            out.alpha_chosen += 1;
        }
        // ADR-0039 D4: only the two scalars are filled in; `rvt` 0.24.0 emits no
        // emissive/occlusion data and no textures, so those stay at their
        // "source declared nothing" defaults. The provenance of the two values
        // (name-based heuristics inside `rvt`) is reported once per document by
        // `import.rvt.pbr_heuristic`, not stored per mesh.
        if let Some((metallic, roughness)) = style.and_then(|style| style.pbr) {
            built.mesh.pbr = Some(MeshPbr {
                metallic: f64::from(metallic),
                roughness: f64::from(roughness),
                ..MeshPbr::default()
            });
        }
        out.degenerate_triangles += built.degenerate;
        out.normals_dropped += built.normals_dropped;
        // A node's mesh may carry several primitives. Normals are per vertex:
        // if any primitive lacks them (or its list was unusable), keeping the
        // other primitives' normals would produce a short list that no consumer
        // can index. Drop the merged list instead.
        if built.normals_absent || built.normals_dropped > 0 {
            built.mesh.normals.clear();
        }
        if built.mesh.triangles.is_empty() {
            out.empty_nodes += 1;
        } else {
            if out.meshes.len() >= limits.max_entities {
                return Err(CadError::InvalidInput(format!(
                    "the GLB has more than {} drawable node/mesh instance(s), over the entity \
                     import limit",
                    limits.max_entities
                )));
            }
            check_mesh_limits(
                node.name().unwrap_or("unnamed node"),
                built.mesh.triangles.len(),
                limits,
            )?;
            if built.mesh.pbr.is_some() {
                out.pbr_meshes += 1;
            }
            out.meshes.push(PlacedMesh {
                name: node.name().map(str::to_string),
                entity_index: node_entity_index(node),
                mesh: built.mesh,
                color: style.map(|style| style.color),
                opacity: style.and_then(|style| style.opacity),
            });
        }
    }

    for child in node.children() {
        visit_node(
            document, raw, blob, &child, world, stack, limits, cancelled, out,
        )?;
    }
    stack.pop();
    Ok(())
}
#[derive(Default)]
pub(crate) struct MeshBuild {
    pub(crate) mesh: Mesh,
    pub(crate) degenerate: usize,
    pub(crate) normals_dropped: usize,
    pub(crate) normals_absent: bool,
}
