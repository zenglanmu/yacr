
#[test]
fn smart_dim_refuses_an_arc_on_a_hidden_layer_and_keeps_a_viewport_frozen_layer() {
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
    let mut hidden = arc(20, (60.0, 35.0), (0.0, 0.0, 1.0), 20.0, 0.0, 1.0);
    hidden.layer = LayerId(1);
    builder.insert_entity(hidden).unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    select(&mut session, 20);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("an arc on a hidden layer is not in view");
    assert!(
        format!("{error}").contains("drawsmartdim.not_in_view"),
        "{error}"
    );

    let mut entities = rectangle(10);
    entities.push(arc(20, (60.0, 35.0), (0.0, 0.0, 1.0), 20.0, 0.0, 1.0));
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
    select(&mut session, 20);
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect("a model arc on a viewport-frozen layer is still dimensioned");
    assert_eq!(outcome.objects.len(), 2, "leader line and radius text");
    assert!(paper_texts(&app).iter().any(|text| text == "R20.00"));
}

#[test]
fn smart_dim_refuses_an_arc_whose_midpoint_is_outside_the_view() {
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
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: vec![PaperViewport {
                clip: vec![
                    p3(0.0, 0.0, 0.0),
                    p3(100.0, 0.0, 0.0),
                    p3(100.0, 100.0, 0.0),
                    p3(0.0, 100.0, 0.0),
                ],
                model_to_paper: Transform3::identity(),
                completeness: Completeness::Complete,
                layer_overrides: std::collections::BTreeMap::new(),
                frame: None,
                source_handle: None,
                locked: false,
                hide_plot: false,
                off: false,
            }],
        })
        .unwrap();
    // Centre (50, 95) projects inside; a half-circle starting at 0 has its
    // midpoint at angle π/2 → (50, 105), outside the 0..100 view.
    builder
        .insert_entity(arc(
            20,
            (50.0, 95.0),
            (0.0, 0.0, 1.0),
            10.0,
            0.0,
            std::f64::consts::PI,
        ))
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);
    session.active_space = SpaceId::Paper(LayoutId(1));
    select(&mut session, 20);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("an arc whose midpoint projects outside the view is refused");
    assert!(
        format!("{error}").contains("drawsmartdim.outside_view"),
        "{error}"
    );
}

#[test]
fn smart_dim_refuses_a_circle_off_the_view_plane() {
    let mut entities = rectangle(10);
    entities.push(circle(20, (60.0, 35.0), (1.0, 0.0, 0.0), 20.0));
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    select(&mut session, 20);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("an off-plane circle does not face the view");
    assert!(
        format!("{error}").contains("drawsmartdim.not_in_view"),
        "{error}"
    );
}

#[test]
fn smart_dim_refuses_a_degenerate_circle() {
    for radius in [0.0, f64::NAN, f64::INFINITY] {
        let mut entities = rectangle(10);
        entities.push(circle(20, (60.0, 35.0), (0.0, 0.0, 1.0), radius));
        let (mut app, mut session) = app_with(entities);
        execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
        select(&mut session, 20);
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("a zero or non-finite radius is degenerate");
        assert!(
            format!("{error}").contains("drawsmartdim.degenerate"),
            "radius {radius}: {error}"
        );
    }
}

#[test]
fn smart_dim_refuses_a_circle_on_a_hidden_layer_and_keeps_a_viewport_frozen_layer() {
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
    let mut hidden = circle(20, (60.0, 35.0), (0.0, 0.0, 1.0), 20.0);
    hidden.layer = LayerId(1);
    builder.insert_entity(hidden).unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    select(&mut session, 20);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("a circle on a hidden layer is not in view");
    assert!(
        format!("{error}").contains("drawsmartdim.not_in_view"),
        "{error}"
    );

    let mut entities = rectangle(10);
    entities.push(circle(20, (60.0, 35.0), (0.0, 0.0, 1.0), 20.0));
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
    select(&mut session, 20);
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect("a model circle on a viewport-frozen layer is still dimensioned");
    assert_eq!(outcome.objects.len(), 2, "leader line and diameter text");
    assert!(paper_texts(&app).iter().any(|text| text == "Ø40.00"));
}

#[test]
fn smart_dim_refuses_a_circle_whose_centre_is_outside_the_view() {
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
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: vec![PaperViewport {
                clip: vec![
                    p3(0.0, 0.0, 0.0),
                    p3(100.0, 0.0, 0.0),
                    p3(100.0, 100.0, 0.0),
                    p3(0.0, 100.0, 0.0),
                ],
                model_to_paper: Transform3::identity(),
                completeness: Completeness::Complete,
                layer_overrides: std::collections::BTreeMap::new(),
                frame: None,
                source_handle: None,
                locked: false,
                hide_plot: false,
                off: false,
            }],
        })
        .unwrap();
    builder
        .insert_entity(circle(20, (200.0, 200.0), (0.0, 0.0, 1.0), 10.0))
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);
    session.active_space = SpaceId::Paper(LayoutId(1));
    select(&mut session, 20);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("a circle whose centre projects outside the view is refused");
    assert!(
        format!("{error}").contains("drawsmartdim.outside_view"),
        "{error}"
    );
}

#[test]
fn smart_dim_keeps_the_selection_addressability_refusals() {
    let mut entities = rectangle(10);
    entities.push(circle(20, (60.0, 35.0), (0.0, 0.0, 1.0), 20.0));
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let select_ref = |document: DocumentId, entity: u128| SelectionRef {
        document,
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    };

    session.selection.replace(vec![
        select_ref(DocumentId(1), 10),
        select_ref(DocumentId(1), 20),
    ]);
    // Two rows now take the angle path; a LINE plus a CIRCLE is not two LINEs.
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect_err("two rows");
    assert!(
        format!("{error}").contains("drawsmartdim.angle_lines"),
        "{error}"
    );

    let mut with_sub_element = select_ref(DocumentId(1), 20);
    with_sub_element.sub_element = Some(cad_domain::SubElementId {
        source_key: "edge:0".into(),
        topology_revision: Revision(0),
    });
    session.selection.replace(vec![with_sub_element]);
    let error =
        execute(&mut app, &mut session, CommandId::DrawSmartDim).expect_err("a sub-element row");
    assert!(
        format!("{error}").contains("drawsmartdim.not_addressable"),
        "{error}"
    );

    let mut with_instance = select_ref(DocumentId(1), 20);
    with_instance.instance = InstancePath(vec![EntityId(1)]);
    session.selection.replace(vec![with_instance]);
    let error =
        execute(&mut app, &mut session, CommandId::DrawSmartDim).expect_err("a block member row");
    assert!(
        format!("{error}").contains("drawsmartdim.not_addressable"),
        "{error}"
    );

    session
        .selection
        .replace(vec![select_ref(DocumentId(2), 20)]);
    let error =
        execute(&mut app, &mut session, CommandId::DrawSmartDim).expect_err("a foreign row");
    assert!(
        format!("{error}").contains("drawsmartdim.foreign_document"),
        "{error}"
    );
}

#[test]
fn smart_dim_refuses_without_a_selection_and_for_other_geometry() {
    let mut entities = rectangle(10);
    entities.push(ent(20, SemanticGeometry::Point(p3(50.0, 30.0, 0.0)), 20));
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    session.selection.replace(Vec::new());
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect_err("no selection");
    assert!(
        format!("{error}").contains("drawsmartdim.selection_required"),
        "{error}"
    );
    select(&mut session, 20);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("a point is not a line, circle, arc or ellipse");
    assert!(
        format!("{error}").contains("drawsmartdim.not_line"),
        "{error}"
    );
}
