
#[test]
fn smart_dim_parallel_refuses_a_perpendicular_foot_outside_the_view() {
    // Both segments lie inside the 0..100 identity view, but the foot of
    // (10,10) on the parallel line through (90,20) at 45 degrees is (45,-25).
    let (mut app, mut session) = app_with_identity_view(vec![
        model_line(30, (10.0, 10.0), (20.0, 20.0)),
        model_line(31, (90.0, 20.0), (95.0, 25.0)),
    ]);
    select_refs(&mut session, &[30, 31]);
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("the perpendicular foot projects outside the view");
    assert!(
        format!("{error}").contains("drawsmartdim.outside_view"),
        "{error}"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before_revision
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities
    );
}

#[test]
fn smart_dim_parallel_refuses_lines_on_a_hidden_layer_and_keeps_a_viewport_frozen_layer() {
    // Globally hidden layer.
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
    for entity in rectangle(10) {
        builder.insert_entity(entity).unwrap();
    }
    builder
        .insert_entity(model_line(30, (10.0, 10.0), (70.0, 10.0)))
        .unwrap();
    let mut hidden = model_line(31, (10.0, 20.0), (70.0, 20.0));
    hidden.layer = LayerId(1);
    builder.insert_entity(hidden).unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    select_refs(&mut session, &[30, 31]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("a line on a hidden layer is not in view");
    assert!(
        format!("{error}").contains("drawsmartdim.not_in_view"),
        "{error}"
    );

    // Viewport-frozen layer.
    let mut entities = rectangle(10);
    entities.push(model_line(30, (10.0, 10.0), (70.0, 10.0)));
    entities.push(model_line(31, (10.0, 20.0), (70.0, 20.0)));
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    execute_with(
        &mut app,
        &mut session,
        CommandId::LayVpi,
        CommandPayload::Layout(Box::new(crate::LayoutPayload::FreezeViewportLayersIn {
            layers: vec!["0".into()],
            viewport: 0,
        })),
    )
    .expect("LAYVPI freezes the viewport layer");
    select_refs(&mut session, &[30, 31]);
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect("model lines on a viewport-frozen layer are still dimensioned");
    let viewport = paper_viewport(&app, &session);
    let layout = active_layout(&session);
    let a = paper(&viewport, 10.0, 10.0);
    let b = paper(&viewport, 10.0, 20.0);
    assert_linear_dimension(&app, &outcome, layout, a, b, "10.00");
    assert!(paper_texts(&app).iter().any(|text| text == "10.00"));
}

#[test]
fn smart_dim_parallel_keeps_the_selection_refusals() {
    let mut entities = rectangle(10);
    entities.push(model_line(30, (10.0, 10.0), (70.0, 10.0)));
    entities.push(model_line(31, (10.0, 20.0), (70.0, 20.0)));
    entities.push(model_line(32, (10.0, 30.0), (70.0, 30.0)));
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    // Three rows still take the one-entity refusal.
    select_refs(&mut session, &[30, 31, 32]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect_err("three rows");
    assert!(
        format!("{error}").contains("drawsmartdim.one_entity"),
        "{error}"
    );

    // Sub-element on the second row.
    let mut with_sub_element = select_ref(DocumentId(1), 31);
    with_sub_element.sub_element = Some(cad_domain::SubElementId {
        source_key: "edge:0".into(),
        topology_revision: Revision(0),
    });
    session
        .selection
        .replace(vec![select_ref(DocumentId(1), 30), with_sub_element]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect_err("sub-element");
    assert!(
        format!("{error}").contains("drawsmartdim.not_addressable"),
        "{error}"
    );

    // Foreign document on the second row.
    session.selection.replace(vec![
        select_ref(DocumentId(1), 30),
        select_ref(DocumentId(2), 31),
    ]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect_err("foreign");
    assert!(
        format!("{error}").contains("drawsmartdim.foreign_document"),
        "{error}"
    );

    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before_revision
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities
    );
}
