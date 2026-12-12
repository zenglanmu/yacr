//! P-MESH-2/3 command contracts: mesh face move, press/pull, refine, smooth and
//! hole cap.
//!
//! These drive the real `cad-mesh-edit` layer through `Application::execute`; the
//! kernel is not involved. The drawing is a 2×2×2 cube whose two top triangles
//! carry the source face key `top`.

use super::*;

fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn cube_mesh(with_top: bool) -> cad_domain::Mesh {
    let vertices = vec![
        p3(0.0, 0.0, 0.0),
        p3(2.0, 0.0, 0.0),
        p3(2.0, 2.0, 0.0),
        p3(0.0, 2.0, 0.0),
        p3(0.0, 0.0, 2.0),
        p3(2.0, 0.0, 2.0),
        p3(2.0, 2.0, 2.0),
        p3(0.0, 2.0, 2.0),
    ];
    let mut triangles = vec![
        [0, 2, 1],
        [0, 3, 2],
        [4, 5, 6],
        [4, 6, 7],
        [0, 1, 5],
        [0, 5, 4],
        [1, 2, 6],
        [1, 6, 5],
        [2, 3, 7],
        [2, 7, 6],
        [3, 0, 4],
        [3, 4, 7],
    ];
    let top = SubElementId {
        source_key: "top".into(),
        topology_revision: Revision(0),
    };
    let mut face_sources = vec![None; triangles.len()];
    face_sources[2] = Some(top.clone());
    face_sources[3] = Some(top);
    if !with_top {
        triangles.remove(3);
        triangles.remove(2);
        face_sources.remove(3);
        face_sources.remove(2);
    }
    cad_domain::Mesh {
        vertices,
        triangles,
        normals: Vec::new(),
        face_sources,
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    }
}

fn app_with_mesh(mesh: cad_domain::Mesh) -> (Application, SessionState, EntityId) {
    app_with_mesh_domain(mesh, None)
}

fn app_with_mesh_domain(
    mesh: cad_domain::Mesh,
    domain: Option<cad_domain::ApplicationDomain>,
) -> (Application, SessionState, EntityId) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let id = EntityId(70);
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(70),
                type_key: "AcDbSubDMesh".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id,
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Mesh(mesh),
            draw_order: 0,
        })
        .unwrap();
    let mut drawing = builder.finish().unwrap();
    drawing.set_application_domain(domain);
    let (mut app, session) = application_with_document();
    let mut document = document_with(drawing, DocumentIdentity::Sha256([0u8; 32]));
    // The live domain is the document slot; the database copy is only the
    // archive/import seed.
    document.persistence.header.application_domain = domain;
    app.workspace.documents.insert(DocumentId(1), document);
    (app, session, id)
}

fn face_ref(id: EntityId) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: id,
        instance: InstancePath::default(),
        sub_element: Some(SubElementId {
            source_key: "top".into(),
            topology_revision: Revision(0),
        }),
    }
}

fn whole_ref(id: EntityId) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: id,
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn select(session: &mut SessionState, refs: Vec<SelectionRef>) {
    session.selection = SelectionSet::from_refs(refs);
}

fn stored_mesh(app: &Application) -> cad_domain::Mesh {
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.as_ref();
    let entity = drawing.entities().next().expect("one mesh");
    let SemanticGeometry::Mesh(mesh) = &entity.geometry else {
        panic!("a mesh edit must store SemanticGeometry::Mesh");
    };
    mesh.clone()
}

fn signed_volume(mesh: &cad_domain::Mesh) -> f64 {
    let mut six = 0.0;
    for triangle in &mesh.triangles {
        let a = mesh.vertices[triangle[0] as usize];
        let b = mesh.vertices[triangle[1] as usize];
        let c = mesh.vertices[triangle[2] as usize];
        six += a.x * (b.y * c.z - b.z * c.y) - a.y * (b.x * c.z - b.z * c.x)
            + a.z * (b.x * c.y - b.y * c.x);
    }
    six / 6.0
}

fn refusal(error: CadError) -> String {
    match error {
        CadError::InvalidInput(text) | CadError::Unsupported(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    }
}

#[test]
fn move_on_a_mesh_face_moves_the_region_and_stays_closed() {
    let (mut app, mut session, id) = app_with_mesh(cube_mesh(true));
    select(&mut session, vec![face_ref(id)]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: vec![face_ref(id)],
            delta: p3(0.0, 0.0, 1.0),
        },
    )
    .expect("MOVE on a mesh face");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mesh.move_faces"));
    let mesh = stored_mesh(&app);
    assert!((signed_volume(&mesh) - 12.0).abs() < 1e-9);
    assert!(mesh
        .face_sources
        .iter()
        .any(|source| source.as_ref().is_some_and(|id| id.source_key == "top")));
    assert!(app.can_undo(&DocumentId(1)));
}

#[test]
fn move_on_a_mesh_edge_translates_both_endpoints() {
    let (mut app, mut session, id) = app_with_mesh(cube_mesh(true));
    let key = cad_domain::mesh_edge_key(p3(0.0, 0.0, 2.0), p3(2.0, 0.0, 2.0));
    let edge_ref = SelectionRef {
        document: DocumentId(1),
        entity: id,
        instance: InstancePath::default(),
        sub_element: Some(SubElementId {
            source_key: key.clone(),
            topology_revision: Revision(0),
        }),
    };
    select(&mut session, vec![edge_ref.clone()]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: vec![edge_ref],
            delta: p3(0.0, 0.0, 1.0),
        },
    )
    .expect("MOVE on a mesh edge");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mesh.move_edges"));
    let mesh = stored_mesh(&app);
    assert_eq!(
        cad_mesh_edit::classify(&cad_mesh_edit::weld(&mesh).unwrap()).class,
        cad_mesh_edit::MeshClass::ClosedManifold
    );
    assert!(signed_volume(&mesh) > 8.0);
    // The moved endpoints produce a new geometry-derived key.
    assert!(cad_mesh_edit::edge_for_key(&cad_mesh_edit::weld(&mesh).unwrap(), &key).is_err());
}

#[test]
fn move_on_a_mesh_without_source_ids_refuses_by_name() {
    let mut mesh = cube_mesh(true);
    mesh.face_sources.clear();
    let (mut app, mut session, id) = app_with_mesh(mesh);
    select(&mut session, vec![face_ref(id)]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: vec![face_ref(id)],
            delta: p3(0.0, 0.0, 1.0),
        },
    )
    .expect_err("no face identity");
    assert!(refusal(error).contains("mesh.face_identity_unavailable"));
    assert_eq!(revision(&app), Revision(0));
}

#[test]
fn presspull_on_a_mesh_face_uses_the_region_normal() {
    let (mut app, mut session, id) = app_with_mesh(cube_mesh(true));
    session
        .set_tool_parameter(ToolParameter::PressPullDistance, ToolValue::Number(1.0))
        .expect("distance");
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::PressPull),
        CommandPayload::PressPullFace {
            body: face_ref(id),
            seed: p3(1.0, 1.0, 2.0),
            copy: false,
        },
    )
    .expect("PRESSPULL on a mesh face");
    assert!(error
        .diagnostics
        .iter()
        .any(|row| row.code == "mesh.presspull"));
    assert!((signed_volume(&stored_mesh(&app)) - 12.0).abs() < 1e-9);
}

#[test]
fn meshrefine_subdivides_the_selected_mesh_in_one_undo() {
    let (mut app, mut session, id) = app_with_mesh(cube_mesh(true));
    select(&mut session, vec![whole_ref(id)]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MeshRefine),
        CommandPayload::None,
    )
    .expect("MESHREFINE");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mesh.refine"));
    assert_eq!(stored_mesh(&app).triangles.len(), 48);
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map_or(0, |history| history.undo_depth()),
        1
    );
}

#[test]
fn meshsmooth_keeps_a_closed_mesh_closed() {
    let (mut app, mut session, id) = app_with_mesh(cube_mesh(true));
    select(&mut session, vec![whole_ref(id)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MeshSmooth),
        CommandPayload::None,
    )
    .expect("MESHSMOOTH");
    let mesh = stored_mesh(&app);
    assert!(signed_volume(&mesh) > 0.0);
    assert_eq!(
        cad_mesh_edit::classify(&cad_mesh_edit::weld(&mesh).unwrap()).class,
        cad_mesh_edit::MeshClass::ClosedManifold
    );
}

#[test]
fn meshcap_fills_the_removed_top_hole_and_reports_it() {
    let (mut app, mut session, id) = app_with_mesh(cube_mesh(false));
    select(&mut session, vec![whole_ref(id)]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MeshCap),
        CommandPayload::None,
    )
    .expect("MESHCAP");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mesh.hole_filled"));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mesh.cap_closed"));
    let mesh = stored_mesh(&app);
    assert_eq!(
        cad_mesh_edit::classify(&cad_mesh_edit::weld(&mesh).unwrap()).class,
        cad_mesh_edit::MeshClass::ClosedManifold
    );
    assert!((signed_volume(&mesh) - 8.0).abs() < 1e-9);
}

#[test]
fn meshcap_on_a_closed_mesh_refuses_without_writing() {
    let (mut app, mut session, id) = app_with_mesh(cube_mesh(true));
    select(&mut session, vec![whole_ref(id)]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MeshCap),
        CommandPayload::None,
    )
    .expect_err("no holes");
    assert!(refusal(error).contains("mesh.no_holes"));
    assert_eq!(revision(&app), Revision(0));
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn erase_on_a_mesh_face_removes_only_that_face_and_undo_restores_it() {
    let (mut app, mut session, id) = app_with_mesh(cube_mesh(true));
    select(&mut session, vec![face_ref(id)]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::EraseEntities,
        CommandPayload::None,
    )
    .expect("ERASE on a mesh face");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mesh.erase_faces"));
    let mesh = stored_mesh(&app);
    assert_eq!(
        mesh.triangles.len(),
        10,
        "the top quad (2 triangles) is gone"
    );
    assert!(mesh
        .face_sources
        .iter()
        .all(|source| source.as_ref().is_none_or(|id| id.source_key != "top")));
    assert!(
        session.selection.is_empty(),
        "the erased face key must not stay selected"
    );
    assert!(app.can_undo(&DocumentId(1)));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO the face erase");
    assert_eq!(stored_mesh(&app).triangles.len(), 12);
    assert!(stored_mesh(&app)
        .face_sources
        .iter()
        .any(|source| source.as_ref().is_some_and(|id| id.source_key == "top")));
}

#[test]
fn erase_on_an_unknown_mesh_face_refuses_by_name_and_keeps_the_document() {
    let (mut app, mut session, id) = app_with_mesh(cube_mesh(true));
    let missing = SelectionRef {
        document: DocumentId(1),
        entity: id,
        instance: InstancePath::default(),
        sub_element: Some(SubElementId {
            source_key: "missing".into(),
            topology_revision: Revision(0),
        }),
    };
    select(&mut session, vec![missing]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::EraseEntities,
        CommandPayload::None,
    )
    .expect_err("no triangle carries the key");
    assert!(refusal(error).contains("mesh.erase_face_unknown"));
    assert_eq!(stored_mesh(&app).triangles.len(), 12);
    assert_eq!(revision(&app), Revision(0));
}

#[test]
fn erase_cannot_mix_a_mesh_face_with_a_whole_object() {
    let (mut app, mut session, id) = app_with_mesh(cube_mesh(true));
    select(&mut session, vec![face_ref(id), whole_ref(id)]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::EraseEntities,
        CommandPayload::None,
    )
    .expect_err("mixed kinds are ambiguous");
    assert!(refusal(error).contains("mesh.erase_mixed_selection"));
    assert_eq!(stored_mesh(&app).triangles.len(), 12);
    assert_eq!(revision(&app), Revision(0));
}

#[test]
fn erase_on_a_whole_mesh_row_still_deletes_the_row() {
    let (mut app, mut session, id) = app_with_mesh(cube_mesh(true));
    select(&mut session, vec![whole_ref(id)]);
    execute(
        &mut app,
        &mut session,
        CommandId::EraseEntities,
        CommandPayload::None,
    )
    .expect("ERASE on a whole mesh row");
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(id)
        .is_none());
}

fn coplanar_quads() -> cad_domain::Mesh {
    let src = |key: &str| {
        Some(SubElementId {
            source_key: key.into(),
            topology_revision: Revision(0),
        })
    };
    cad_domain::Mesh {
        vertices: vec![
            p3(0.0, 0.0, 0.0),
            p3(1.0, 0.0, 0.0),
            p3(2.0, 0.0, 0.0),
            p3(0.0, 1.0, 0.0),
            p3(1.0, 1.0, 0.0),
            p3(2.0, 1.0, 0.0),
        ],
        triangles: vec![[0, 1, 4], [0, 4, 3], [1, 2, 5], [1, 5, 4]],
        normals: Vec::new(),
        face_sources: vec![src("left"), src("left"), src("right"), src("right")],
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    }
}

fn edge_ref(id: EntityId, key: String) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: id,
        instance: InstancePath::default(),
        sub_element: Some(SubElementId {
            source_key: key,
            topology_revision: Revision(0),
        }),
    }
}

#[test]
fn erase_on_a_coplanar_mesh_edge_merges_the_two_faces_and_undo_restores_them() {
    let (mut app, mut session, id) = app_with_mesh(coplanar_quads());
    let shared = cad_domain::mesh_edge_key(p3(1.0, 0.0, 0.0), p3(1.0, 1.0, 0.0));
    select(&mut session, vec![edge_ref(id, shared)]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::EraseEntities,
        CommandPayload::None,
    )
    .expect("ERASE on a coplanar mesh edge");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mesh.erase_edge_merged"));
    let mesh = stored_mesh(&app);
    assert_eq!(mesh.triangles.len(), 4, "a merge keeps every triangle");
    assert!(mesh
        .face_sources
        .iter()
        .all(|source| source.as_ref().is_some_and(|id| id.source_key == "left")));
    assert!(session.selection.is_empty());

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO the edge merge");
    let restored = stored_mesh(&app);
    let keys: std::collections::BTreeSet<&str> = restored
        .face_sources
        .iter()
        .filter_map(|source| source.as_ref().map(|id| id.source_key.as_str()))
        .collect();
    assert_eq!(keys.len(), 2, "undo restores the two source faces");
}

#[test]
fn erase_on_a_boundary_mesh_edge_removes_its_face_and_undo_restores_it() {
    let (mut app, mut session, id) = app_with_mesh(coplanar_quads());
    let boundary = cad_domain::mesh_edge_key(p3(0.0, 0.0, 0.0), p3(0.0, 1.0, 0.0));
    select(&mut session, vec![edge_ref(id, boundary)]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::EraseEntities,
        CommandPayload::None,
    )
    .expect("ERASE on a boundary mesh edge");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mesh.erase_edge_face"));
    let mesh = stored_mesh(&app);
    assert_eq!(mesh.triangles.len(), 2);
    assert!(mesh
        .face_sources
        .iter()
        .all(|source| source.as_ref().is_some_and(|id| id.source_key == "right")));
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO the boundary edge erase");
    assert_eq!(stored_mesh(&app).triangles.len(), 4);
}

#[test]
fn a_line_drawn_across_a_concept_mesh_face_splits_it_and_the_crossed_edges_in_undo_steps() {
    let (mut app, mut session, id) = app_with_mesh_domain(
        cube_mesh(true),
        Some(cad_domain::ApplicationDomain::Concept),
    );
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CreateLine,
        CommandPayload::Points(vec![p3(1.0, 0.0, 2.0), p3(1.0, 2.0, 2.0)]),
    )
    .expect("LINE across the top face");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mesh.split_face"));
    let mesh = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(id)
        .and_then(|entity| match &entity.geometry {
            SemanticGeometry::Mesh(mesh) => Some(mesh.clone()),
            _ => None,
        })
        .expect("the mesh row");
    assert_eq!(mesh.triangles.len(), 16);
    let keys: std::collections::BTreeSet<&str> = mesh
        .face_sources
        .iter()
        .filter_map(|source| source.as_ref().map(|id| id.source_key.as_str()))
        .collect();
    assert_eq!(keys.len(), 2, "the drawn line created a second source face");

    // Undo 1: the face split goes away, the sticky boundary-edge split and the
    // drawn LINE stay.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo the face split");
    let after_face_undo = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(id)
        .and_then(|entity| match &entity.geometry {
            SemanticGeometry::Mesh(mesh) => Some(mesh.clone()),
            _ => None,
        })
        .expect("the mesh row");
    assert_eq!(after_face_undo.triangles.len(), 16);
    let retained_keys: std::collections::BTreeSet<&str> = after_face_undo
        .face_sources
        .iter()
        .filter_map(|source| source.as_ref().map(|id| id.source_key.as_str()))
        .collect();
    assert_eq!(retained_keys.len(), 1, "only the original top key remains");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entities()
            .count(),
        2,
        "the LINE row remains after undoing the face split"
    );

    // Undo 2: the sticky edge split goes away, the LINE stays.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo the sticky edge split");
    let restored = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(id)
        .and_then(|entity| match &entity.geometry {
            SemanticGeometry::Mesh(mesh) => Some(mesh.clone()),
            _ => None,
        })
        .expect("the mesh row");
    assert_eq!(restored.triangles.len(), 12);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entities()
            .count(),
        2
    );

    // Undo 3: the line itself goes away.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo the line");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entities()
            .count(),
        1
    );
}

#[test]
fn a_line_in_another_domain_does_not_split_a_mesh_face() {
    let (mut app, mut session, id) = app_with_mesh(cube_mesh(true));
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CreateLine,
        CommandPayload::Points(vec![p3(1.0, 0.0, 2.0), p3(1.0, 2.0, 2.0)]),
    )
    .expect("plain LINE");
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mesh.split_face"));
    let mesh = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(id)
        .and_then(|entity| match &entity.geometry {
            SemanticGeometry::Mesh(mesh) => Some(mesh.clone()),
            _ => None,
        })
        .expect("the mesh row");
    assert_eq!(mesh.triangles.len(), 12);
}

#[test]
fn a_line_that_misses_the_mesh_creates_only_the_line() {
    let (mut app, mut session, id) = app_with_mesh_domain(
        cube_mesh(true),
        Some(cad_domain::ApplicationDomain::Concept),
    );
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CreateLine,
        CommandPayload::Points(vec![p3(3.0, 0.0, 2.0), p3(3.0, 2.0, 2.0)]),
    )
    .expect("LINE outside the face");
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mesh.split_face"));
    let mesh = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(id)
        .and_then(|entity| match &entity.geometry {
            SemanticGeometry::Mesh(mesh) => Some(mesh.clone()),
            _ => None,
        })
        .expect("the mesh row");
    assert_eq!(mesh.triangles.len(), 12);
}

fn app_without_geometry(
    domain: Option<cad_domain::ApplicationDomain>,
) -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    {
        let document = app
            .workspace
            .documents
            .get_mut(&DocumentId(1))
            .expect("document");
        let mut drawing = document.drawing.as_ref().clone();
        drawing.set_application_domain(domain);
        document.drawing = std::sync::Arc::new(drawing);
        document.persistence.header.application_domain = domain;
    }
    (app, session)
}

fn draw_line(
    app: &mut Application,
    session: &mut SessionState,
    start: Point3,
    end: Point3,
) -> CommandOutcome {
    execute(
        app,
        session,
        CommandId::CreateLine,
        CommandPayload::Points(vec![start, end]),
    )
    .expect("LINE")
}

fn loop_face_mesh(app: &Application) -> Option<(EntityId, cad_domain::Mesh)> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Mesh(mesh) => Some((entity.id, mesh.clone())),
            _ => None,
        })
}

#[test]
fn three_concept_lines_closing_a_triangle_create_one_paintable_face() {
    let (mut app, mut session) = app_without_geometry(Some(cad_domain::ApplicationDomain::Concept));
    draw_line(&mut app, &mut session, p3(0.0, 0.0, 0.0), p3(2.0, 0.0, 0.0));
    draw_line(&mut app, &mut session, p3(2.0, 0.0, 0.0), p3(0.0, 2.0, 0.0));
    let closing = draw_line(&mut app, &mut session, p3(0.0, 2.0, 0.0), p3(0.0, 0.0, 0.0));
    assert!(closing
        .diagnostics
        .iter()
        .any(|row| row.code == "mesh.loop_face"));
    let (face_id, mesh) = loop_face_mesh(&app).expect("the loop face row");
    assert_eq!(mesh.triangles.len(), 1, "a triangle loop is one triangle");
    assert_eq!(mesh.vertices.len(), 3);
    let key = mesh.face_sources[0]
        .as_ref()
        .expect("the face carries a key")
        .source_key
        .clone();
    assert!(key.starts_with("loop:face:"), "{key}");

    // The face is selectable by its stable key and paintable as one face.
    session.selection = SelectionSet::from_refs(vec![SelectionRef {
        document: DocumentId(1),
        entity: face_id,
        instance: InstancePath::default(),
        sub_element: Some(SubElementId {
            source_key: key.clone(),
            topology_revision: Revision(0),
        }),
    }]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Paint),
        CommandPayload::PaintMaterial("Red".into()),
    )
    .expect("PAINT the loop face");
    let assignment = app.workspace.documents[&DocumentId(1)]
        .drawing
        .materials()
        .face_assignment(face_id, &key);
    assert!(assignment.is_some(), "the face key received the paint");
}

#[test]
fn four_concept_lines_form_a_square_face_with_two_triangles() {
    let (mut app, mut session) = app_without_geometry(Some(cad_domain::ApplicationDomain::Concept));
    draw_line(&mut app, &mut session, p3(0.0, 0.0, 0.0), p3(2.0, 0.0, 0.0));
    draw_line(&mut app, &mut session, p3(2.0, 0.0, 0.0), p3(2.0, 2.0, 0.0));
    draw_line(&mut app, &mut session, p3(2.0, 2.0, 0.0), p3(0.0, 2.0, 0.0));
    let closing = draw_line(&mut app, &mut session, p3(0.0, 2.0, 0.0), p3(0.0, 0.0, 0.0));
    assert!(closing
        .diagnostics
        .iter()
        .any(|row| row.code == "mesh.loop_face"));
    let (_, mesh) = loop_face_mesh(&app).expect("the square face");
    assert_eq!(mesh.triangles.len(), 2);
}

#[test]
fn a_closed_loop_outside_the_concept_domain_creates_no_face() {
    let (mut app, mut session) = app_without_geometry(None);
    draw_line(&mut app, &mut session, p3(0.0, 0.0, 0.0), p3(2.0, 0.0, 0.0));
    draw_line(&mut app, &mut session, p3(2.0, 0.0, 0.0), p3(0.0, 2.0, 0.0));
    draw_line(&mut app, &mut session, p3(0.0, 2.0, 0.0), p3(0.0, 0.0, 0.0));
    assert!(loop_face_mesh(&app).is_none());
}

#[test]
fn an_open_line_chain_does_not_create_a_face() {
    let (mut app, mut session) = app_without_geometry(Some(cad_domain::ApplicationDomain::Concept));
    draw_line(&mut app, &mut session, p3(0.0, 0.0, 0.0), p3(2.0, 0.0, 0.0));
    draw_line(&mut app, &mut session, p3(2.0, 0.0, 0.0), p3(0.0, 2.0, 0.0));
    assert!(loop_face_mesh(&app).is_none());
}

#[test]
fn a_duplicate_closing_line_does_not_stack_a_second_face() {
    let (mut app, mut session) = app_without_geometry(Some(cad_domain::ApplicationDomain::Concept));
    draw_line(&mut app, &mut session, p3(0.0, 0.0, 0.0), p3(2.0, 0.0, 0.0));
    draw_line(&mut app, &mut session, p3(2.0, 0.0, 0.0), p3(0.0, 2.0, 0.0));
    draw_line(&mut app, &mut session, p3(0.0, 2.0, 0.0), p3(0.0, 0.0, 0.0));
    // Draw the same closing edge again: the loop key already exists.
    draw_line(&mut app, &mut session, p3(0.0, 2.0, 0.0), p3(0.0, 0.0, 0.0));
    let faces: Vec<EntityId> = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| matches!(&entity.geometry, SemanticGeometry::Mesh(_)))
        .map(|entity| entity.id)
        .collect();
    assert_eq!(faces.len(), 1);
}

#[test]
fn a_concept_line_crossing_an_existing_line_splits_it_at_the_intersection() {
    let (mut app, mut session) = app_without_geometry(Some(cad_domain::ApplicationDomain::Concept));
    draw_line(&mut app, &mut session, p3(0.0, 0.0, 0.0), p3(2.0, 0.0, 0.0));
    let crossing = draw_line(
        &mut app,
        &mut session,
        p3(1.0, -1.0, 0.0),
        p3(1.0, 1.0, 0.0),
    );
    assert!(crossing
        .diagnostics
        .iter()
        .any(|row| row.code == "sticky.line_split"));
    let mut endpoints: Vec<(Point3, Point3)> = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => Some((*start, *end)),
            _ => None,
        })
        .collect();
    assert_eq!(endpoints.len(), 3, "the crossed line became two halves");
    let intersection = p3(1.0, 0.0, 0.0);
    let touching = endpoints
        .iter()
        .filter(|(start, end)| *start == intersection || *end == intersection)
        .count();
    assert_eq!(touching, 2, "both halves end at the intersection");
    endpoints.sort_by(|left, right| left.0.x.partial_cmp(&right.0.x).unwrap());
    assert_eq!(endpoints[0].1, intersection);
    assert_eq!(endpoints[2].0, intersection);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo the split");
    let lines: Vec<(Point3, Point3)> = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => Some((*start, *end)),
            _ => None,
        })
        .collect();
    assert_eq!(
        lines.len(),
        2,
        "the original line is restored, the new one stays"
    );
    assert!(lines
        .iter()
        .any(|(start, end)| *start == p3(0.0, 0.0, 0.0) && *end == p3(2.0, 0.0, 0.0)));
}

#[test]
fn a_concept_line_starting_on_an_existing_line_splits_it_at_the_t_junction() {
    let (mut app, mut session) = app_without_geometry(Some(cad_domain::ApplicationDomain::Concept));
    draw_line(&mut app, &mut session, p3(0.0, 0.0, 0.0), p3(2.0, 0.0, 0.0));
    let t = draw_line(&mut app, &mut session, p3(1.0, 0.0, 0.0), p3(1.0, 1.0, 0.0));
    assert!(t
        .diagnostics
        .iter()
        .any(|row| row.code == "sticky.line_split"));
    let lines: Vec<(Point3, Point3)> = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => Some((*start, *end)),
            _ => None,
        })
        .collect();
    assert_eq!(lines.len(), 3);
    assert!(lines
        .iter()
        .any(|(start, end)| *start == p3(1.0, 0.0, 0.0) && *end == p3(1.0, 1.0, 0.0)));
}

#[test]
fn a_concept_line_crossing_a_mesh_edge_splits_the_edge_and_keeps_the_mesh_closed() {
    let (mut app, mut session, id) = app_with_mesh_domain(
        cube_mesh(true),
        Some(cad_domain::ApplicationDomain::Concept),
    );
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CreateLine,
        CommandPayload::Points(vec![p3(1.0, -1.0, 2.0), p3(1.0, 1.0, 2.0)]),
    )
    .expect("LINE across the top-front edge");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mesh.edge_split"));
    let mesh = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(id)
        .and_then(|entity| match &entity.geometry {
            SemanticGeometry::Mesh(mesh) => Some(mesh.clone()),
            _ => None,
        })
        .expect("the mesh row");
    assert_eq!(mesh.vertices.len(), 9, "one intersection vertex");
    assert_eq!(
        mesh.triangles.len(),
        14,
        "the two adjacent triangles fanned"
    );
    assert_eq!(
        cad_mesh_edit::classify(&cad_mesh_edit::weld(&mesh).unwrap()).class,
        cad_mesh_edit::MeshClass::ClosedManifold
    );
    assert!((signed_volume(&mesh) - 8.0).abs() < 1e-9);
}

#[test]
fn a_concept_line_starting_on_an_existing_endpoint_does_not_split_it() {
    let (mut app, mut session) = app_without_geometry(Some(cad_domain::ApplicationDomain::Concept));
    draw_line(&mut app, &mut session, p3(0.0, 0.0, 0.0), p3(2.0, 0.0, 0.0));
    let meeting = draw_line(&mut app, &mut session, p3(2.0, 0.0, 0.0), p3(2.0, 1.0, 0.0));
    assert!(!meeting
        .diagnostics
        .iter()
        .any(|row| row.code == "sticky.line_split"));
    let lines = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }))
        .count();
    assert_eq!(lines, 2, "an endpoint meeting is not a split");
}
