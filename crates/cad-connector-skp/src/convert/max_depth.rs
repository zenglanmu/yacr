#![allow(unused_imports, unused_macros)]
use super::*;

/// Maximum instance nesting depth walked. A corrupt or hostile file must not
/// turn the scene walk into unbounded recursion.
pub const MAX_DEPTH: usize = 64;
/// Edge segments one import may emit when the caller leaves
/// [`ImportLimits::max_mesh_edges`] unset.
///
/// This is the reader's own budget, never a truncation: exceeding it is
/// `import.skp.limits_exceeded` with the real count.
///
/// Calibration (2026-12-03): a real 90 MB site model emits 2,525,302 stored
/// segments (2,012,893 face boundary + 512,409 standalone wire) across 29,046
/// placements, so the original 2,000,000 default refused a genuine model by
/// three segments. 16,000,000 keeps a finite amplification guard (a hostile file
/// still cannot make the walk emit unbounded edges) while covering real models
/// of that shape; see `docs/validation-skp-large-model-2026-12-03.md`.
pub const DEFAULT_MAX_MESH_EDGES: usize = 16_000_000;
/// Why one face produced no triangles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceSkip {
    /// Fewer than three ring vertices, a zero-length face normal, or an index
    /// that does not name a vertex of the run.
    Malformed,
    /// The rings are degenerate, self-intersecting, or over the filler's point
    /// budget. The face is reported, not approximated.
    Untriangulable,
}
/// One insertable entity: a material group of one placed run, in world metres.
#[derive(Debug, Clone)]
pub struct PlacedMesh {
    pub mesh: Mesh,
    /// The group's real boundary edges, in world metres (two points each).
    ///
    /// Empty means the group is inserted as a plain
    /// [`cad_domain::SemanticGeometry::Mesh`]; a non-empty set means every
    /// visible face ring of the group was backed by `MeshEdge` records and the
    /// group is inserted as a [`cad_domain::Body3d`] body (ADR-0049).
    pub edges: Vec<Vec<Point3>>,
    /// `None` = no material anywhere on this group (`ByLayer`).
    pub color: Option<[u8; 3]>,
    /// `Some(opacity)` only when the material is genuinely translucent.
    pub opacity: Option<f32>,
    /// Effective material slot this group was built from (`0` = none).
    pub material: u16,
    /// Triangles contributed (equal to `mesh.triangles.len()`).
    pub triangles: usize,
}
/// One standalone wire entity: visible edges no visible face boundary covers.
#[derive(Debug, Clone)]
pub struct PlacedEdges {
    /// World-metre two-point polylines, deduplicated within the group.
    pub edges: Vec<Vec<Point3>>,
    /// `None` = the edge's effective material slot has no colour.
    pub color: Option<[u8; 3]>,
    pub opacity: Option<f32>,
    /// Effective edge material slot (`0` = none).
    pub material: u16,
}
/// What the scene walk saw. Every field is either reported as a diagnostic or
/// used to derive one; nothing here is a silent drop.
#[derive(Debug, Default, Clone)]
pub struct SkpStats {
    /// Geometry runs in the model (definitions + the root run).
    pub runs: usize,
    /// Runs actually placed in the visible scene.
    pub placed_runs: usize,
    /// Scene nodes visited.
    pub nodes: usize,
    /// Instances pruned because the instance itself is hidden.
    pub hidden_instances_pruned: usize,
    /// Instances pruned because their tag (layer) is invisible.
    pub layer_instances_pruned: usize,
    /// Faces skipped because their own tag (layer) is invisible.
    pub invisible_layer_faces_skipped: usize,
    /// Faces skipped because the face itself is hidden.
    pub hidden_faces_skipped: usize,
    /// Faces that produced triangles.
    pub faces_emitted: usize,
    /// Faces dropped because their rings could not be triangulated.
    pub faces_untriangulable: usize,
    /// Faces dropped because their ring indices did not resolve.
    pub faces_malformed: usize,
    /// Placement nests deeper than [`MAX_DEPTH`].
    pub depth_exceeded: usize,
    /// Edge records and the segments they became (ADR-0049). Every record is
    /// either stored or in exactly one skip counter; nothing is a silent drop.
    pub edges: EdgeStats,
    /// Materials in the model.
    pub materials: usize,
    /// Tags (layers) in the model.
    pub layers: usize,
    /// Materials the model declares as textured (embedded image or external
    /// path).
    pub textured_materials: usize,
    /// Faces emitted inside a group that really carries its texture.
    pub textured_faces: usize,
    /// Material groups whose `Mesh` carries a texture key.
    pub textured_groups: usize,
    /// Material groups whose material is textured but whose `Mesh` stays
    /// untextured (external image, refused registration, no UV transform).
    pub untextured_textured_groups: usize,
    /// Textured materials that reference an external image file instead of
    /// embedded bytes.
    pub external_textures: usize,
    /// Textured faces for which no §4v UV transform resolved.
    pub uv_unavailable: usize,
    /// Faces painted with a textured back-face material (not imported).
    pub back_textured_faces: usize,
    /// The first texture registration refusal, verbatim; its `import.texture.*`
    /// marker becomes the diagnostic code.
    pub texture_refusal: Option<String>,
}
/// The plottable result of a scene walk.
#[derive(Debug, Default)]
pub struct SkpScene {
    /// Face/material groups (each inserted as a mesh or a body).
    pub placed: Vec<PlacedMesh>,
    /// Standalone wire entities (edges no visible face boundary covers).
    pub edges: Vec<PlacedEdges>,
    pub stats: SkpStats,
}
impl SkpScene {
    /// Entities this scene will insert.
    pub fn entity_count(&self) -> usize {
        self.placed.len() + self.edges.len()
    }
}
/// Walk `model`'s scene and materialize every visible placement.
///
/// Visibility is WYSIWYG, not archival: hidden instances, hidden faces and
/// invisible tags are pruned (and counted). Layer *names* are flattened onto
/// layer `0`, which the caller reports.
pub fn read_scene(
    model: &skpwright::Model,
    limits: &ImportLimits,
    cancelled: &dyn Fn() -> bool,
    import: &mut MeshImport,
) -> cad_domain::CadResult<SkpScene> {
    let mut stats = SkpStats {
        runs: model.geometry.len(),
        materials: model.materials.len(),
        layers: model.layers.len(),
        textured_materials: model
            .materials
            .iter()
            .filter(|m| matches!(m, skpwright::Material::Textured { .. }))
            .count(),
        ..SkpStats::default()
    };
    let mut placed = Vec::new();
    let mut edges = Vec::new();
    let mut textures = TextureSlots::default();
    let layer_visible = |slot: u16| model.layer_of(slot).is_none_or(|layer| layer.visible);

    // The model-level run (loose geometry no instance places) sits at identity.
    for index in 0..model.geometry.len() {
        if model.geometry[index].def_index.is_some() {
            continue;
        }
        if cancelled() {
            return Err(CadError::Cancelled);
        }
        place_run(
            model,
            index,
            &IDENTITY,
            0,
            &layer_visible,
            limits,
            cancelled,
            import,
            &mut textures,
            &mut placed,
            &mut edges,
            &mut stats,
        )?;
    }

    for node in model.scene() {
        walk(
            model,
            &node,
            0,
            &layer_visible,
            limits,
            cancelled,
            import,
            &mut textures,
            &mut placed,
            &mut edges,
            &mut stats,
        )?;
    }

    Ok(SkpScene {
        placed,
        edges,
        stats,
    })
}
pub(crate) const IDENTITY: [f64; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];
#[allow(clippy::too_many_arguments)]
pub(crate) fn walk(
    model: &skpwright::Model,
    node: &skpwright::Node,
    depth: usize,
    layer_visible: &dyn Fn(u16) -> bool,
    limits: &ImportLimits,
    cancelled: &dyn Fn() -> bool,
    import: &mut MeshImport,
    textures: &mut TextureSlots,
    placed: &mut Vec<PlacedMesh>,
    edges: &mut Vec<PlacedEdges>,
    stats: &mut SkpStats,
) -> cad_domain::CadResult<()> {
    if depth > MAX_DEPTH {
        stats.depth_exceeded += 1;
        return Ok(());
    }
    stats.nodes += 1;
    if node.hidden {
        stats.hidden_instances_pruned += 1;
        return Ok(());
    }
    if !layer_visible(node.layer) {
        stats.layer_instances_pruned += 1;
        return Ok(());
    }
    if let Some(index) = node.run {
        place_run(
            model,
            index,
            &node.world,
            node.material,
            layer_visible,
            limits,
            cancelled,
            import,
            textures,
            placed,
            edges,
            stats,
        )?;
    }
    for child in &node.children {
        walk(
            model,
            child,
            depth + 1,
            layer_visible,
            limits,
            cancelled,
            import,
            textures,
            placed,
            edges,
            stats,
        )?;
    }
    Ok(())
}
