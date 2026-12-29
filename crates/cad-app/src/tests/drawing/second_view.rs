
#[test]
fn second_view_is_selectable_for_model_items_and_smart_dim() {
    let (mut app, mut session) = right_view_app();
    let right_copy = copy_line_by_length(&app, "VIEW_RIGHT", 60.0);
    select_entity(&mut session, right_copy);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawModelItems,
        CommandPayload::None,
    )
    .expect("DRAWMODELITEMS through the selected right viewport");
    assert_eq!(
        outcome.objects.len(),
        8,
        "the right view dimensions the Y (60) and Z (20) model lines"
    );
    let texts = annotation_texts(&app);
    assert!(
        texts.contains(&"60.00".to_string()) && texts.contains(&"20.00".to_string()),
        "the right view measures its projected lines: {texts:?}"
    );
    assert!(
        !texts.contains(&"100.00".to_string()),
        "the selected right view must not fall back to the top view: {texts:?}"
    );
    assert_inside_viewport(&app, &session, &outcome, 2);

    let (mut app, mut session) = right_view_app();
    let right_copy = copy_line_by_length(&app, "VIEW_RIGHT", 60.0);
    select_entity(&mut session, right_copy);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawSmartDim,
        CommandPayload::None,
    )
    .expect("DRAWSMARTDIM on the right view copy");
    assert_eq!(outcome.objects.len(), 4, "one linear dimension row set");
    assert_eq!(outcome.diagnostics[0].code, "drawing.smart_dimension");
    assert!(
        outcome.diagnostics[0].message.contains("measured 60.00"),
        "{}",
        outcome.diagnostics[0].message
    );
    let texts = paper_texts(&app);
    assert!(
        texts.iter().any(|text| text == "60.00"),
        "the copy length is measured: {texts:?}"
    );
    assert_inside_viewport(&app, &session, &outcome, 2);
}

#[test]
fn rotate_on_a_later_side_view_rotates_only_that_layer() {
    let (mut app, mut session) = sheet_app(three_axis_lines());
    make_sheet(&mut app, &mut session);
    run_view(&mut app, &mut session, "FRONT", None).expect("DRAWVIEW FRONT");
    let layout_id = active_layout(&session);
    let before_top: Vec<_> = layer_entities(drawing(&app), "VIEW_TOP")
        .into_iter()
        .map(|entity| (entity.id, entity.geometry))
        .collect();
    let before_front: Vec<_> = layer_entities(drawing(&app), "VIEW_FRONT")
        .into_iter()
        .map(|entity| (entity.id, entity.geometry))
        .collect();

    let outcome =
        run_view(&mut app, &mut session, "RIGHT", Some(90.0)).expect("DRAWVIEW RIGHT ROTATE 90");
    assert_eq!(outcome.objects.len(), 2, "Y and Z line copies");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("VIEW_RIGHT rotated 90 deg about its projected bounds centre"),
        "{}",
        outcome.diagnostics[0].message
    );
    let drawing_ref = drawing(&app);
    let after_top: Vec<_> = layer_entities(drawing_ref, "VIEW_TOP")
        .into_iter()
        .map(|entity| (entity.id, entity.geometry))
        .collect();
    let after_front: Vec<_> = layer_entities(drawing_ref, "VIEW_FRONT")
        .into_iter()
        .map(|entity| (entity.id, entity.geometry))
        .collect();
    assert_eq!(before_top, after_top, "VIEW_TOP copies stay untouched");
    assert_eq!(
        before_front, after_front,
        "VIEW_FRONT copies stay untouched"
    );

    // RIGHT projects (x, y, z) to (y, z): the Y line copy is (-30,0)-(30,0),
    // the Z line copy is (0,0)-(0,20); their combined bounds centre is (0,10).
    // +90 deg about that centre gives the vertical (10,-20)-(10,40) and the
    // horizontal (-10,10)-(10,10).
    let right = layer_entities(drawing_ref, "VIEW_RIGHT");
    assert_eq!(right.len(), 2);
    // Identify by the rotated geometry instead of the pre-rotation length.
    let segments: Vec<_> = right
        .iter()
        .map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                let mut points = [(start.x, start.y), (end.x, end.y)];
                points.sort_by(|a, b| {
                    a.0.partial_cmp(&b.0)
                        .unwrap()
                        .then(a.1.partial_cmp(&b.1).unwrap())
                });
                points
            }
            other => panic!("expected line copy, got {other:?}"),
        })
        .collect();
    assert!(
        segments
            .iter()
            .any(|points| (points[0].0 - 10.0).abs() < 1e-9
                && (points[0].1 + 20.0).abs() < 1e-9
                && (points[1].0 - 10.0).abs() < 1e-9
                && (points[1].1 - 40.0).abs() < 1e-9),
        "the Y line copy is rotated: {segments:?}"
    );
    assert!(
        segments
            .iter()
            .any(|points| (points[0].0 + 10.0).abs() < 1e-9
                && (points[0].1 - 10.0).abs() < 1e-9
                && (points[1].0 - 10.0).abs() < 1e-9
                && (points[1].1 - 10.0).abs() < 1e-9),
        "the Z line copy is rotated: {segments:?}"
    );

    let right_layer = layer_id(&app, "VIEW_RIGHT");
    assert_eq!(
        app.drawing_view_rotations
            .get(&(DocumentId(1), layout_id, right_layer)),
        Some(&(90.0, (0.0, 10.0))),
        "the rotation record is keyed by the new copy layer"
    );
    assert_eq!(app.drawing_view_rotations.len(), 1);
    for name in ["VIEW_TOP", "VIEW_FRONT"] {
        let layer = layer_id(&app, name);
        assert!(
            !app.drawing_view_rotations
                .contains_key(&(DocumentId(1), layout_id, layer)),
            "{name} has no rotation record"
        );
    }

    let layout = drawing_ref.layout(layout_id).expect("sheet");
    assert_eq!(layout.viewports.len(), 3);
    let region = crate::app_drawing_sheet::layout_view_region(drawing_ref, layout_id);
    let clips = crate::app_drawing_sheet::projected_view_clips(region, 3);
    for (index, viewport) in layout.viewports.iter().enumerate() {
        assert_eq!(
            clip_bounds(&viewport.clip),
            clips[index],
            "viewport {index} uses its deterministic band"
        );
    }
    let expected = crate::app_drawing_view::fit_transform_scaled(
        point3(-10.0, -20.0, 0.0),
        point3(10.0, 40.0, 0.0),
        clips[2].0,
        clips[2].1,
        1.0,
    );
    assert_same_matrix(
        layout.viewports[2].model_to_paper.matrix,
        expected.matrix,
        "the new side viewport fits the rotated bounds",
    );
}

fn assert_same_matrix(matrix: [[f64; 4]; 4], expected: [[f64; 4]; 4], what: &str) {
    for (row, expected_row) in matrix.iter().zip(expected.iter()) {
        for (column, (got, want)) in row.iter().zip(expected_row.iter()).enumerate() {
            assert!(
                close(*got, *want),
                "{what}: column {column} got {got} vs {want}"
            );
        }
    }
}
