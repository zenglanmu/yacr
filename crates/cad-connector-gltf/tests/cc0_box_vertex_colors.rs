//! The committed CC0 Khronos `BoxVertexColors.glb` is an **external** import
//! fixture (provenance in `fixtures/gltf/SOURCE.md` and `fixtures/manifest`).
//!
//! This test pins the read path against bytes we did not author: a closed unit
//! cube with per-face vertices, `COLOR_0` vertex colours and no material. It is
//! an import contract, not glTF/vendor compatibility or rendering evidence.

use std::sync::Arc;

use cad_connector_core::{ImportLimits, ImportRequest, Importer};
use cad_connector_gltf::{GltfImporter, GLTF_MESH_TYPE_KEY};
use cad_domain::{Completeness, DatabaseId, DocumentId, SemanticGeometry};

#[test]
fn cc0_box_imports_as_one_closed_mesh_and_keeps_vertex_colours() {
    let bytes = include_bytes!("../../../fixtures/gltf/BoxVertexColors.glb").to_vec();
    let request = ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: Arc::from(bytes.into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    };
    let drawing = GltfImporter::new()
        .import(&request, &|| false)
        .expect("the CC0 BoxVertexColors.glb fixture imports");

    assert_eq!(drawing.report.completeness, Completeness::Complete);
    let meshes: Vec<_> = drawing
        .database
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Mesh(mesh) => Some((entity, mesh)),
            _ => None,
        })
        .collect();
    assert_eq!(meshes.len(), 1, "the cube is one mesh entity");
    let (entity, mesh) = meshes[0];
    assert_eq!(entity.object.type_key, GLTF_MESH_TYPE_KEY);

    // The sample stores 24 per-face vertices and 12 triangles (it is not
    // welded), and gives every vertex a linear VEC3 colour.
    assert_eq!(mesh.vertices.len(), 24);
    assert_eq!(mesh.normals.len(), 24);
    assert_eq!(mesh.triangles.len(), 12);
    assert_eq!(mesh.colors.len(), 24);
    assert!(mesh.triangles.iter().all(|triangle| triangle
        .iter()
        .all(|index| (*index as usize) < mesh.vertices.len())));
    assert!(mesh.uvs.is_empty(), "the source declares no TEXCOORD_0");
    assert!(mesh.texture.is_none());
    assert!(mesh.pbr.is_none(), "the source declares no material");
    assert!(mesh.face_sources.is_empty());

    // glTF is +Y up; the CAD frame is +Z up, so the unit cube [0,1]^3 becomes
    // x 0..1, y -1..0, z 0..1.
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for point in &mesh.vertices {
        for (axis, value) in [point.x, point.y, point.z].into_iter().enumerate() {
            min[axis] = min[axis].min(value);
            max[axis] = max[axis].max(value);
        }
    }
    assert_eq!(min, [0.0, -1.0, 0.0]);
    assert_eq!(max, [1.0, 0.0, 1.0]);

    let codes: Vec<&str> = drawing
        .report
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert!(
        codes.contains(&"import.gltf.units_metres"),
        "the metre unit is reported, not silently guessed: {codes:?}"
    );
    assert!(
        codes.contains(&"import.gltf.frame_converted"),
        "the +Y-up conversion is reported, not silent: {codes:?}"
    );
}
