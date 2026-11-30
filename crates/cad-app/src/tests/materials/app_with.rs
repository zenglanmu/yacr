#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn app_with(
    entities: Vec<DbEntity>,
    block: Option<BlockDefinition>,
) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    if let Some(block) = block {
        builder.insert_block(block).unwrap();
    }
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, session, _) = crate::tests::inquiry::app_from_builder(builder);
    (app, session)
}
/// A document that also carries the named base-colour textures in its library.
pub(crate) fn app_with_textures(
    entities: Vec<DbEntity>,
    keys: &[&str],
) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for key in keys {
        builder
            .insert_texture(*key, std::sync::Arc::from(vec![0x89u8, 0x50, 0x4e, 0x47]))
            .expect("fixture texture");
    }
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, session, _) = crate::tests::inquiry::app_from_builder(builder);
    (app, session)
}
pub(crate) fn ent(id: u128, geometry: SemanticGeometry, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbEntity".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry,
        draw_order: order,
    }
}
pub(crate) fn ref_of(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}
pub(crate) fn select(app: &mut Application, session: &mut SessionState, entities: &[u128]) {
    app.execute(
        session,
        command(
            CommandId::Select,
            CommandPayload::Selection(entities.iter().map(|id| ref_of(*id)).collect()),
        ),
    )
    .expect("selection");
}
pub(crate) fn paint(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::Paint),
            CommandPayload::PaintMaterial(name.into()),
        ),
    )
}
pub(crate) fn list(app: &mut Application, session: &mut SessionState) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::Materials),
            CommandPayload::None,
        ),
    )
}
pub(crate) fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}
pub(crate) fn materials(app: &Application) -> cad_domain::material::MaterialDocument {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .materials()
        .clone()
}
pub(crate) fn refusal_text(error: CadError) -> String {
    match error {
        CadError::InvalidInput(text) | CadError::Unsupported(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    }
}
pub(crate) fn line(id: u128) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Line {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 2.0,
                y: 0.0,
                z: 0.0,
            },
        },
        id as i64,
    )
}
#[test]
pub(crate) fn painting_a_builtin_creates_the_row_and_assigns_the_selection() {
    let (mut app, mut session) = app_with(vec![line(7)], None);
    select(&mut app, &mut session, &[7]);
    let before = revision(&app);
    let outcome = paint(&mut app, &mut session, "Red").expect("paint");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1, "one undo step");
    let document = materials(&app);
    let row = document.resolve("Red").expect("the built-in was copied in");
    assert_eq!(row.color, [178, 34, 34]);
    assert_eq!(row.transparency, 0.0);
    assert_eq!(
        document
            .assignment(EntityId(7))
            .map(|row| row.name.as_str()),
        Some("Red")
    );
    // The entity row itself is untouched (no geometry write).
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(7))
        .is_some());
    let applied = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "paint.applied")
        .expect("the success is named");
    assert!(applied.message.contains("Red"), "{}", applied.message);
    assert!(applied.message.contains("#b22222"), "{}", applied.message);
}
#[test]
pub(crate) fn undo_and_redo_round_trip_the_material_document() {
    let (mut app, mut session) = app_with(vec![line(7)], None);
    select(&mut app, &mut session, &[7]);
    paint(&mut app, &mut session, "Glass").expect("paint");
    assert_eq!(materials(&app).len(), 1);
    let painted = materials(&app);

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert!(
        materials(&app).is_empty(),
        "undo removes the material table row"
    );
    assert!(app.can_redo(&DocumentId(1)));

    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo");
    let redone = materials(&app);
    assert_eq!(redone, painted);
    assert!(redone.resolve("Glass").is_some());
    assert!(redone.assignment(EntityId(7)).is_some());
}
#[test]
pub(crate) fn painting_the_same_material_twice_is_refused_as_no_change() {
    let (mut app, mut session) = app_with(vec![line(7)], None);
    select(&mut app, &mut session, &[7]);
    paint(&mut app, &mut session, "Blue").expect("the first paint");
    let before = revision(&app);
    let depth = app.history[&DocumentId(1)].undo_depth();
    let text = refusal_text(paint(&mut app, &mut session, "blue").unwrap_err());
    assert!(text.starts_with("paint.no_change:"), "{text}");
    assert_eq!(revision(&app), before, "nothing is written");
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), depth);
}
#[test]
pub(crate) fn an_unknown_material_name_is_refused_by_name() {
    let (mut app, mut session) = app_with(vec![line(7)], None);
    select(&mut app, &mut session, &[7]);
    let before = revision(&app);
    let text = refusal_text(paint(&mut app, &mut session, "Chartreuse").unwrap_err());
    assert!(text.starts_with("paint.unknown_material:"), "{text}");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn an_empty_selection_is_refused_and_a_face_on_a_line_is_not_paintable() {
    let (mut app, mut session) = app_with(vec![line(7)], None);
    let text = refusal_text(paint(&mut app, &mut session, "Red").unwrap_err());
    assert!(text.starts_with("paint.selection_required:"), "{text}");

    session.selection.replace([SelectionRef {
        sub_element: Some(SubElementId {
            source_key: "face-0".into(),
            topology_revision: Revision(0),
        }),
        ..ref_of(7)
    }]);
    let text = refusal_text(paint(&mut app, &mut session, "Red").unwrap_err());
    assert!(text.starts_with("paint.face_not_paintable:"), "{text}");
}
#[test]
pub(crate) fn a_block_reference_is_refused_instead_of_painting_nothing() {
    let block = BlockDefinition {
        id: BlockId(1),
        entities: Vec::new(),
        dynamic_visibility: None,
    };
    let insert = ent(
        9,
        SemanticGeometry::Insert {
            block: BlockId(1),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
        9,
    );
    let (mut app, mut session) = app_with(vec![insert], Some(block));
    select(&mut app, &mut session, &[9]);
    let text = refusal_text(paint(&mut app, &mut session, "Red").unwrap_err());
    assert!(text.starts_with("paint.insert_not_paintable:"), "{text}");
}
#[test]
pub(crate) fn materials_reports_the_document_and_the_palette_without_writing() {
    let (mut app, mut session) = app_with(vec![line(7)], None);
    select(&mut app, &mut session, &[7]);
    paint(&mut app, &mut session, "Wood").expect("paint");
    let before = revision(&app);
    let depth = app.history[&DocumentId(1)].undo_depth();
    let outcome = list(&mut app, &mut session).expect("the report runs");
    assert_eq!(revision(&app), before, "the report never writes");
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), depth);
    let report = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "materials.listed")
        .expect("the report is named");
    assert!(report.message.contains("Wood"), "{}", report.message);
    assert!(report.message.contains("Glass"), "{}", report.message);
}
#[test]
pub(crate) fn a_document_material_wins_over_a_builtin_of_the_same_name() {
    // Build a document whose `Red` row is a different colour: paint must use the
    // document row, not the built-in.
    let (mut app, mut session) = app_with(vec![line(7)], None);
    {
        let mut materials = cad_domain::material::MaterialDocument::new();
        materials.ensure("Red", [1, 2, 3], 0.0).unwrap();
        let document = app.workspace.documents.get_mut(&DocumentId(1)).unwrap();
        std::sync::Arc::make_mut(&mut document.drawing)
            .apply_material_document(materials, TransactionId(99), "fixture")
            .unwrap();
    }
    select(&mut app, &mut session, &[7]);
    paint(&mut app, &mut session, "red").expect("paint");
    let document = materials(&app);
    let row = document.resolve("Red").expect("the document row");
    assert_eq!(row.color, [1, 2, 3], "the document row wins");
}
pub(crate) fn face(key: &str) -> SubElementId {
    SubElementId {
        source_key: key.into(),
        topology_revision: Revision(0),
    }
}
pub(crate) fn two_face_mesh(id: u128) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Mesh(cad_domain::Mesh {
            vertices: vec![
                point(0.0, 0.0),
                point(1.0, 0.0),
                point(0.0, 1.0),
                point(1.0, 1.0),
            ],
            triangles: vec![[0, 1, 2], [1, 3, 2]],
            normals: Vec::new(),
            face_sources: vec![Some(face("face-a")), Some(face("face-b"))],
            colors: Vec::new(),
            uvs: Vec::new(),
            texture: None,
            pbr: None,
        }),
        id as i64,
    )
}
pub(crate) fn select_face(session: &mut SessionState, entity: u128, key: &str) {
    session.selection = SelectionSet::from_refs([SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: Some(face(key)),
    }]);
}
#[test]
pub(crate) fn painting_a_mesh_face_assigns_only_that_face() {
    let (mut app, mut session) = app_with(vec![two_face_mesh(7)], None);
    select_face(&mut session, 7, "face-b");
    let before = revision(&app);
    let outcome = paint(&mut app, &mut session, "Red").expect("paint the face");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    let painted = materials(&app);
    assert!(
        painted.assignment(EntityId(7)).is_none(),
        "the whole entity is not painted"
    );
    let face_material = painted
        .face_assignment(EntityId(7), "face-b")
        .expect("the face is painted");
    assert_eq!(face_material.name, "Red");
    assert!(
        painted.face_assignment(EntityId(7), "face-a").is_none(),
        "the sibling face is untouched"
    );
    let applied = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "paint.applied")
        .expect("the success is named");
    assert!(applied.message.contains("1 face(s)"), "{}", applied.message);

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert!(materials(&app).is_empty(), "undo removes the face paint");
}
#[test]
pub(crate) fn painting_a_face_the_mesh_does_not_have_is_named_and_writes_nothing() {
    let (mut app, mut session) = app_with(vec![two_face_mesh(7)], None);
    select_face(&mut session, 7, "face-gone");
    let before = revision(&app);
    let text = refusal_text(paint(&mut app, &mut session, "Red").expect_err("unknown face"));
    assert!(text.starts_with("paint.face_unknown:"), "{text}");
    assert_eq!(revision(&app), before, "nothing was written");
    assert!(materials(&app).is_empty());
}
#[test]
pub(crate) fn a_whole_mesh_and_a_face_of_the_same_mesh_is_refused_as_ambiguous() {
    let (mut app, mut session) = app_with(vec![two_face_mesh(7)], None);
    session.selection = SelectionSet::from_refs([
        SelectionRef {
            document: DocumentId(1),
            entity: EntityId(7),
            instance: InstancePath::default(),
            sub_element: None,
        },
        SelectionRef {
            document: DocumentId(1),
            entity: EntityId(7),
            instance: InstancePath::default(),
            sub_element: Some(face("face-b")),
        },
    ]);
    let text = refusal_text(paint(&mut app, &mut session, "Red").expect_err("ambiguous selection"));
    assert!(text.starts_with("paint.mixed_targets:"), "{text}");
    assert!(materials(&app).is_empty());
}
#[test]
pub(crate) fn painting_a_face_on_a_line_is_refused_by_name() {
    let (mut app, mut session) = app_with(vec![line(7)], None);
    select_face(&mut session, 7, "face-a");
    let text = refusal_text(paint(&mut app, &mut session, "Red").expect_err("not a mesh"));
    assert!(text.starts_with("paint.face_not_paintable:"), "{text}");
    assert!(materials(&app).is_empty());
}
#[test]
pub(crate) fn the_materials_report_counts_entity_and_face_paints() {
    let (mut app, mut session) = app_with(vec![two_face_mesh(7), line(8)], None);
    select(&mut app, &mut session, &[8]);
    paint(&mut app, &mut session, "Blue").expect("entity paint");
    select_face(&mut session, 7, "face-a");
    paint(&mut app, &mut session, "Red").expect("face paint");
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::Materials),
                CommandPayload::None,
            ),
        )
        .expect("report");
    let report = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "materials.listed")
        .expect("the report is named");
    assert!(report.message.contains("1 face(s)"), "{}", report.message);
}
pub(crate) fn edit_material(
    app: &mut Application,
    session: &mut SessionState,
    edit: MaterialCommand,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(CommandId::Material, CommandPayload::Material(edit)),
    )
}
