#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn square() -> Vec<[f64; 3]> {
    vec![
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
    ]
}
pub(crate) fn painted_face(outer: Vec<u32>, material: Option<u16>) -> skpwright::MeshFace {
    skpwright::MeshFace {
        outer,
        normal: [0.0, 0.0, 1.0],
        front_material: material,
        ..Default::default()
    }
}
pub(crate) fn mesh_edge(v0: u32, v1: u32) -> skpwright::MeshEdge {
    skpwright::MeshEdge {
        v0,
        v1,
        ..Default::default()
    }
}
pub(crate) fn scene_model(
    vertices: Vec<[f64; 3]>,
    faces: Vec<skpwright::MeshFace>,
    edges: Vec<skpwright::MeshEdge>,
) -> skpwright::Model {
    skpwright::Model {
        geometry: vec![skpwright::GeometryRun {
            def_index: None,
            mesh: skpwright::Mesh {
                vertices,
                faces,
                edges,
                ..Default::default()
            },
            ..Default::default()
        }],
        ..Default::default()
    }
}
pub(crate) fn read(model: &skpwright::Model) -> (crate::SkpScene, MeshImport) {
    let mut import =
        MeshImport::new(&request(Vec::new()), crate::SKP_MESH_TYPE_KEY).expect("import");
    let scene = read_scene(model, &ImportLimits::default(), &|| false, &mut import)
        .expect("the synthetic model walks");
    (scene, import)
}
/// The endpoints of every stored segment, as unordered world pairs.
pub(crate) fn segment_pairs(edges: &[Vec<cad_domain::Point3>]) -> Vec<((u64, u64), (u64, u64))> {
    let key = |p: &cad_domain::Point3| (p.x.to_bits(), p.y.to_bits());
    edges
        .iter()
        .map(|segment| {
            let a = key(&segment[0]);
            let b = key(&segment[1]);
            if a <= b {
                (a, b)
            } else {
                (b, a)
            }
        })
        .collect()
}
#[test]
pub(crate) fn a_quad_with_its_four_ring_edges_becomes_a_body_with_four_edges() {
    let model = scene_model(
        square(),
        vec![painted_face(vec![0, 1, 2, 3], None)],
        vec![
            mesh_edge(0, 1),
            mesh_edge(1, 2),
            mesh_edge(2, 3),
            mesh_edge(3, 0),
        ],
    );
    let (scene, _) = read(&model);

    assert_eq!(scene.placed.len(), 1);
    assert!(
        scene.edges.is_empty(),
        "a face-backed edge is not a standalone wire"
    );
    let placed = &scene.placed[0];
    assert_eq!(
        placed.mesh.triangles.len(),
        2,
        "the quad still triangulates"
    );
    assert_eq!(placed.edges.len(), 4, "one stored segment per ring edge");
    // The stored set is the ring's own sides. A triangulation diagonal would be
    // sqrt(2) long, and none is present.
    for segment in &placed.edges {
        let dx = segment[1].x - segment[0].x;
        let dy = segment[1].y - segment[0].y;
        let length = (dx * dx + dy * dy).sqrt();
        assert!((length - 1.0).abs() < 1e-9, "unexpected segment {length} m");
    }
    assert_eq!(scene.stats.edges.records, 4);
    assert_eq!(scene.stats.edges.boundary, 4);
    assert_eq!(scene.stats.edges.wire, 0);
    assert_eq!(
        scene.stats.edges.covered_by_body, 4,
        "the group's ring records are stored on the body"
    );
    assert_eq!(
        scene.stats.edges.covered_by_mesh, 0,
        "a body group's records must not be counted as mesh-derived coverage"
    );
    assert_eq!(scene.entity_count(), 1);
}
#[test]
pub(crate) fn a_ring_segment_without_a_record_keeps_the_mesh_carrier_and_is_reported() {
    let model = scene_model(
        square(),
        vec![painted_face(vec![0, 1, 2, 3], None)],
        vec![mesh_edge(0, 1), mesh_edge(1, 2), mesh_edge(2, 3)],
    );
    let (scene, _) = read(&model);

    assert_eq!(scene.placed.len(), 1);
    assert!(
        scene.placed[0].edges.is_empty(),
        "an incomplete record set must not produce a body"
    );
    assert_eq!(scene.placed[0].mesh.triangles.len(), 2, "the surface stays");
    assert_eq!(scene.stats.edges.groups_without_records, 1);
    assert_eq!(scene.stats.edges.unrecorded_boundary_segments, 1);
    assert_eq!(
        scene.stats.edges.covered_by_mesh, 3,
        "the mesh group's derived boundary accounts for its three real records"
    );
    assert!(
        scene.edges.is_empty(),
        "the mesh group's triangulated boundary covers its own ring, so no wire duplicates it"
    );

    // The named code is reported once per document, not silently.
    let mut import =
        MeshImport::new(&request(Vec::new()), crate::SKP_MESH_TYPE_KEY).expect("import");
    crate::record_edges(&mut import, &scene.stats);
    let outcome = import.finish().expect("finish");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == crate::DIAG_GROUPS_WITHOUT_EDGE_RECORDS));
}
#[test]
pub(crate) fn only_the_visible_standalone_edge_becomes_a_wire_body() {
    let mut hidden = mesh_edge(1, 2);
    hidden.hidden = true;
    let mut on_invisible_tag = mesh_edge(2, 3);
    on_invisible_tag.layer = 9;
    let mut model = scene_model(
        square(),
        Vec::new(),
        vec![mesh_edge(0, 1), hidden, on_invisible_tag],
    );
    model.layers = vec![skpwright::Layer {
        name: "Hidden".into(),
        visible: false,
        rgba: [0, 0, 0, 255],
    }];
    model.layer_links = vec![(9, 0)];
    let (scene, _) = read(&model);

    assert!(scene.placed.is_empty(), "no faces, no mesh entities");
    assert_eq!(scene.edges.len(), 1, "one wire group");
    assert_eq!(scene.edges[0].edges.len(), 1);
    assert_eq!(scene.edges[0].material, 0);
    assert_eq!(scene.stats.edges.hidden_skipped, 1);
    assert_eq!(scene.stats.edges.invisible_layer_skipped, 1);
    assert_eq!(scene.stats.edges.wire, 1);
    assert_eq!(scene.entity_count(), 1);
}
#[test]
pub(crate) fn a_curve_edge_is_stored_as_its_chord_and_counted() {
    let mut curved = mesh_edge(0, 1);
    curved.curve = Some(0);
    let model = scene_model(square(), Vec::new(), vec![curved]);
    let (scene, _) = read(&model);

    let segment = &scene.edges[0].edges[0];
    assert_eq!(
        segment.len(),
        2,
        "a curve is flattened to its two endpoints"
    );
    assert_eq!((segment[0].x, segment[0].y), (0.0, 0.0));
    assert_eq!((segment[1].x, segment[1].y), (1.0, 0.0));
    assert_eq!(scene.stats.edges.curves_flattened, 1);

    let mut import =
        MeshImport::new(&request(Vec::new()), crate::SKP_MESH_TYPE_KEY).expect("import");
    crate::record_edges(&mut import, &scene.stats);
    let outcome = import.finish().expect("finish");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == crate::DIAG_EDGE_CURVES_FLATTENED));
}
#[test]
pub(crate) fn a_boundary_shared_by_two_material_groups_is_stored_by_both() {
    // Two quads sharing the (1, 2) edge, each painted with its own material.
    let vertices = vec![
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [2.0, 0.0, 0.0],
        [2.0, 1.0, 0.0],
    ];
    let model = scene_model(
        vertices,
        vec![
            painted_face(vec![0, 1, 2, 3], Some(5)),
            painted_face(vec![1, 4, 5, 2], Some(6)),
        ],
        vec![
            mesh_edge(0, 1),
            mesh_edge(1, 2),
            mesh_edge(2, 3),
            mesh_edge(3, 0),
            mesh_edge(1, 4),
            mesh_edge(4, 5),
            mesh_edge(5, 2),
        ],
    );
    let (scene, _) = read(&model);

    assert_eq!(scene.placed.len(), 2, "one group per material");
    assert_eq!(scene.stats.edges.boundary, 8, "four segments per group");
    let shared = (
        (1.0f64.to_bits(), 0.0f64.to_bits()),
        (1.0f64.to_bits(), 1.0f64.to_bits()),
    );
    for placed in &scene.placed {
        assert_eq!(placed.edges.len(), 4);
        assert!(
            segment_pairs(&placed.edges).contains(&shared),
            "the shared boundary is stored by each group (display data, no cross-group identity)"
        );
    }
    assert!(
        scene.edges.is_empty(),
        "every record is a face boundary, so nothing is a wire"
    );
}
#[test]
pub(crate) fn an_edge_record_on_a_failed_face_becomes_a_wire_group() {
    // The face is degenerate (collinear ring) so it emits no triangles; its real
    // edges are not part of any visible face boundary and stay visible.
    let vertices = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
    let model = scene_model(
        vertices,
        vec![painted_face(vec![0, 1, 2], None)],
        vec![mesh_edge(0, 1), mesh_edge(1, 2), mesh_edge(2, 0)],
    );
    let (scene, _) = read(&model);

    assert!(scene.placed.is_empty(), "the degenerate face emits no mesh");
    assert_eq!(scene.edges.len(), 1, "its edges are still visible geometry");
    assert_eq!(scene.edges[0].edges.len(), 3);
    assert_eq!(scene.stats.edges.wire, 3);
}
#[test]
pub(crate) fn a_wire_group_is_coloured_by_its_own_edge_material() {
    let mut painted = mesh_edge(0, 1);
    painted.material = Some(5);
    let mut model = scene_model(square(), Vec::new(), vec![painted, mesh_edge(2, 3)]);
    model.materials = vec![skpwright::Material::Solid {
        name: "Red".into(),
        rgba: [255, 0, 0, 255],
        opacity: 1.0,
        colorize_type: 0,
    }];
    model.material_links = vec![(5, 0)];
    let (scene, _) = read(&model);

    assert_eq!(
        scene.edges.len(),
        2,
        "one wire group per effective material"
    );
    let red = scene
        .edges
        .iter()
        .find(|group| group.material == 5)
        .expect("the painted group");
    assert_eq!(red.color, Some([255, 0, 0]));
    let by_layer = scene
        .edges
        .iter()
        .find(|group| group.material == 0)
        .expect("the unpainted group");
    assert_eq!(by_layer.color, None, "no material, no invented colour");
}
/// The 2026 writer needs an edge per face-ring segment, so a written quad always
/// satisfies ADR-0049's carrier rule; the read-back is a display body.
#[test]
pub(crate) fn a_written_quad_imports_as_a_display_body_with_its_four_edges() {
    let model = written_model(
        skpwright::Material::Solid {
            name: "Plain".into(),
            rgba: [30, 60, 90, 255],
            opacity: 1.0,
            colorize_type: 0,
        },
        None,
    );
    let bytes = write_and_reread(&model);
    let drawing = SkpImporter::new()
        .import(&request(bytes), &|| false)
        .expect("the written quad imports");

    assert_eq!(drawing.database.entities().count(), 1);
    let entity = drawing.database.entities().next().expect("the entity");
    assert_eq!(entity.object.type_key, crate::SKP_MESH_TYPE_KEY);
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("a complete record set makes the group a display body");
    };
    assert_eq!(body.kind, cad_domain::BodyKind::Unknown);
    assert!(matches!(
        body.exact,
        cad_domain::BodyExact::Unavailable { .. }
    ));
    assert_eq!(body.display.precision, cad_domain::Precision::Unknown);
    assert_eq!(body.display.tolerance, None);
    assert!(matches!(
        body.display.completeness,
        Completeness::Partial(_)
    ));
    assert_eq!(body.display.mesh.triangles.len(), 2);
    assert_eq!(body.display.edges.len(), 4, "the quad's four real edges");
    assert!(drawing
        .report
        .capabilities
        .iter()
        .any(|capability| capability.type_key == crate::SKP_MESH_TYPE_KEY));
}
pub(crate) fn written_edges_only() -> skpwright::Model {
    skpwright::Model {
        geometry: vec![skpwright::GeometryRun {
            def_index: None,
            mesh: skpwright::Mesh {
                vertex_pids: vec![0; 4],
                vertices: square(),
                faces: Vec::new(),
                edges: vec![mesh_edge(0, 1), mesh_edge(2, 3)],
                vertices_in: Vec::new(),
            },
            ..Default::default()
        }],
        ..Default::default()
    }
}
