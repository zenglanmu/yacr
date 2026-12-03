#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn fixture(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/rvt")
        .join(name);
    std::fs::read(path).expect("RVT fixture is committed")
}
pub(crate) fn request(bytes: Vec<u8>) -> ImportRequest {
    ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: Arc::from(bytes.into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    }
}
pub(crate) fn assert_mesh_invariants(mesh: &cad_domain::Mesh) {
    assert!(
        mesh.normals.is_empty() || mesh.normals.len() == mesh.vertices.len(),
        "normals must be empty or one per vertex"
    );
    assert!(
        mesh.colors.is_empty() || mesh.colors.len() == mesh.vertices.len(),
        "colours must be empty or one per vertex"
    );
    for triangle in &mesh.triangles {
        assert!(
            triangle
                .iter()
                .all(|index| (*index as usize) < mesh.vertices.len()),
            "triangle index is in range"
        );
    }
}
pub(crate) fn bounds(mesh: &cad_domain::Mesh) -> ([f64; 3], [f64; 3]) {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for vertex in &mesh.vertices {
        min[0] = min[0].min(vertex.x);
        min[1] = min[1].min(vertex.y);
        min[2] = min[2].min(vertex.z);
        max[0] = max[0].max(vertex.x);
        max[1] = max[1].max(vertex.y);
        max[2] = max[2].max(vertex.z);
    }
    (min, max)
}
pub(crate) fn glb_fixture() -> Vec<u8> {
    fixture("synthetic-two-node.glb")
}
pub(crate) fn materials_glb_fixture() -> Vec<u8> {
    fixture("synthetic-materials.glb")
}
/// Find the placed mesh whose glTF node carries `name`.
pub(crate) fn placed<'a>(scene: &'a GlbScene, name: &str) -> &'a PlacedMesh {
    scene
        .meshes
        .iter()
        .find(|placed| placed.name.as_deref() == Some(name))
        .unwrap_or_else(|| panic!("the fixture has a node named {name:?}"))
}
/// Import and require a refusal. `ImportedDrawing` is not `Debug`, so
/// `expect_err` cannot be used on the importer's `Result`.
pub(crate) fn import_error(request: &ImportRequest) -> CadError {
    match RvtImporter::new().import(request, &|| false) {
        Ok(_) => panic!("expected an import refusal, got a drawing"),
        Err(error) => error,
    }
}

// ---- Real-model evidence (env-gated, never a skip-as-evidence) -------------
/// Import a real Autodesk sample project when one is supplied.
///
/// This mirrors the `YACR_TEST_DWG` convention: the file is **not** committed
/// (no public, redistributable Revit model with geometry exists), so an unset
/// variable returns early and that skip is **not** evidence. Supply a local
/// path to get real evidence:
///
/// ```text
/// YACR_TEST_RVT=fixtures/rvt/samples/racbasicsampleproject.rvt \
///   cargo test -p cad-connector-rvt real_revit_project -- --nocapture
/// ```
#[test]
pub(crate) fn a_real_revit_project_imports_when_supplied() {
    let Ok(path) = std::env::var("YACR_TEST_RVT") else {
        return;
    };
    let bytes = std::fs::read(&path).expect("YACR_TEST_RVT points at a readable file");
    let byte_count = bytes.len();
    let drawing = RvtImporter::new()
        .import(&request(bytes), &|| false)
        .expect("a real Revit project imports (preview)");

    let mut meshes = 0usize;
    let mut triangles = 0usize;
    let mut explicit_colors = 0usize;
    let mut by_layer_colors = 0usize;
    let mut explicit_opacity = 0usize;
    for entity in drawing.database.entities() {
        if let cad_domain::SemanticGeometry::Mesh(mesh) = &entity.geometry {
            meshes += 1;
            triangles += mesh.triangles.len();
            assert_mesh_invariants(mesh);
            let attributes = drawing.database.entity_render_attributes(entity.id);
            match attributes.color {
                EntityColor::Explicit(_) => explicit_colors += 1,
                _ => by_layer_colors += 1,
            }
            if matches!(attributes.transparency, EntityTransparency::Explicit(_)) {
                explicit_opacity += 1;
            }
        }
    }

    let mut codes: Vec<&str> = drawing
        .report
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    codes.sort_unstable();

    eprintln!(
        "real RVT: bytes={byte_count} meshes={meshes} triangles={triangles} \
         explicit_colors={explicit_colors} by_layer_colors={by_layer_colors} \
         explicit_opacity={explicit_opacity} completeness={} codes={codes:?}",
        drawing.report.completeness_label()
    );

    // Preview geometry must be present: a zero-geometry container is refused
    // before this point, so reaching here with no mesh would be a false success.
    assert!(
        meshes > 0,
        "a real project must yield at least one preview mesh"
    );
    assert!(triangles > 0, "preview meshes must carry triangles");
    assert_eq!(
        explicit_colors + by_layer_colors,
        meshes,
        "every mesh stores exactly one colour provenance"
    );
    // Preview is never a measurement source.
    for capability in &drawing.report.capabilities {
        assert_eq!(
            capability.measure,
            SupportStatus::Unsupported,
            "RVT geometry is preview-only: {} must not claim measurability",
            capability.type_key
        );
    }
}

// ---- Unit 2: GLB -> mesh -------------------------------------------------
#[test]
pub(crate) fn detection_recognises_the_ole_magic_as_the_ole_container() {
    assert_eq!(
        detect_format(&fixture("upstream-metadata-scaffold-2024-no-geometry.rvt")),
        DrawingFormat::Ole
    );
    assert_eq!(
        detect_format(b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1rest"),
        DrawingFormat::Ole
    );
    assert_eq!(
        DrawingFormat::Ole.label(),
        "OLE compound file (Revit or DGN V8)"
    );
    // The glTF intermediate is never a user-visible format.
    assert_eq!(
        detect_format(b"glTF\x02\x00\x00\x00"),
        DrawingFormat::Unknown
    );
}
#[test]
pub(crate) fn two_nodes_keep_distinct_world_bounds() {
    let scene = read_glb(&glb_fixture(), &ImportLimits::default(), &|| false)
        .expect("the synthetic GLB reads");
    assert_eq!(scene.meshes.len(), 2, "one entity per node/mesh instance");
    assert_eq!(scene.nodes_visited, 3, "mesh node, parent group, mesh node");

    for placed in &scene.meshes {
        assert_mesh_invariants(&placed.mesh);
    }
    let mut bounds: Vec<([f64; 3], [f64; 3])> =
        scene.meshes.iter().map(|m| bounds(&m.mesh)).collect();
    bounds.sort_by(|left, right| left.0[0].total_cmp(&right.0[0]));

    // block-a: matrix translation x = -1, half-width 0.5.
    assert!((bounds[0].0[0] + 1.5).abs() < 1e-9, "{:?}", bounds[0]);
    assert!((bounds[0].1[0] + 0.5).abs() < 1e-9, "{:?}", bounds[0]);
    // block-b: parent x = +0.5 + local x = +0.5.
    assert!((bounds[1].0[0] - 0.5).abs() < 1e-9, "{:?}", bounds[1]);
    assert!((bounds[1].1[0] - 1.5).abs() < 1e-9, "{:?}", bounds[1]);

    assert!(
        bounds[0].1[0] < bounds[1].0[0],
        "the two nodes must not stack at the origin: {bounds:?}"
    );
    // glTF +Y up -> CAD +Z up: the square lies in the CAD XY plane.
    for (min, max) in &bounds {
        assert!(
            min[2].abs() < 1e-9 && max[2].abs() < 1e-9,
            "{min:?} {max:?}"
        );
    }
}
#[test]
pub(crate) fn normals_are_rotated_and_normalised() {
    let scene = read_glb(&glb_fixture(), &ImportLimits::default(), &|| false).unwrap();
    for placed in &scene.meshes {
        assert_eq!(placed.mesh.normals.len(), placed.mesh.vertices.len());
        for normal in &placed.mesh.normals {
            assert!((normal.x).abs() < 1e-9);
            assert!((normal.y).abs() < 1e-9);
            assert!((normal.z - 1.0).abs() < 1e-9, "glTF +Y normal -> CAD +Z");
        }
    }
}
#[test]
pub(crate) fn face_limit_names_the_real_count() {
    let limits = ImportLimits {
        max_mesh_faces: Some(1),
        ..ImportLimits::default()
    };
    let error = read_glb(&glb_fixture(), &limits, &|| false)
        .expect_err("2 triangles are over a 1-face limit");
    match error {
        CadError::InvalidInput(message) => assert!(
            message.contains("2 triangle(s)") && message.contains("over the 1 face import limit"),
            "{message}"
        ),
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}
#[test]
pub(crate) fn face_index_limit_names_the_real_count() {
    let limits = ImportLimits {
        max_mesh_face_indices: Some(3),
        ..ImportLimits::default()
    };
    let error = read_glb(&glb_fixture(), &limits, &|| false)
        .expect_err("6 indices are over a 3-index limit");
    match error {
        CadError::InvalidInput(message) => assert!(
            message.contains("6 face corner indices") && message.contains("over the 3"),
            "{message}"
        ),
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}
#[test]
pub(crate) fn entity_limit_names_the_instance_count() {
    let limits = ImportLimits {
        max_entities: 1,
        ..ImportLimits::default()
    };
    let error = read_glb(&glb_fixture(), &limits, &|| false)
        .expect_err("2 instances are over a 1-entity limit");
    match error {
        CadError::InvalidInput(message) => assert!(
            message.contains("more than 1 drawable node/mesh instance"),
            "{message}"
        ),
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}
#[test]
pub(crate) fn cancellation_during_the_walk_is_honoured() {
    let error = read_glb(&glb_fixture(), &ImportLimits::default(), &|| true)
        .expect_err("a cancelled read must stop");
    assert!(matches!(error, CadError::Cancelled), "{error:?}");
}
#[test]
pub(crate) fn patch_a_position_to_nan_is_rejected() {
    let mut bytes = glb_fixture();
    let (json, mut bin) = glb_parts(&bytes);
    bin[0..4].copy_from_slice(&f32::NAN.to_le_bytes());
    bytes = rebuild_glb(&json, &bin);
    let error = read_glb(&bytes, &ImportLimits::default(), &|| false)
        .expect_err("a non-finite vertex is rejected");
    match error {
        CadError::CorruptData(message) => assert!(message.contains(NON_FINITE_VERTEX), "{message}"),
        other => panic!("expected CorruptData, got {other:?}"),
    }
}
#[test]
pub(crate) fn a_degenerate_triangle_is_dropped_and_counted() {
    let mut bytes = glb_fixture();
    let (json, mut bin) = glb_parts(&bytes);
    // First triangle starts at BIN offset 96 in the committed fixture; make it
    // repeat vertex 0 twice, leave the second triangle valid.
    bin[96..102].copy_from_slice(&[0, 0, 0, 0, 1, 0]);
    bytes = rebuild_glb(&json, &bin);
    let scene = read_glb(&bytes, &ImportLimits::default(), &|| false).unwrap();
    assert_eq!(scene.degenerate_triangles, 2, "both instances drop one");
    for placed in &scene.meshes {
        assert_eq!(placed.mesh.triangles.len(), 1);
    }
}
#[test]
pub(crate) fn a_sparse_accessor_is_refused_by_name() {
    let (mut json, bin) = glb_parts(&glb_fixture());
    json["accessors"][0]["sparse"] = json!({
        "count": 1,
        "indices": {"bufferView": 2, "componentType": 5123},
        "values": {"bufferView": 0}
    });
    let error = read_glb(&rebuild_glb(&json, &bin), &ImportLimits::default(), &|| {
        false
    })
    .expect_err("sparse accessors are not implemented");
    match error {
        CadError::Unsupported(message) => assert!(message.contains(SPARSE_ACCESSOR), "{message}"),
        other => panic!("expected Unsupported, got {other:?}"),
    }
}
#[test]
pub(crate) fn an_external_buffer_is_refused() {
    let (mut json, bin) = glb_parts(&glb_fixture());
    json["buffers"][0]["uri"] = json!("data:application/octet-stream;base64,AAAA");
    let error = read_glb(&rebuild_glb(&json, &bin), &ImportLimits::default(), &|| {
        false
    })
    .expect_err("an external buffer is not fetched");
    match error {
        CadError::Unsupported(message) => assert!(message.contains(EXTERNAL_BUFFER), "{message}"),
        other => panic!("expected Unsupported, got {other:?}"),
    }
}
#[test]
pub(crate) fn a_node_cycle_is_refused() {
    let (mut json, bin) = glb_parts(&glb_fixture());
    json["nodes"] = json!([{"name": "cycle", "children": [0]}]);
    json["scenes"] = json!([{"nodes": [0]}]);
    let error = read_glb(&rebuild_glb(&json, &bin), &ImportLimits::default(), &|| {
        false
    })
    .expect_err("a cycle is refused");
    match error {
        CadError::CorruptData(message) => assert!(message.contains(NODE_CYCLE), "{message}"),
        other => panic!("expected CorruptData, got {other:?}"),
    }
}
#[test]
pub(crate) fn a_glb_without_a_scene_is_refused() {
    let (mut json, bin) = glb_parts(&glb_fixture());
    json.as_object_mut().unwrap().remove("scene");
    json.as_object_mut().unwrap().remove("scenes");
    let error = read_glb(&rebuild_glb(&json, &bin), &ImportLimits::default(), &|| {
        false
    })
    .expect_err("no scene is refused");
    match error {
        CadError::CorruptData(message) => assert!(message.contains(NO_SCENE), "{message}"),
        other => panic!("expected CorruptData, got {other:?}"),
    }
}

// ---- Unit 2: glTF texture references (must never appear from rvt) --------
#[test]
pub(crate) fn glb_texture_references_are_counted_not_ignored() {
    // `rvt` 0.27.0 writes no `TEXCOORD_*`, `images` or `textures` (ADR-0038 D6).
    // Injecting them proves the reader notices: the shared mesh is visited by two
    // nodes, plus one image and one texture.
    let (mut json, bin) = glb_parts(&glb_fixture());
    json["meshes"][0]["primitives"][0]["attributes"]["TEXCOORD_0"] = json!(1);
    json["images"] = json!([{ "bufferView": 0, "mimeType": "image/png" }]);
    json["textures"] = json!([{ "source": 0 }]);
    let scene = read_glb(&rebuild_glb(&json, &bin), &ImportLimits::default(), &|| {
        false
    })
    .expect("a GLB with texture references still reads");
    assert_eq!(
        scene.texture_references, 4,
        "2 node instances with TEXCOORD_0 + 1 image + 1 texture"
    );
    for placed in &scene.meshes {
        assert!(placed.mesh.uvs.is_empty(), "no UVs are imported");
        assert!(placed.mesh.texture.is_none(), "no texture is imported");
    }
}
