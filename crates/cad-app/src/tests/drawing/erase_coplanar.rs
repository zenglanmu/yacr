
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
