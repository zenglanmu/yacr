
#[test]
fn copy_layer_prefixes_are_ascii_case_insensitive_and_reference_layers_copy() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    let layers = [
        (LayerId(0), "0"),
        (LayerId(1), "view_custom"),
        (LayerId(2), "section_x"),
        (LayerId(3), "detail_x"),
        (LayerId(4), "detailmark_x"),
        (LayerId(5), "cutmark_x"),
        (LayerId(6), "SKETCH"),
        (LayerId(7), "DATUM_REF"),
        (LayerId(8), "ViEw_Custom"),
    ];
    for (id, name) in layers {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    for (index, layer) in [
        LayerId(1),
        LayerId(2),
        LayerId(3),
        LayerId(4),
        LayerId(5),
        LayerId(7),
        LayerId(8),
    ]
    .into_iter()
    .enumerate()
    {
        let id = index as u128 + 1;
        let mut row = model_line(id, (-1.0, id as f64), (1.0, id as f64));
        row.layer = layer;
        builder.insert_entity(row).unwrap();
    }
    let mut sketch_line = model_line(20, (-3.0, 0.0), (3.0, 0.0));
    sketch_line.layer = LayerId(6);
    builder.insert_entity(sketch_line).unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);
    make_sheet(&mut app, &mut session);
    detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect("detail");
    let after = drawing(&app).clone();
    let layer = latest_detail_layer(&after);
    let lines: Vec<(f64, f64, f64, f64)> = after
        .entities()
        .filter(|entity| entity.layer == layer)
        .filter_map(line_span)
        .collect();
    assert_eq!(
        lines.len(),
        2,
        "only SKETCH and DATUM_REF copy; lowercase/mixed-case copy prefixes are excluded"
    );
    assert!(has_line(&lines, (-3.0, 0.0), (3.0, 0.0)));
    let datum_id = 6.0;
    assert!(
        has_line(&lines, (-1.0, datum_id), (1.0, datum_id)),
        "DATUM_ reference geometry stays a model source"
    );
}

fn rect_doc() -> (Application, SessionState) {
    let (mut app, mut session) = sheet_app(vec![
        model_line(1, (-6.0, 0.0), (6.0, 0.0)),
        model_circle(2, 0.0, 0.0, 3.0),
    ]);
    make_sheet(&mut app, &mut session);
    (app, session)
}

#[test]
fn rect_detail_after_drawview_matches_the_control() {
    let (mut control, mut control_session) = rect_doc();
    detail_rect(&mut control, &mut control_session, -5.0, -5.0, 5.0, 5.0)
        .expect("control rect detail");
    let control_drawing = drawing(&control).clone();
    let control_rows = detail_rows(&control_drawing, latest_detail_layer(&control_drawing));

    let (mut app, mut session) = rect_doc();
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW FRONT");
    detail_rect(&mut app, &mut session, -5.0, -5.0, 5.0, 5.0).expect("rect detail");
    let after = drawing(&app).clone();
    let layer = latest_detail_layer(&after);
    assert_eq!(
        detail_rows(&after, layer),
        control_rows,
        "RECT detail rows equal the control without DRAWVIEW copies"
    );
    let detail: Vec<&DbEntity> = after
        .entities()
        .filter(|entity| entity.layer == layer)
        .collect();
    assert_eq!(
        detail
            .iter()
            .filter(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }))
            .count(),
        5,
        "four border edges plus one clipped model line"
    );
    assert_eq!(
        circles_on(&after, layer),
        vec![(0.0, 0.0, 3.0)],
        "the model circle exact copy only"
    );
}

#[test]
fn detail_with_only_a_view_copy_inside_refuses_as_empty() {
    // The model line sits at z=10: its VIEW_FRONT copy is at model XY y=10
    // while the original line is at y=0, so a detail around y=10 contains no
    // top-model entity after the copy-layer filter.
    let (mut app, mut session) = sheet_app(vec![entity(
        1,
        "AcDbLine",
        line_geometry((0.0, 0.0, 10.0), (10.0, 0.0, 10.0)),
        1,
    )]);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW FRONT");
    let with_views = drawing(&app).clone();
    let front = layer_entities(&with_views, "VIEW_FRONT");
    assert_eq!(front.len(), 1);
    assert!(
        has_line(
            &front.iter().filter_map(line_span).collect::<Vec<_>>(),
            (0.0, 10.0),
            (10.0, 10.0)
        ),
        "the side copy is inside the detail boundary"
    );
    let before_revision = drawing(&app).revision();
    let before_entities = drawing(&app).entities().count();
    let before_layers = drawing(&app).layers().count();
    let error = detail_circle(&mut app, &mut session, 5.0, 10.0, 8.0)
        .expect_err("only a VIEW_ copy is inside");
    assert!(
        format!("{error}").contains("drawing.detail_empty"),
        "{error}"
    );
    let after = drawing(&app).clone();
    assert_eq!(after.revision(), before_revision, "no write on refusal");
    assert_eq!(after.entities().count(), before_entities);
    assert_eq!(after.layers().count(), before_layers);
    assert_eq!(
        after.layouts().next().expect("sheet").viewports.len(),
        2,
        "base + side viewports only"
    );
}
