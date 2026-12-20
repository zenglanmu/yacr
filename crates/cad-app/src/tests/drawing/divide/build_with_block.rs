#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn build_with_block(
    entities: Vec<DbEntity>,
    block_name: &str,
    base: Point3,
) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(7), "WALLS")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    b.insert_block(cad_db::BlockDefinition {
        id: cad_domain::BlockId(0),
        entities: Vec::new(),
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(cad_domain::BlockId(0), block_name, base)
        .unwrap();
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([53u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    (app, SessionState::new(DocumentId(1), AppMode::Work))
}
#[test]
pub(crate) fn the_block_option_inserts_one_independent_insert_per_division_point() {
    let source = curve_entity(
        1,
        LayerId(0),
        line_geometry(0.0, 0.0, 9.0, 0.0),
        "AcDbLine",
        0,
    );
    let (mut app, mut session) = build_with_block(vec![source], "MARK", point(0.0, 0.0));
    set_segments(&mut session, 3.0);
    session.active_layer = LayerId(7);
    session.selection.replace([ref_of(1)]);
    let before_revision = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Divide,
        CommandPayload::InsertBlock {
            insertion: point(0.0, 0.0),
            name: "MARK".into(),
            scale: [1.0, 1.0, 1.0],
            rotation_deg: 0.0,
        },
    )
    .expect("the block option divides");
    assert_eq!(outcome.objects.len(), 2, "two division inserts");
    assert_eq!(outcome.diagnostics[0].code, "drawing.divide");
    assert!(outcome.diagnostics[0].message.contains("INSERT"));

    let inserts: Vec<DbEntity> = app.workspace.documents[&DocumentId(1)]
        .drawing
        .model_space()
        .iter()
        .filter(|entity| matches!(&entity.geometry, SemanticGeometry::Insert { .. }))
        .map(|entity| DbEntity::clone(entity))
        .collect();
    assert_eq!(inserts.len(), 2);
    for (index, expected) in [point(3.0, 0.0), point(6.0, 0.0)].into_iter().enumerate() {
        let SemanticGeometry::Insert {
            block, transform, ..
        } = &inserts[index].geometry
        else {
            panic!("expected an INSERT");
        };
        assert_eq!(*block, cad_domain::BlockId(0));
        assert!(
            near_point(transform.apply_point(point(0.0, 0.0)), expected),
            "insert {index} lands at {:?}, expected {expected:?}",
            transform.apply_point(point(0.0, 0.0))
        );
        // Uniform scale 1 and rotation 0 leave a direction untouched.
        assert!(near_point(
            transform.apply_vector(point(1.0, 0.0)),
            point(1.0, 0.0)
        ));
        assert_eq!(inserts[index].layer, LayerId(7), "active layer");
        assert_eq!(inserts[index].object.type_key, "AcDbBlockReference");
    }
    assert_eq!(entity_count(&app), 3, "source + two INSERTs");
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert!(matches!(
        entity(&app, 1).geometry,
        SemanticGeometry::Line { .. }
    ));
}
#[test]
pub(crate) fn the_block_option_refuses_an_invalid_or_unknown_name_without_writing() {
    let source = curve_entity(
        1,
        LayerId(0),
        line_geometry(0.0, 0.0, 9.0, 0.0),
        "AcDbLine",
        0,
    );
    let (mut app, mut session) = build_with_block(vec![source], "MARK", point(0.0, 0.0));
    set_segments(&mut session, 3.0);
    session.selection.replace([ref_of(1)]);
    for (label, name, expected) in [
        ("unknown block", "NOPE", "divide.unknown_block"),
        ("empty name", "   ", "divide.invalid_name"),
        ("multi-line name", "A\nB", "divide.invalid_name"),
    ] {
        let before = revision(&app);
        let count = entity_count(&app);
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Divide,
            CommandPayload::InsertBlock {
                insertion: point(0.0, 0.0),
                name: name.into(),
                scale: [1.0, 1.0, 1.0],
                rotation_deg: 0.0,
            },
        )
        .expect_err(label);
        assert_invalid(error, expected);
        assert_eq!(revision(&app), before, "{label}: no revision bump");
        assert_eq!(entity_count(&app), count, "{label}: nothing written");
        assert_eq!(undo_depth(&app), 0, "{label}: no transaction");
    }
}
