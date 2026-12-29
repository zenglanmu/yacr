
#[test]
fn fourth_side_view_scale_and_rotate_fit_the_three_band_column() {
    let (mut app, mut session) = sheet_app(three_axis_lines());
    make_sheet(&mut app, &mut session);
    let layout_id = active_layout(&session);
    run_view(&mut app, &mut session, "FRONT", 1.0, None).expect("DRAWVIEW FRONT");
    run_view(&mut app, &mut session, "RIGHT", 2.0, None).expect("DRAWVIEW RIGHT SCALE 2");
    run_view(&mut app, &mut session, "ISO", 1.0, None).expect("DRAWVIEW ISO");
    let outcome = run_view(&mut app, &mut session, "BACK", 2.0, Some(90.0))
        .expect("DRAWVIEW BACK SCALE 2 ROTATE 90");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("VIEW_BACK rotated 90 deg about its projected bounds centre"),
        "{}",
        outcome.diagnostics[0].message
    );

    let drawing_ref = drawing(&app);
    let layout = drawing_ref.layout(layout_id).expect("sheet");
    assert_eq!(layout.viewports.len(), 5);
    let bands = viewport_bands(&app, layout_id);
    let clips = crate::app_drawing_sheet::projected_view_clips(
        crate::app_drawing_sheet::layout_view_region(drawing_ref, layout_id),
        5,
    );
    assert_eq!(bands, clips.to_vec(), "five viewports use the five bands");

    // BACK copies before rotation: the X line is (-50,10)-(50,10), the Z line
    // is (0,0)-(0,20), bounds centre (0,10). A +90 deg in-paper rotation gives
    // the vertical (0,-40)-(0,60) and the horizontal (-10,10)-(10,10), bounds
    // (-10,-40)-(10,60).
    let back = layer_entities(drawing_ref, "VIEW_BACK");
    assert_eq!(back.len(), 2, "X and Z line copies");
    let segments: Vec<_> = back
        .iter()
        .map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => [(start.x, start.y), (end.x, end.y)],
            other => panic!("expected line copy, got {other:?}"),
        })
        .collect();
    let has_segment = |a: (f64, f64), b: (f64, f64)| {
        segments.iter().any(|points| {
            let close =
                |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).abs() < 1e-9 && (p.1 - q.1).abs() < 1e-9;
            (close(points[0], a) && close(points[1], b))
                || (close(points[0], b) && close(points[1], a))
        })
    };
    assert!(
        has_segment((0.0, -40.0), (0.0, 60.0)),
        "the X line copy is rotated: {segments:?}"
    );
    assert!(
        has_segment((-10.0, 10.0), (10.0, 10.0)),
        "the Z line copy is rotated: {segments:?}"
    );
    // The new viewport fits the rotated bounds at SCALE 2.
    assert_same_matrix(
        layout.viewports[4].model_to_paper.matrix,
        crate::app_drawing_view::fit_transform_scaled(
            point3(-10.0, -40.0, 0.0),
            point3(10.0, 60.0, 0.0),
            clips[4].0,
            clips[4].1,
            2.0,
        )
        .matrix,
        "the fourth side viewport fits the rotated bounds at its own scale",
    );
    // The rotation record is keyed by the new copy layer.
    let back_layer = layer_id(&app, "VIEW_BACK");
    assert_eq!(
        app.drawing_view_rotations
            .get(&(DocumentId(1), layout_id, back_layer)),
        Some(&(90.0, (0.0, 10.0))),
        "the rotation record is keyed by the new copy layer"
    );
    assert_eq!(app.drawing_view_rotations.len(), 1);

    // Existing projected viewports re-fit into the new bands at their own
    // scale: FRONT 1, RIGHT 2, ISO 1, and the unchanged top view.
    let expected_scales = [
        ("VIEW_TOP", 1.0),
        ("VIEW_FRONT", 1.0),
        ("VIEW_RIGHT", 2.0),
        ("VIEW_ISO", 1.0),
    ];
    for (index, (name, scale)) in expected_scales.iter().enumerate() {
        assert_same_matrix(
            layout.viewports[index].model_to_paper.matrix,
            expected_fit(&app, name, clips[index], *scale),
            &format!("viewport {index} ({name}) re-fits at scale {scale}"),
        );
    }
    // The RIGHT view's scale 2 survives both the ISO and BACK re-fits.
    let right_fit_scale_one = crate::app_drawing_view::fit_transform_scaled(
        layer_bounds(&app, "VIEW_RIGHT").0,
        layer_bounds(&app, "VIEW_RIGHT").1,
        clips[2].0,
        clips[2].1,
        1.0,
    );
    assert!(
        layout.viewports[2].model_to_paper.matrix[0][0] < right_fit_scale_one.matrix[0][0] - 1e-9,
        "a 2x scaled view stores a smaller paper-to-model diagonal"
    );
}

#[test]
fn undo_unwinds_five_views_one_step_at_a_time() {
    let (mut app, mut session) = five_view_app();
    let layout_id = active_layout(&session);
    let top_count = layer_entities(drawing(&app), "VIEW_TOP").len();

    let steps: [(&str, usize, Vec<Band>); 4] = [
        (
            "VIEW_BACK",
            4,
            vec![
                ((30.0, 118.0), (150.0, 190.0)),
                ((30.0, 60.0), (150.0, 110.0)),
                ((160.0, 129.0), (277.0, 190.0)),
                ((160.0, 60.0), (277.0, 121.0)),
            ],
        ),
        (
            "VIEW_ISO",
            3,
            vec![
                ((30.0, 118.0), (150.0, 190.0)),
                ((30.0, 60.0), (150.0, 110.0)),
                ((160.0, 60.0), (277.0, 190.0)),
            ],
        ),
        (
            "VIEW_RIGHT",
            2,
            vec![
                ((30.0, 60.0), (150.0, 190.0)),
                ((160.0, 60.0), (277.0, 190.0)),
            ],
        ),
        ("VIEW_FRONT", 1, vec![((30.0, 60.0), (277.0, 190.0))]),
    ];
    for (removed, viewports, bands) in steps {
        run(
            &mut app,
            &mut session,
            CommandId::Undo,
            CommandPayload::None,
        )
        .unwrap_or_else(|error| panic!("undo {removed}: {error}"));
        let drawing_ref = drawing(&app);
        assert_eq!(
            drawing_ref
                .layout(layout_id)
                .expect("sheet")
                .viewports
                .len(),
            viewports,
            "undo {removed}"
        );
        assert!(
            !drawing_ref.layers().any(|layer| layer.name == removed),
            "undo {removed} drops its copy layer"
        );
        if removed != "VIEW_FRONT" {
            assert_eq!(
                layer_entities(drawing_ref, "VIEW_TOP").len(),
                top_count,
                "undo {removed} leaves the top copies"
            );
        }
        assert_eq!(
            viewport_bands(&app, layout_id),
            bands,
            "undo {removed} restores the earlier bands"
        );
    }
    assert!(!drawing(&app)
        .layers()
        .any(|layer| layer.name.starts_with("VIEW_")));
}

#[test]
fn limits_after_five_views_and_standard_keep_old_refusals() {
    let (mut app, mut session) = five_view_app();
    let layout_id = active_layout(&session);
    let revision = drawing(&app).revision();
    let error = run_view(&mut app, &mut session, "STANDARD", 1.0, None)
        .expect_err("STANDARD after five views keeps the old limit");
    let text = format!("{error}");
    assert!(text.contains("drawing.view_limit"), "{text}");
    assert!(
        text.contains("this build supports one projected side view per sheet"),
        "{text}"
    );

    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::SectionView,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::SectionView(crate::SectionViewInput {
                    start: [-60.0, -40.0],
                    end: [60.0, 40.0],
                    hatch_angle_deg: None,
                    hatch_scale: None,
                    view_scale: None,
                    pattern: None,
                }),
            },
        )
        .expect_err("SECTIONVIEW limit unchanged");
    let text = format!("{error}");
    assert!(text.contains("drawing.section_limit"), "{text}");

    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::DetailView,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::DetailView(crate::DetailViewInput::Circle {
                    center: [0.0, 0.0],
                    radius: 18.0,
                    scale: None,
                }),
            },
        )
        .expect_err("DETAILVIEW limit unchanged");
    let text = format!("{error}");
    assert!(text.contains("drawing.detail_limit"), "{text}");

    let drawing_ref = drawing(&app);
    assert_eq!(
        drawing_ref.revision(),
        revision,
        "the refusals write nothing"
    );
    assert!(!drawing_ref
        .layers()
        .any(|layer| layer.name.starts_with("SECTION_")));
    assert!(!drawing_ref
        .layers()
        .any(|layer| layer.name.starts_with("DETAIL_")));
    assert_eq!(
        drawing_ref
            .layout(layout_id)
            .expect("sheet")
            .viewports
            .len(),
        5
    );
}
