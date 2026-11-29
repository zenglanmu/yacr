#![allow(unused_imports, unused_macros)]
use super::*;

/// The maximum node-hierarchy depth accepted before the recursion guard trips.
pub(crate) const MAX_NODE_DEPTH: usize = 64;
/// The identity affine applied to scene roots (their local matrix runs once).
pub(crate) const IDENTITY: [[f64; 4]; 4] = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];
/// Walks one scene and inserts one entity per triangle primitive.
pub(crate) struct SceneWalker<'a> {
    document: &'a gltf::Document,
    /// The same document as JSON, used for extensions the `gltf` crate does not
    /// type (`KHR_draco_mesh_compression`).
    json: &'a serde_json::Value,
    buffers: &'a [ResolvedBuffer<'a>],
    limits: &'a ImportLimits,
    cancelled: &'a dyn Fn() -> bool,
    /// Material indices whose base-colour texture info carries
    /// `KHR_texture_transform` (the transform is not applied).
    transformed_materials: &'a BTreeSet<usize>,
    /// Every material's authored PBR declaration, read from the document JSON
    /// (ADR-0039 D4). A missing entry means "no authored PBR" → `pbr: None`.
    pbr_declarations: &'a BTreeMap<usize, PbrDecl>,
    /// The non-REPEAT sampler wrap each texture declares, by texture index.
    /// The renderer samples REPEAT, so any entry here is a named loss.
    wrap_declarations: &'a BTreeMap<usize, WrapDeclaration>,
    referenced_meshes: BTreeSet<usize>,
    /// `TEXCOORD_n` sets that were present but not the imported set.
    ignored_uv_sets: BTreeSet<u32>,
    /// `true` when at least one triangle primitive had no usable positions.
    pub(crate) saw_mesh_without_positions: bool,
}
impl<'a> SceneWalker<'a> {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        document: &'a gltf::Document,
        json: &'a serde_json::Value,
        buffers: &'a [ResolvedBuffer<'a>],
        limits: &'a ImportLimits,
        cancelled: &'a dyn Fn() -> bool,
        transformed_materials: &'a BTreeSet<usize>,
        pbr_declarations: &'a BTreeMap<usize, PbrDecl>,
        wrap_declarations: &'a BTreeMap<usize, WrapDeclaration>,
    ) -> Self {
        SceneWalker {
            document,
            json,
            buffers,
            limits,
            cancelled,
            transformed_materials,
            pbr_declarations,
            wrap_declarations,
            referenced_meshes: BTreeSet::new(),
            ignored_uv_sets: BTreeSet::new(),
            saw_mesh_without_positions: false,
        }
    }

    pub(crate) fn walk(
        &mut self,
        node: &Node<'_>,
        parent_world: &[[f64; 4]; 4],
        stack: &mut Vec<usize>,
        import: &mut MeshImport,
    ) -> CadResult<()> {
        if (self.cancelled)() {
            return Err(CadError::Cancelled);
        }
        let index = node.index();
        if stack.contains(&index) {
            return Err(CadError::CorruptData(format!(
                "{DIAG_NODE_CYCLE}: glTF node {index} closes a hierarchy cycle"
            )));
        }
        if stack.len() >= MAX_NODE_DEPTH {
            return Err(CadError::CorruptData(format!(
                "{DIAG_NODE_DEPTH}: the node hierarchy is deeper than {MAX_NODE_DEPTH} nodes"
            )));
        }
        stack.push(index);

        let world = multiply(parent_world, &local_matrix(node)?);
        if !world.iter().flatten().all(|value| value.is_finite()) {
            return Err(CadError::CorruptData(format!(
                "{DIAG_INVALID_TRANSFORM}: the world transform of glTF node {index} is not finite"
            )));
        }

        if let Some(mesh) = node.mesh() {
            self.referenced_meshes.insert(mesh.index());
            for primitive in mesh.primitives() {
                if (self.cancelled)() {
                    return Err(CadError::Cancelled);
                }
                self.import_primitive(&primitive, mesh.index(), &world, import)?;
            }
        }

        for child in node.children() {
            self.walk(&child, &world, stack, import)?;
        }
        stack.pop();
        Ok(())
    }

    fn import_primitive(
        &mut self,
        primitive: &Primitive<'_>,
        mesh_index: usize,
        world: &[[f64; 4]; 4],
        import: &mut MeshImport,
    ) -> CadResult<()> {
        let label = format!("mesh {mesh_index} primitive {}", primitive.index());
        match primitive.mode() {
            Mode::Triangles => {}
            Mode::TriangleStrip | Mode::TriangleFan => {
                let mode = primitive.mode();
                import.record(
                    Diagnostic {
                        object: None,
                        code: DIAG_PRIMITIVE_MODE_UNSUPPORTED.into(),
                        message: format!(
                            "{label}: primitive mode {mode:?} is not triangulated; the primitive \
                             was skipped"
                        ),
                    },
                    Some(format!("{label}: {mode:?} primitives were skipped")),
                );
                return Ok(());
            }
            other => {
                import.record(
                    Diagnostic {
                        object: None,
                        code: DIAG_PRIMITIVE_MODE_IGNORED.into(),
                        message: format!(
                            "{label}: primitive mode {other:?} carries no triangle geometry and \
                             was ignored"
                        ),
                    },
                    Some(format!("{label}: {other:?} primitives were ignored")),
                );
                return Ok(());
            }
        }

        let draco = crate::draco::geometry(
            self.json,
            self.buffers,
            mesh_index,
            primitive.index(),
            &label,
            import,
        )?;
        let mut build = build_primitive(
            primitive,
            draco.as_ref(),
            world,
            self.buffers,
            self.limits,
            self.transformed_materials,
            self.pbr_declarations,
            self.wrap_declarations,
            import,
        )?;
        for set in &build.ignored_uv_sets {
            self.ignored_uv_sets.insert(*set);
        }
        if build.missing_positions {
            self.saw_mesh_without_positions = true;
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_MESH_WITHOUT_POSITIONS.into(),
                    message: format!(
                        "{label}: a triangle primitive has no usable POSITION attribute; the \
                         primitive was skipped"
                    ),
                },
                Some(format!(
                    "{label}: a triangle primitive had no POSITION attribute"
                )),
            );
            return Ok(());
        }

        if let Some(mesh) = build.mesh.take() {
            if import.entity_count() >= self.limits.max_entities {
                return Err(CadError::InvalidInput(format!(
                    "glTF has more than {} drawable mesh primitive(s), over the {} entity import \
                     limit",
                    import.entity_count(),
                    self.limits.max_entities
                )));
            }
            let object = import.reserve_object()?;
            record_losses(import, Some(object), &label, &build);
            import.push_mesh_with_attributes(
                object,
                mesh,
                EntityRenderAttributes {
                    clip: None,
                    color: build.color,
                    transparency: build.transparency,
                    ..Default::default()
                },
            )?;
        } else {
            record_losses(import, None, &label, &build);
        }
        Ok(())
    }

    /// Report document-level content this importer could not represent.
    pub(crate) fn record_ignored(&self, import: &mut MeshImport) {
        if self.document.skins().next().is_some() {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_SKIN_IGNORED.into(),
                    message: "skins/joints are not imported; geometry is stored in its rest pose"
                        .into(),
                },
                Some("skins are not imported; geometry is stored in its rest pose".into()),
            );
        }
        if self.document.animations().next().is_some() {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_ANIMATION_IGNORED.into(),
                    message: "animations are not imported".into(),
                },
                Some("animations are not imported".into()),
            );
        }
        if self.document.cameras().next().is_some() {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_CAMERA_IGNORED.into(),
                    message: "glTF cameras are not imported".into(),
                },
                Some("glTF cameras are not imported".into()),
            );
        }
        let unreferenced: Vec<usize> = self
            .document
            .meshes()
            .map(|mesh| mesh.index())
            .filter(|index| !self.referenced_meshes.contains(index))
            .collect();
        if !unreferenced.is_empty() {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_UNREFERENCED_MESH.into(),
                    message: format!(
                        "mesh(es) {unreferenced:?} are referenced by no node in the imported \
                         scene and were skipped"
                    ),
                },
                Some("at least one mesh is referenced by no node in the scene".into()),
            );
        }
        if !self.ignored_uv_sets.is_empty() {
            let sets: Vec<u32> = self.ignored_uv_sets.iter().copied().collect();
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_UV_SET_IGNORED.into(),
                    message: format!(
                        "only one UV set per primitive is imported (the set its textures sample); \
                         TEXCOORD set(s) {sets:?} were not read"
                    ),
                },
                // A note, not a loss: UV1+ has no representation in the domain and
                // nothing in the document asked for it to be drawn (ADR-0038 D1).
                None,
            );
        }
    }
}
/// What one triangle primitive produced, plus every loss it incurred.
#[derive(Default)]
pub(crate) struct PrimitiveBuild {
    pub(crate) mesh: Option<Mesh>,
    pub(crate) color: EntityColor,
    pub(crate) transparency: EntityTransparency,
    pub(crate) missing_positions: bool,
    pub(crate) degenerate: usize,
    pub(crate) normals_dropped: usize,
    pub(crate) colors_dropped: usize,
    /// Vertices whose stored alpha was below `1.0` (the mesh has RGB only).
    pub(crate) alpha_dropped: usize,
    /// UV sets the primitive carried but that were not the imported set.
    pub(crate) ignored_uv_sets: Vec<u32>,
    /// The base-colour UV set was unusable and dropped as a whole.
    pub(crate) uvs_dropped: usize,
    /// The base-colour image names bytes this bytes-only import cannot read.
    pub(crate) texture_unavailable: Option<String>,
    /// `register_texture` refused the bytes: the stable marker and its message.
    pub(crate) texture_refused: Option<(String, String)>,
    /// The imported texture's info carried `KHR_texture_transform`.
    pub(crate) texture_transform_not_imported: bool,
    /// The material's base-colour texture bytes are outside the document.
    pub(crate) texture_not_imported: bool,
    pub(crate) material_invalid: bool,
    pub(crate) alpha_mask_not_imported: bool,
    /// Every PBR loss this primitive incurred (ADR-0039 D4).
    pub(crate) pbr: PbrLosses,
    /// Non-REPEAT sampler wraps the imported texture slots declare (the
    /// renderer samples REPEAT; base colour and PBR slots share this set).
    pub(crate) sampler_wraps: WrapLosses,
}
