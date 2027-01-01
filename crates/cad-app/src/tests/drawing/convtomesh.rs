//! `CONVTOMESH`: selected whole 3D bodies become triangle-mesh rows.
//!
//! The contracts cover the display-mesh path, the exact-B-rep tessellation
//! path, the one-transaction multi-body replacement with undo/redo, property
//! readability of the produced mesh, the already-mesh no-op, every named
//! refusal and the no-write guarantee of a refused command.

use super::solids::{p, unit_box, unsupported_surface_body};
use super::*;
use cad_db::{DrawingDatabase, DrawingDatabaseBuilder, EntityRenderAttributes, Layer, Layout};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, Completeness, DatabaseId, DocumentId, EntityColor,
    EntityId, EntityTransparency, InstancePath, LayerId, LayoutId, Mesh, ObjectId, Precision,
    Revision, SelectionRef, SemanticGeometry, SpaceId, SubElementId,
};

fn app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(3), "WALLS")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, session, _) = crate::tests::inquiry::app_from_builder(builder);
    (app, session)
}

fn drawing(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn revision(app: &Application) -> Revision {
    drawing(app).revision()
}

fn entity_count(app: &Application) -> usize {
    drawing(app).entities().count()
}

fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection.replace(ids.iter().map(|id| SelectionRef {
        document: DocumentId(1),
        entity: EntityId(*id),
        instance: InstancePath::default(),
        sub_element: None,
    }));
}

fn run(app: &mut Application, session: &mut SessionState) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::ConvertToMesh),
            CommandPayload::None,
        ),
    )
}

fn refusal(error: CadError) -> String {
    match error {
        CadError::InvalidInput(text) => text,
        other => panic!("expected InvalidInput refusal, got {other:?}"),
    }
}

fn body_entity(id: u128, layer: LayerId, order: i64, body: Body3d) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDb3dSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space: SpaceId::Model,
        geometry: SemanticGeometry::Body3d(Box::new(body)),
        draw_order: order,
    }
}

/// An exact unit-box body whose display cache is `mesh`.
fn box_body(mesh: Mesh) -> Body3d {
    Body3d {
        kind: BodyKind::Solid,
        exact: BodyExact::Exact(Box::new(unit_box())),
        display: BodyDisplay {
            mesh,
            edges: Vec::new(),
            tolerance: None,
            precision: Precision::Analytic,
            completeness: Completeness::Complete,
        },
    }
}

/// A valid 8-vertex / 12-triangle unit-cube triangle mesh with normals, one
/// colour per vertex and one display face source per triangle.
fn cube_mesh() -> Mesh {
    let vertices = vec![
        p(0.0, 0.0, 0.0),
        p(1.0, 0.0, 0.0),
        p(1.0, 1.0, 0.0),
        p(0.0, 1.0, 0.0),
        p(0.0, 0.0, 1.0),
        p(1.0, 0.0, 1.0),
        p(1.0, 1.0, 1.0),
        p(0.0, 1.0, 1.0),
    ];
    let triangles = vec![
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
    Mesh {
        vertices,
        triangles,
        normals: vec![p(0.0, 0.0, 1.0); 8],
        face_sources: vec![
            Some(SubElementId {
                source_key: "brep:face:0/0".into(),
                topology_revision: Revision(0),
            });
            12
        ],
        colors: vec![[10, 20, 30]; 8],
        ..Mesh::default()
    }
}

fn mesh_row(id: u128, mesh: Mesh, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbSubDMesh".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Mesh(mesh),
        draw_order: order,
    }
}

fn line_entity(id: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: p(0.0, 0.0, 0.0),
            end: p(1.0, 0.0, 0.0),
        },
        draw_order: 0,
    }
}

fn undo(app: &mut Application, session: &mut SessionState) {
    app.execute(session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
}

fn redo(app: &mut Application, session: &mut SessionState) {
    app.execute(session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo");
}

#[test]
fn convtomesh_replaces_an_exact_box_with_a_mesh_row_preserving_layer_and_display_state() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(3), "WALLS")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder
        .insert_entity(body_entity(10, LayerId(3), 7, box_body(cube_mesh())))
        .unwrap();
    builder
        .set_entity_render_attributes(
            EntityId(10),
            EntityRenderAttributes {
                color: EntityColor::Explicit([12, 34, 56]),
                transparency: EntityTransparency::Explicit(0.25),
                ..EntityRenderAttributes::default()
            },
        )
        .unwrap();
    let (mut app, mut session, _) = crate::tests::inquiry::app_from_builder(builder);
    let source_attributes = drawing(&app).entity_render_attributes(EntityId(10));
    select(&mut session, &[10]);
    let before = revision(&app);
    let outcome = run(&mut app, &mut session).expect("CONVTOMESH");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert!(
        drawing(&app).entity(EntityId(10)).is_none(),
        "the source body row is replaced, not kept beside the mesh"
    );
    let new_id = EntityId(outcome.objects[0].0);
    let mesh_entity = drawing(&app).entity(new_id).expect("the new mesh row");
    assert_eq!(mesh_entity.object.type_key, "AcDbSubDMesh");
    assert_eq!(mesh_entity.layer, LayerId(3));
    assert_eq!(mesh_entity.space, SpaceId::Model);
    assert_eq!(mesh_entity.draw_order, 7);
    let SemanticGeometry::Mesh(mesh) = &mesh_entity.geometry else {
        panic!("the replacement must be a SemanticGeometry::Mesh row");
    };
    assert_eq!(mesh.vertices.len(), 8);
    assert_eq!(mesh.triangles.len(), 12);
    assert_eq!(mesh.normals.len(), 8);
    assert_eq!(mesh.colors.len(), 8);
    assert!(
        mesh.face_sources.is_empty(),
        "body display face sources name faces of the deleted B-rep and are not carried"
    );
    assert_eq!(
        drawing(&app).entity_render_attributes(new_id),
        source_attributes,
        "colour/transparency and the other display attributes travel with the replacement"
    );
    // The conversion is one undo step; undo restores the body and its display
    // state, redo restores the mesh row.
    undo(&mut app, &mut session);
    let restored = drawing(&app)
        .entity(EntityId(10))
        .expect("undo restores the source body");
    let SemanticGeometry::Body3d(body) = &restored.geometry else {
        panic!("the restored row is the original body");
    };
    assert_eq!(body.kind, BodyKind::Solid);
    assert!(
        !drawing(&app)
            .entities()
            .any(|entity| entity.object.type_key == "AcDbSubDMesh"),
        "undo removes the produced mesh row"
    );
    assert_eq!(
        drawing(&app).entity_render_attributes(EntityId(10)),
        source_attributes,
        "undo restores the source display state with the row"
    );
    redo(&mut app, &mut session);
    assert!(drawing(&app).entity(EntityId(10)).is_none());
    let redone = drawing(&app)
        .entity(new_id)
        .expect("redo restores the mesh");
    assert!(matches!(&redone.geometry, SemanticGeometry::Mesh(_)));
    assert_eq!(
        drawing(&app).entity_render_attributes(new_id),
        source_attributes,
        "redo restores the mesh display state"
    );
    // The produced mesh is readable through the ordinary property projection.
    let properties = SelectionProperties::extract(
        drawing(&app),
        &SelectionSet::from_refs([SelectionRef {
            document: DocumentId(1),
            entity: new_id,
            instance: InstancePath::default(),
            sub_element: None,
        }]),
    );
    let row = |key: &str| {
        properties
            .rows
            .iter()
            .find(|row| row.key == key)
            .and_then(|row| row.value.clone())
    };
    assert_eq!(row("vertices").as_deref(), Some("8"));
    assert_eq!(row("triangles").as_deref(), Some("12"));
}

#[test]
fn convtomesh_reports_the_applied_diagnostic_and_drops_the_replaced_selection_refs() {
    let (mut app, mut session) =
        app_with(vec![body_entity(10, LayerId(0), 0, box_body(cube_mesh()))]);
    select(&mut session, &[10]);
    let outcome = run(&mut app, &mut session).expect("CONVTOMESH");
    let applied: Vec<_> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "convtomesh.applied")
        .collect();
    assert_eq!(applied.len(), 1);
    assert_eq!(applied[0].object, Some(outcome.objects[0]));
    assert!(
        applied[0].message.contains("8-vertex / 12-triangle"),
        "{}",
        applied[0].message
    );
    assert!(
        applied[0].message.contains("stored display mesh"),
        "{}",
        applied[0].message
    );
    assert!(
        applied[0].message.contains("not an exact B-Rep"),
        "{}",
        applied[0].message
    );
    assert!(
        session.selection.refs().is_empty(),
        "the deleted source ref is dropped instead of being retargeted onto the fresh id"
    );
}

#[test]
fn convtomesh_tessellates_an_exact_box_that_has_no_display_mesh() {
    let (mut app, mut session) = app_with(vec![body_entity(
        10,
        LayerId(0),
        0,
        box_body(Mesh::default()),
    )]);
    select(&mut session, &[10]);
    let outcome = run(&mut app, &mut session).expect("CONVTOMESH");
    assert_eq!(outcome.objects.len(), 1);
    let new_id = EntityId(outcome.objects[0].0);
    let SemanticGeometry::Mesh(mesh) = &drawing(&app).entity(new_id).unwrap().geometry else {
        panic!("the replacement is a mesh");
    };
    // Six planar quads, each four vertices / two triangles, from the shared
    // neutral tessellator.
    assert_eq!(mesh.vertices.len(), 24);
    assert_eq!(mesh.triangles.len(), 12);
    assert!(mesh.face_sources.is_empty());
    assert!(mesh.vertices.iter().all(|v| {
        v.x >= 0.0 && v.x <= 1.0 && v.y >= 0.0 && v.y <= 1.0 && v.z >= 0.0 && v.z <= 1.0
    }));
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "convtomesh.applied")
        .expect("applied diagnostic");
    assert!(
        diagnostic.message.contains("exact B-rep tessellation"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("24-vertex / 12-triangle"),
        "{}",
        diagnostic.message
    );
}

#[test]
fn convtomesh_converts_multiple_bodies_in_one_transaction_and_one_undo_step() {
    let (mut app, mut session) = app_with(vec![
        body_entity(10, LayerId(3), 5, box_body(cube_mesh())),
        body_entity(11, LayerId(0), 9, box_body(Mesh::default())),
        // A repeated selection ref is one object, not a second conversion.
        body_entity(12, LayerId(0), 11, box_body(cube_mesh())),
    ]);
    select(&mut session, &[10, 11, 10, 12]);
    let before = revision(&app);
    let outcome = run(&mut app, &mut session).expect("CONVTOMESH");
    assert_eq!(outcome.objects.len(), 3);
    assert_eq!(revision(&app), Revision(before.0 + 1), "one transaction");
    for id in [10u128, 11, 12] {
        assert!(
            drawing(&app).entity(EntityId(id)).is_none(),
            "source {id} is replaced"
        );
    }
    let meshes: Vec<_> = drawing(&app)
        .entities()
        .filter(|entity| entity.object.type_key == "AcDbSubDMesh")
        .collect();
    assert_eq!(meshes.len(), 3);
    assert!(meshes
        .iter()
        .all(|entity| matches!(&entity.geometry, SemanticGeometry::Mesh(_))));
    undo(&mut app, &mut session);
    for id in [10u128, 11, 12] {
        assert!(
            drawing(&app).entity(EntityId(id)).is_some(),
            "one undo restores source {id}"
        );
    }
    assert!(
        !drawing(&app)
            .entities()
            .any(|entity| entity.object.type_key == "AcDbSubDMesh"),
        "one undo removes every produced mesh"
    );
    redo(&mut app, &mut session);
    assert_eq!(
        drawing(&app)
            .entities()
            .filter(|entity| entity.object.type_key == "AcDbSubDMesh")
            .count(),
        3,
        "one redo restores every produced mesh"
    );
}

#[test]
fn convtomesh_is_a_no_op_for_mesh_only_selections_and_skips_meshes_in_a_mixed_selection() {
    let mesh_only = cube_mesh();
    let (mut app, mut session) = app_with(vec![
        mesh_row(20, mesh_only.clone(), 3),
        body_entity(21, LayerId(0), 4, box_body(cube_mesh())),
    ]);
    // Pure mesh selection: honest no-op, no write, no undo, diagnostic only.
    select(&mut session, &[20]);
    let before = revision(&app);
    let count = entity_count(&app);
    let outcome = run(&mut app, &mut session).expect("no-op CONVTOMESH");
    assert!(outcome.objects.is_empty());
    assert!(outcome.changes.is_none());
    assert_eq!(
        revision(&app),
        before,
        "a mesh-only selection writes nothing"
    );
    assert_eq!(entity_count(&app), count);
    assert!(
        !app.can_undo(&DocumentId(1)),
        "a no-op records no undo step"
    );
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "convtomesh.already_mesh");
    let SemanticGeometry::Mesh(stored) = &drawing(&app).entity(EntityId(20)).unwrap().geometry
    else {
        panic!("the mesh row is untouched");
    };
    assert_eq!(stored.vertices, mesh_only.vertices);
    assert_eq!(stored.triangles, mesh_only.triangles);
    assert!(
        session
            .selection
            .refs()
            .iter()
            .any(|r| r.entity == EntityId(20)),
        "the already-mesh ref stays selected"
    );
    // Mixed selection: the body is converted, the existing mesh is skipped.
    select(&mut session, &[20, 21]);
    let before = revision(&app);
    let outcome = run(&mut app, &mut session).expect("mixed CONVTOMESH");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    let codes: Vec<&str> = outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert!(codes.contains(&"convtomesh.applied"), "{codes:?}");
    assert!(codes.contains(&"convtomesh.already_mesh"), "{codes:?}");
    assert!(
        drawing(&app).entity(EntityId(20)).is_some(),
        "the mesh row is left untouched"
    );
    assert!(
        drawing(&app).entity(EntityId(21)).is_none(),
        "the body row is replaced"
    );
    assert_eq!(
        drawing(&app)
            .entities()
            .filter(|entity| entity.object.type_key == "AcDbSubDMesh")
            .count(),
        2
    );
}

#[test]
fn convtomesh_refuses_untessellatable_and_unavailable_bodies_with_zero_writes() {
    // No exact geometry and no display triangles: no honest mesh exists.
    let (mut app, mut session) = app_with(vec![body_entity(
        10,
        LayerId(0),
        0,
        Body3d {
            kind: BodyKind::Unknown,
            exact: BodyExact::Unavailable {
                reason: "fixture: unparsed payload".into(),
            },
            display: BodyDisplay {
                mesh: Mesh::default(),
                edges: vec![vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0)]],
                tolerance: None,
                precision: Precision::Unknown,
                completeness: Completeness::Partial(vec!["fixture".into()]),
            },
        },
    )]);
    select(&mut session, &[10]);
    let before = revision(&app);
    let count = entity_count(&app);
    let text = refusal(run(&mut app, &mut session).unwrap_err());
    assert!(text.starts_with("convtomesh.no_tessellation"), "{text}");
    assert_eq!(revision(&app), before);
    assert_eq!(entity_count(&app), count);
    assert!(!app.can_undo(&DocumentId(1)));

    // An exact B-rep the neutral tessellator cannot evaluate is refused too,
    // and no partial mesh is fabricated.
    let (mut app, mut session) = app_with(vec![body_entity(
        10,
        LayerId(0),
        0,
        Body3d {
            kind: BodyKind::Sheet,
            exact: BodyExact::Exact(Box::new(unsupported_surface_body())),
            display: BodyDisplay {
                mesh: Mesh::default(),
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Analytic,
                completeness: Completeness::Complete,
            },
        },
    )]);
    select(&mut session, &[10]);
    let before = revision(&app);
    let text = refusal(run(&mut app, &mut session).unwrap_err());
    assert!(text.starts_with("convtomesh.no_tessellation"), "{text}");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(drawing(&app).entity(EntityId(10)).is_some());
}

#[test]
fn convtomesh_refuses_a_wire_body_by_name() {
    let (mut app, mut session) = app_with(vec![body_entity(
        10,
        LayerId(0),
        0,
        Body3d {
            kind: BodyKind::Wire,
            exact: BodyExact::Unavailable {
                reason: "fixture: wire".into(),
            },
            display: BodyDisplay {
                mesh: Mesh::default(),
                edges: vec![vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0)]],
                tolerance: None,
                precision: Precision::Analytic,
                completeness: Completeness::Complete,
            },
        },
    )]);
    select(&mut session, &[10]);
    let before = revision(&app);
    let text = refusal(run(&mut app, &mut session).unwrap_err());
    assert!(text.starts_with("convtomesh.wire_body"), "{text}");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(drawing(&app).entity(EntityId(10)).is_some());
}

#[test]
fn convtomesh_budget_refusal_writes_nothing_and_never_truncates() {
    // A structurally valid mesh with one triangle over the command's triangle
    // budget: the whole selection (including a second, small body) must be
    // refused with zero writes.
    let over = crate::app_convtomesh::MAX_CONVTOMESH_TRIANGLES + 1;
    let huge = Mesh {
        vertices: vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0)],
        triangles: vec![[0, 1, 2]; over],
        ..Mesh::default()
    };
    let (mut app, mut session) = app_with(vec![
        body_entity(
            10,
            LayerId(0),
            0,
            Body3d {
                kind: BodyKind::Sheet,
                exact: BodyExact::Unavailable {
                    reason: "fixture: display-only sheet".into(),
                },
                display: BodyDisplay {
                    mesh: huge.clone(),
                    edges: Vec::new(),
                    tolerance: None,
                    precision: Precision::Analytic,
                    completeness: Completeness::Complete,
                },
            },
        ),
        body_entity(11, LayerId(0), 1, box_body(cube_mesh())),
    ]);
    select(&mut session, &[10, 11]);
    let before = revision(&app);
    let count = entity_count(&app);
    let text = refusal(run(&mut app, &mut session).unwrap_err());
    assert!(text.starts_with("convtomesh.budget"), "{text}");
    assert!(text.contains("200000"), "{text}");
    assert!(text.contains("nothing was written"), "{text}");
    assert_eq!(revision(&app), before);
    assert_eq!(entity_count(&app), count);
    assert!(!app.can_undo(&DocumentId(1)));
    let SemanticGeometry::Body3d(body) = &drawing(&app).entity(EntityId(10)).unwrap().geometry
    else {
        panic!("source row untouched");
    };
    assert_eq!(
        body.display.mesh.triangles.len(),
        over,
        "the over-budget mesh is refused, never truncated"
    );
    assert!(drawing(&app).entity(EntityId(11)).is_some());
    assert!(
        !drawing(&app)
            .entities()
            .any(|entity| entity.object.type_key == "AcDbSubDMesh"),
        "no mesh row was produced"
    );
}

fn assert_refusal_without_write(app: &mut Application, session: &mut SessionState, code: &str) {
    let before = revision(app);
    let count = entity_count(app);
    let text = refusal(run(app, session).unwrap_err());
    assert!(text.starts_with(&format!("{code}: ")), "{code}: {text}");
    assert_eq!(revision(app), before, "{code} must not write");
    assert_eq!(entity_count(app), count, "{code} must not add/remove rows");
    assert!(!app.can_undo(&DocumentId(1)), "{code} must not record undo");
}

#[test]
fn convtomesh_refuses_bad_selection_forms_with_zero_writes() {
    // Empty selection.
    let (mut app, mut session) =
        app_with(vec![body_entity(10, LayerId(0), 0, box_body(cube_mesh()))]);
    session.selection.clear();
    assert_refusal_without_write(&mut app, &mut session, "convtomesh.selection_empty");

    // A non-body, non-mesh row.
    let (mut app, mut session) = app_with(vec![
        body_entity(10, LayerId(0), 0, box_body(cube_mesh())),
        line_entity(11),
    ]);
    select(&mut session, &[11]);
    assert_refusal_without_write(&mut app, &mut session, "convtomesh.not_body");

    // Mixed selection with a non-body row: the whole command is refused.
    select(&mut session, &[10, 11]);
    assert_refusal_without_write(&mut app, &mut session, "convtomesh.not_body");

    // Foreign document.
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(2),
        entity: EntityId(10),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    assert_refusal_without_write(&mut app, &mut session, "convtomesh.foreign_document");

    // Block member (instance path).
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(10),
        instance: InstancePath(vec![EntityId(99)]),
        sub_element: None,
    }]);
    assert_refusal_without_write(&mut app, &mut session, "convtomesh.not_addressable");

    // Face/edge sub-element.
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(10),
        instance: InstancePath::default(),
        sub_element: Some(SubElementId {
            source_key: "brep:face:0/0".into(),
            topology_revision: Revision(0),
        }),
    }]);
    assert_refusal_without_write(&mut app, &mut session, "convtomesh.not_addressable");

    // Missing entity.
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(999),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    assert_refusal_without_write(&mut app, &mut session, "convtomesh.missing");
}

#[test]
fn convtomesh_refuses_a_paper_space_body_with_zero_writes() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LayoutId(0),
            name: "Layout1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    let mut entity = body_entity(10, LayerId(0), 0, box_body(cube_mesh()));
    entity.space = SpaceId::Paper(LayoutId(0));
    builder.insert_entity(entity).unwrap();
    let (mut app, mut session, _) = crate::tests::inquiry::app_from_builder(builder);
    select(&mut session, &[10]);
    assert_refusal_without_write(&mut app, &mut session, "convtomesh.not_model_space");
}

#[test]
fn convtomesh_is_work_only_and_viewer_refuses_it() {
    let (mut app, mut session) =
        app_with(vec![body_entity(10, LayerId(0), 0, box_body(cube_mesh()))]);
    assert!(
        ExtendedCommandId::ConvertToMesh.requires_work_mode(),
        "CONVTOMESH replaces entity rows, so it is a drawing write"
    );
    session
        .switch_mode(AppMode::Viewer)
        .expect("Viewer is legal");
    select(&mut session, &[10]);
    let before = revision(&app);
    let error = run(&mut app, &mut session).unwrap_err();
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(drawing(&app).entity(EntityId(10)).is_some());
}
