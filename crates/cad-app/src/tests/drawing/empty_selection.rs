
#[test]
fn empty_selection_checks_all_top_level_model_bodies() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(1),
            name: "HIDDEN".into(),
            visible: false,
        })
        .unwrap();
    // Insert out of id order: auto-collection must report ascending entity ids.
    builder
        .insert_layout(cad_db::Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    for entity in [
        on_layer(exact_body(30, p3(12.0, 0.0, 0.0), p3(22.0, 10.0, 10.0)), 1),
        exact_body(10, p3(0.0, 0.0, 0.0), p3(10.0, 10.0, 10.0)),
        exact_body(20, p3(5.0, 0.0, 0.0), p3(15.0, 10.0, 10.0)),
        in_space(cube(40, 100.0, 110.0), SpaceId::Paper(LayoutId(1))),
        ent(
            50,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(1.0, 0.0, 0.0),
            },
            50,
        ),
        ent(
            60,
            SemanticGeometry::Circle {
                center: p3(0.0, 0.0, 0.0),
                normal: p3(0.0, 0.0, 1.0),
                radius: 5.0,
            },
            60,
        ),
    ] {
        builder.insert_entity(entity).unwrap();
    }
    let (mut app, mut session, _) = app_from_builder(builder);
    let calls = with_modeler(&mut app, Answer::Overlap);

    select(&mut session, &[]);
    let revision_before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let undo_before = app.can_undo(&DocumentId(1));
    let entity_count = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .count();
    let auto = run(
        &mut app,
        &mut session,
        CommandPayload::InterferenceCheck {
            ignore_hidden: false,
        },
    )
    .expect("an empty selection auto-checks the model bodies");

    assert!(auto.changes.is_none(), "the check writes nothing");
    assert!(auto.measurement.is_none());
    assert!(auto.point_report.is_none());
    assert_eq!(
        auto.objects,
        vec![ObjectId(10), ObjectId(20), ObjectId(30)],
        "auto-collected rows are the model-space bodies in ascending entity id \
         order; the hidden layer is kept, the Paper mesh and LINE/CIRCLE stay out"
    );
    assert_eq!(undo_before, app.can_undo(&DocumentId(1)), "no undo entry");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        revision_before,
        "the revision does not move"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entities()
            .count(),
        entity_count,
        "no temporary entity is inserted"
    );
    let codes: Vec<&str> = auto
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert_eq!(
        codes,
        vec![
            "interference.bounds",
            "interference.bounds",
            "interference.bounds",
            "interference.volume",
            "interference.none",
            "interference.volume",
        ],
        "bounds for all auto-collected rows, then pairs (10,20), (10,30), (20,30)"
    );
    assert_eq!(
        calls.lock().expect("call log").clone(),
        vec![
            Call::Boolean(BooleanOp::Intersect),
            Call::Mass { density: 1.0 },
            Call::Boolean(BooleanOp::Intersect),
            Call::Mass { density: 1.0 },
        ],
        "one intersect and one integration per overlapping pair"
    );

    // The explicit selection of the same three rows produces the same report;
    // only an explicit selection keeps pick order.
    select(&mut session, &[10, 20, 30]);
    let explicit = run(
        &mut app,
        &mut session,
        CommandPayload::InterferenceCheck {
            ignore_hidden: false,
        },
    )
    .expect("explicit INTERFERENCECHECK");
    assert_eq!(auto.objects, explicit.objects);
    assert_eq!(auto.diagnostics.len(), explicit.diagnostics.len());
    for (auto_row, explicit_row) in auto.diagnostics.iter().zip(&explicit.diagnostics) {
        assert_eq!(auto_row.code, explicit_row.code);
        assert_eq!(auto_row.message, explicit_row.message);
        assert_eq!(auto_row.object, explicit_row.object);
    }
}

#[test]
fn empty_selection_with_fewer_than_two_bodies_is_refused() {
    let (mut app, mut session) = app_with(vec![
        exact_body(10, p3(0.0, 0.0, 0.0), p3(1.0, 1.0, 1.0)),
        ent(
            20,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(5.0, 0.0, 0.0),
            },
            20,
        ),
        in_space(cube(30, 50.0, 60.0), SpaceId::Paper(LayoutId(1))),
    ]);
    let calls = with_modeler(&mut app, Answer::Overlap);
    let revision_before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    select(&mut session, &[]);
    let error = run(
        &mut app,
        &mut session,
        CommandPayload::InterferenceCheck {
            ignore_hidden: false,
        },
    )
    .expect_err("one model body");
    let text = format!("{error}");
    assert!(text.contains("interference.selection"), "{text}");
    assert!(
        text.contains("needs between 2 and 8 selected bodies or meshes"),
        "{text}"
    );
    assert!(text.contains("got 1"), "{text}");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        revision_before,
        "the refusal never touches the drawing"
    );
    assert!(
        calls.lock().expect("call log").is_empty(),
        "arity is refused before the kernel"
    );

    let (mut app, mut session) = app_with(vec![
        ent(
            10,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(1.0, 0.0, 0.0),
            },
            10,
        ),
        ent(
            20,
            SemanticGeometry::Circle {
                center: p3(0.0, 0.0, 0.0),
                normal: p3(0.0, 0.0, 1.0),
                radius: 5.0,
            },
            20,
        ),
        in_space(cube(30, 0.0, 1.0), SpaceId::Paper(LayoutId(1))),
    ]);
    let calls = with_modeler(&mut app, Answer::Overlap);
    select(&mut session, &[]);
    let error = run(
        &mut app,
        &mut session,
        CommandPayload::InterferenceCheck {
            ignore_hidden: false,
        },
    )
    .expect_err("no model body");
    let text = format!("{error}");
    assert!(text.contains("interference.selection"), "{text}");
    assert!(
        text.contains("needs between 2 and 8 selected bodies or meshes"),
        "{text}"
    );
    assert!(text.contains("got 0"), "{text}");
    assert!(
        calls.lock().expect("call log").is_empty(),
        "arity is refused before the kernel"
    );
}
