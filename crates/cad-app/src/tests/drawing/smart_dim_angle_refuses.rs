
#[test]
fn smart_dim_angle_refuses_collinear_lines() {
    // Offset parallel lines now take the distance path (see
    // `smart_dim_parallel.rs`); collinear lines still refuse with zero writes.
    let cases: [(DbEntity, DbEntity); 2] = [
        // Overlapping collinear lines in the same direction.
        (
            model_line(30, (10.0, 10.0), (70.0, 10.0)),
            model_line(31, (20.0, 10.0), (80.0, 10.0)),
        ),
        // Reversed collinear lines: |dot| = 1 as well.
        (
            model_line(30, (10.0, 10.0), (70.0, 10.0)),
            model_line(31, (70.0, 10.0), (10.0, 10.0)),
        ),
    ];
    for (index, (first, second)) in cases.into_iter().enumerate() {
        let mut entities = rectangle(10);
        entities.push(first);
        entities.push(second);
        let (mut app, mut session) = app_with(entities);
        execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
        select_refs(&mut session, &[30, 31]);
        let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
        let before_entities = app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count();
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("collinear lines have zero distance to dimension");
        assert!(
            format!("{error}").contains("drawsmartdim.degenerate"),
            "case {index}: {error}"
        );
        assert!(
            format!("{error}").contains("collinear"),
            "case {index}: {error}"
        );
        assert_eq!(
            app.workspace.documents[&DocumentId(1)].drawing.revision(),
            before_revision,
            "case {index}: a refusal must not write"
        );
        assert_eq!(
            app.workspace.documents[&DocumentId(1)]
                .drawing
                .entity_count(),
            before_entities,
            "case {index}: a refusal must not add entities"
        );
    }
}

#[test]
fn smart_dim_angle_refuses_a_zero_length_or_out_of_view_line() {
    // A zero-length model line projects inside the view but has paper length 0.
    let mut entities = rectangle(10);
    entities.push(model_line(30, (10.0, 10.0), (70.0, 10.0)));
    entities.push(model_line(31, (50.0, 30.0), (50.0, 30.0)));
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    select_refs(&mut session, &[30, 31]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("a zero-length line is degenerate");
    assert!(
        format!("{error}").contains("drawsmartdim.degenerate"),
        "{error}"
    );

    // Identity viewport with clip 0..100: the second line ends at x = 150.
    let (mut app, mut session) = app_with_identity_view(vec![
        model_line(30, (10.0, 10.0), (70.0, 10.0)),
        model_line(31, (10.0, 10.0), (150.0, 10.0)),
    ]);
    select_refs(&mut session, &[30, 31]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("an endpoint outside the view is refused");
    assert!(
        format!("{error}").contains("drawsmartdim.outside_view"),
        "{error}"
    );
}

#[test]
fn smart_dim_angle_refuses_lines_on_a_hidden_layer_and_keeps_a_viewport_frozen_layer() {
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
    let mut hidden = model_line(31, (10.0, 10.0), (40.0, 25.0));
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
    entities.push(model_line(31, (10.0, 10.0), (40.0, 25.0)));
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
    assert_eq!(outcome.objects.len(), 2, "angle arc and text");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("angle 26.57 degrees"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert!(paper_texts(&app).iter().any(|text| text == "26.57°"));
}

#[test]
fn smart_dim_angle_needs_two_model_lines() {
    let mut entities = rectangle(10);
    entities.push(model_line(30, (10.0, 10.0), (70.0, 10.0)));
    entities.push(circle(20, (60.0, 35.0), (0.0, 0.0, 1.0), 20.0));
    entities.push(arc(
        21,
        (60.0, 35.0),
        (0.0, 0.0, 1.0),
        20.0,
        0.0,
        std::f64::consts::FRAC_PI_2,
    ));
    entities.push(circle(22, (60.0, 35.0), (0.0, 0.0, 1.0), 10.0));
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let cases: [(&[u128], &str); 4] = [
        (&[30, 20], "a LINE plus a CIRCLE"),
        (&[30, 21], "a LINE plus an ARC"),
        (&[20, 22], "two CIRCLEs"),
        (&[21, 22], "an ARC plus a CIRCLE"),
    ];
    for (refs, label) in cases {
        select_refs(&mut session, refs);
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("an angle dimension needs two model LINEs");
        assert!(
            format!("{error}").contains("drawsmartdim.angle_lines"),
            "{label}: {error}"
        );
    }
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
fn smart_dim_angle_keeps_selection_and_space_refusals() {
    let mut entities = rectangle(10);
    entities.push(model_line(30, (10.0, 10.0), (70.0, 10.0)));
    entities.push(model_line(31, (10.0, 10.0), (40.0, 25.0)));
    let (mut app, mut session) = app_with(entities);
    let sheet = execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let paper_entity = sheet.objects[0].0;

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

    // Block-member instance path on the second row.
    let mut with_instance = select_ref(DocumentId(1), 31);
    with_instance.instance = InstancePath(vec![EntityId(1)]);
    session
        .selection
        .replace(vec![select_ref(DocumentId(1), 30), with_instance]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect_err("instance");
    assert!(
        format!("{error}").contains("drawsmartdim.not_addressable"),
        "{error}"
    );

    // Missing row.
    session.selection.replace(vec![
        select_ref(DocumentId(1), 30),
        select_ref(DocumentId(1), 999),
    ]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect_err("missing");
    assert!(
        format!("{error}").contains("drawsmartdim.missing"),
        "{error}"
    );

    // A paper-space row is not a model row.
    session.selection.replace(vec![
        select_ref(DocumentId(1), 30),
        select_ref(DocumentId(1), paper_entity),
    ]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect_err("not model");
    assert!(
        format!("{error}").contains("drawsmartdim.not_model"),
        "{error}"
    );
}

#[test]
fn smart_dim_angle_refuses_without_a_sheet_and_more_than_two_selections() {
    // No sheet: the default session space is model space.
    let mut entities = rectangle(10);
    entities.push(model_line(30, (10.0, 10.0), (70.0, 10.0)));
    entities.push(model_line(31, (10.0, 10.0), (40.0, 25.0)));
    let (mut app, mut session) = app_with(entities);
    select_refs(&mut session, &[30, 31]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect_err("no sheet");
    assert!(format!("{error}").contains("drawing.no_sheet"), "{error}");

    // Three selections keep the existing one-entity refusal (with the updated
    // message that names the two-line angle form).
    let (mut app, mut session) = app_with(rectangle(10));
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    select_refs(&mut session, &[10, 11, 12]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect_err("three rows");
    let message = format!("{error}");
    assert!(message.contains("drawsmartdim.one_entity"), "{message}");
    assert!(
        message.contains("two model LINEs for an angle"),
        "{message}"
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
