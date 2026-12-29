
fn hidden_rotated_input(direction: &str, scale: f64, rotate: Option<f64>) -> CommandPayload {
    CommandPayload::DrawingView(crate::DrawingViewInput {
        direction: direction.into(),
        scale,
        rotate,
        hidden: true,
    })
}

fn run_hidden_rotated(
    app: &mut Application,
    session: &mut SessionState,
    direction: &str,
    scale: f64,
    rotate: Option<f64>,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::DrawView,
        hidden_rotated_input(direction, scale, rotate),
    )
}

fn rotate_about(point: (f64, f64), center: (f64, f64), degrees: f64) -> (f64, f64) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let dx = point.0 - center.0;
    let dy = point.1 - center.1;
    (
        center.0 + cos * dx - sin * dy,
        center.1 + sin * dx + cos * dy,
    )
}

fn rotated_segment(
    entity: &DbEntity,
    center: (f64, f64),
    degrees: f64,
) -> ((f64, f64), (f64, f64)) {
    let SemanticGeometry::Line { start, end } = &entity.geometry else {
        panic!("expected a LINE copy, got {:?}", entity.geometry);
    };
    (
        rotate_about((start.x, start.y), center, degrees),
        rotate_about((end.x, end.y), center, degrees),
    )
}

fn clip_bounds(clip: &[Point3]) -> ((f64, f64), (f64, f64)) {
    let mut min = (f64::INFINITY, f64::INFINITY);
    let mut max = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for point in clip {
        min.0 = min.0.min(point.x);
        min.1 = min.1.min(point.y);
        max.0 = max.0.max(point.x);
        max.1 = max.1.max(point.y);
    }
    (min, max)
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

fn has_layer(app: &Application, name: &str) -> bool {
    drawing(app).layers().any(|layer| layer.name == name)
}

fn frozen(viewport: &cad_db::PaperViewport, layer: LayerId) -> bool {
    viewport
        .layer_overrides
        .get(&layer)
        .copied()
        .unwrap_or(false)
}

/// The combined paper-plane bounds of one hidden pair or a single copy layer.
fn combined_bounds(app: &Application, names: &[&str]) -> (Point3, Point3) {
    let mut entities = Vec::new();
    for name in names {
        entities.extend(layer_entities(drawing(app), name));
    }
    crate::app_drawing_view::bounds_of(&entities).expect("copy bounds")
}

fn rotated_bounds(
    entities: &[DbEntity],
    center: (f64, f64),
    degrees: f64,
) -> ((f64, f64), (f64, f64)) {
    let mut min = (f64::INFINITY, f64::INFINITY);
    let mut max = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    let mut include = |point: (f64, f64)| {
        min.0 = min.0.min(point.0);
        min.1 = min.1.min(point.1);
        max.0 = max.0.max(point.0);
        max.1 = max.1.max(point.1);
    };
    for entity in entities {
        let (a, b) = rotated_segment(entity, center, degrees);
        include(a);
        include(b);
    }
    (min, max)
}

fn assert_pair_rotated(
    reference: &[DbEntity],
    rotated: &[DbEntity],
    center: (f64, f64),
    degrees: f64,
    what: &str,
) {
    assert_eq!(rotated.len(), reference.len(), "{what}: row count");
    for (want, have) in reference.iter().zip(rotated.iter()) {
        assert_eq!(have.id, want.id, "{what}: id");
        assert_eq!(have.object.id, want.object.id, "{what}: object id");
        assert_eq!(have.layer, want.layer, "{what}: layer");
        assert_eq!(have.space, want.space, "{what}: space");
        assert_eq!(have.draw_order, want.draw_order, "{what}: draw_order");
        assert_eq!(
            have.object.type_key, want.object.type_key,
            "{what}: type_key"
        );
        let expected = rotated_segment(want, center, degrees);
        assert_segment(&have.geometry, expected, what);
    }
}

fn make_hidden_rotation_app(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let (mut app, mut session) = sheet_app(entities);
    make_sheet(&mut app, &mut session);
    (app, session)
}

#[test]
fn hidden_front_rotate_90_spins_both_layers_about_combined_bounds_and_refits_the_viewport() {
    let (mut ref_app, mut ref_session) = make_hidden_rotation_app(hidden_fixture());
    run_hidden_rotated(&mut ref_app, &mut ref_session, "FRONT", 1.0, None)
        .expect("reference hidden FRONT");
    let ref_visible = layer_entities(drawing(&ref_app), "VIEW_FRONT");
    let ref_hidden = layer_entities(drawing(&ref_app), "VIEW_HIDDEN_FRONT");
    assert_eq!(ref_visible.len(), 5, "box visible runs + model line");
    assert_eq!(ref_hidden.len(), 4, "box hidden runs");
    let mut ref_all = ref_visible.clone();
    ref_all.extend(ref_hidden.clone());
    let (min, max) =
        crate::app_drawing_view::bounds_of(&ref_all).expect("combined pre-rotation bounds");
    let center = ((min.x + max.x) * 0.5, (min.y + max.y) * 0.5);
    assert_eq!(center, (15.0, 5.0), "combined visible+hidden centre");
    let degrees = 90.0;
    let rotated = rotated_bounds(&ref_all, center, degrees);

    let (mut app, mut session) = make_hidden_rotation_app(hidden_fixture());
    let before_revision = revision(&app);
    let outcome = run_hidden_rotated(&mut app, &mut session, "FRONT", 1.0, Some(degrees))
        .expect("FRONT HIDDEN ROTATE 90");
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "one transaction"
    );
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_hidden_created");
    assert!(
        outcome.diagnostics[0].message.contains(
            "DRAWVIEW FRONT HIDDEN: added top/hidden-line views on layers \
             VIEW_TOP/VIEW_FRONT/VIEW_HIDDEN_FRONT (5 visible + 4 hidden rows"
        ),
        "{}",
        outcome.diagnostics[0].message
    );
    assert!(
        outcome.diagnostics[0].message.contains(
            "; VIEW_FRONT/VIEW_HIDDEN_FRONT rotated 90 deg about their combined projected \
             bounds centre"
        ),
        "{}",
        outcome.diagnostics[0].message
    );

    assert_eq!(
        layer_entities(drawing(&app), "VIEW_TOP"),
        layer_entities(drawing(&ref_app), "VIEW_TOP"),
        "VIEW_TOP copies are not rotated"
    );
    assert_pair_rotated(
        &ref_visible,
        &layer_entities(drawing(&app), "VIEW_FRONT"),
        center,
        degrees,
        "VIEW_FRONT",
    );
    assert_pair_rotated(
        &ref_hidden,
        &layer_entities(drawing(&app), "VIEW_HIDDEN_FRONT"),
        center,
        degrees,
        "VIEW_HIDDEN_FRONT",
    );
    let hidden_layer_id = layer_id(&app, "VIEW_HIDDEN_FRONT");
    assert_eq!(
        drawing(&app).layer_attributes(hidden_layer_id).linetype,
        "DASHED",
        "hidden layer keeps its DASHED reference"
    );
    assert_eq!(
        drawing(&app)
            .linetypes()
            .filter(|linetype| linetype.name.eq_ignore_ascii_case("DASHED"))
            .count(),
        1
    );

    let layout_id = active_layout(&session);
    let visible_layer_id = layer_id(&app, "VIEW_FRONT");
    assert_eq!(
        app.drawing_view_rotations
            .get(&(DocumentId(1), layout_id, visible_layer_id))
            .copied(),
        Some((degrees, center)),
        "record keyed by the visible layer with the combined centre"
    );
    assert!(
        !app.drawing_view_rotations
            .contains_key(&(DocumentId(1), layout_id, hidden_layer_id)),
        "the hidden layer never carries a separate record"
    );
    assert_eq!(app.drawing_view_rotations.len(), 1);

    let sheet = drawing(&app).layout(layout_id).expect("sheet").clone();
    assert_eq!(sheet.viewports.len(), 2);
    let region = crate::app_drawing_sheet::layout_view_region(drawing(&app), layout_id);
    let ((min_x, min_y), (max_x, max_y)) = region;
    let (left_max, right_min) = crate::app_drawing_sheet::two_band_split(region);
    assert_eq!(
        clip_bounds(&sheet.viewports[0].clip),
        ((min_x, min_y), (left_max, max_y)),
        "left band unchanged"
    );
    assert_eq!(
        clip_bounds(&sheet.viewports[1].clip),
        ((right_min, min_y), (max_x, max_y)),
        "right band unchanged"
    );
    let ref_sheet = drawing(&ref_app)
        .layout(layout_id)
        .expect("reference sheet");
    assert_same_matrix(
        sheet.viewports[0].model_to_paper.matrix,
        ref_sheet.viewports[0].model_to_paper.matrix,
        "top viewport ignores ROTATE",
    );
    let expected = crate::app_drawing_view::fit_transform_scaled(
        point3(rotated.0 .0, rotated.0 .1, 0.0),
        point3(rotated.1 .0, rotated.1 .1, 0.0),
        (right_min, min_y),
        (max_x, max_y),
        1.0,
    );
    assert_same_matrix(
        sheet.viewports[1].model_to_paper.matrix,
        expected.matrix,
        "side viewport fits the combined rotated bounds",
    );
    let transform = viewport_transform(&app, &session, 1);
    let ([px0, py0], [px1, py1]) = transform.paper_bounds();
    for name in ["VIEW_FRONT", "VIEW_HIDDEN_FRONT"] {
        for entity in layer_entities(drawing(&app), name) {
            let SemanticGeometry::Line { start, end } = &entity.geometry else {
                panic!("{name}: expected LINE");
            };
            for point in [start, end] {
                let paper = transform.model_to_paper(point3(point.x, point.y, 0.0));
                assert!(
                    paper.x >= px0 - 1e-6
                        && paper.x <= px1 + 1e-6
                        && paper.y >= py0 - 1e-6
                        && paper.y <= py1 + 1e-6,
                    "{name}: rotated copy point {paper:?} outside clip"
                );
            }
        }
    }

    // One undo removes the whole hidden view and redo restores it exactly.
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(!has_layer(&app, "VIEW_FRONT"));
    assert!(!has_layer(&app, "VIEW_HIDDEN_FRONT"));
    assert_eq!(
        drawing(&app)
            .layout(layout_id)
            .expect("sheet after undo")
            .viewports
            .len(),
        1
    );
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert_eq!(layer_entities(drawing(&app), "VIEW_FRONT").len(), 5);
    assert_eq!(layer_entities(drawing(&app), "VIEW_HIDDEN_FRONT").len(), 4);
    assert_eq!(
        drawing(&app)
            .layout(layout_id)
            .expect("sheet after redo")
            .viewports
            .len(),
        2
    );
    assert_eq!(
        app.drawing_view_rotations
            .get(&(DocumentId(1), layout_id, visible_layer_id))
            .copied(),
        Some((degrees, center)),
        "redo restores the view under the same keyed record"
    );
}

#[test]
fn hidden_rotate_30_and_45_transform_every_pair_copy_exactly() {
    for (direction, degrees, expected_center) in
        [("FRONT", 30.0, (15.0, 5.0)), ("RIGHT", 45.0, (5.0, 5.0))]
    {
        let (mut ref_app, mut ref_session) = make_hidden_rotation_app(hidden_fixture());
        run_hidden_rotated(&mut ref_app, &mut ref_session, direction, 1.0, None)
            .unwrap_or_else(|error| panic!("{direction} reference: {error}"));
        let visible_name = format!("VIEW_{direction}");
        let hidden_name = format!("VIEW_HIDDEN_{direction}");
        let ref_visible = layer_entities(drawing(&ref_app), &visible_name);
        let ref_hidden = layer_entities(drawing(&ref_app), &hidden_name);
        let mut ref_all = ref_visible.clone();
        ref_all.extend(ref_hidden.clone());
        let (min, max) =
            crate::app_drawing_view::bounds_of(&ref_all).expect("combined pre-rotation bounds");
        let center = ((min.x + max.x) * 0.5, (min.y + max.y) * 0.5);
        assert_eq!(center, expected_center, "{direction}: combined centre");
        let rotated = rotated_bounds(&ref_all, center, degrees);

        let (mut app, mut session) = make_hidden_rotation_app(hidden_fixture());
        run_hidden_rotated(&mut app, &mut session, direction, 1.0, Some(degrees))
            .unwrap_or_else(|error| panic!("{direction} ROTATE {degrees}: {error}"));
        assert_pair_rotated(
            &ref_visible,
            &layer_entities(drawing(&app), &visible_name),
            center,
            degrees,
            &visible_name,
        );
        assert_pair_rotated(
            &ref_hidden,
            &layer_entities(drawing(&app), &hidden_name),
            center,
            degrees,
            &hidden_name,
        );
        let layout_id = active_layout(&session);
        let visible_layer_id = layer_id(&app, &visible_name);
        assert_eq!(
            app.drawing_view_rotations
                .get(&(DocumentId(1), layout_id, visible_layer_id))
                .copied(),
            Some((degrees, center)),
            "{direction}: record"
        );
        let sheet = drawing(&app).layout(layout_id).expect("sheet");
        let region = crate::app_drawing_sheet::layout_view_region(drawing(&app), layout_id);
        let ((_min_x, min_y), (max_x, max_y)) = region;
        let (_left_max, right_min) = crate::app_drawing_sheet::two_band_split(region);
        let expected = crate::app_drawing_view::fit_transform_scaled(
            point3(rotated.0 .0, rotated.0 .1, 0.0),
            point3(rotated.1 .0, rotated.1 .1, 0.0),
            (right_min, min_y),
            (max_x, max_y),
            1.0,
        );
        assert_same_matrix(
            sheet.viewports[1].model_to_paper.matrix,
            expected.matrix,
            &format!("{direction}: side viewport fit"),
        );
        assert_eq!(
            clip_bounds(&sheet.viewports[1].clip),
            ((right_min, min_y), (max_x, max_y)),
            "{direction}: right clip"
        );
        assert_eq!(
            layer_entities(drawing(&app), "VIEW_TOP"),
            layer_entities(drawing(&ref_app), "VIEW_TOP"),
            "{direction}: VIEW_TOP unchanged"
        );
    }
}

#[test]
fn hidden_rotate_with_scale_keeps_the_copies_and_scales_only_the_side_viewport() {
    let (mut app1, mut session1) = make_hidden_rotation_app(hidden_fixture());
    run_hidden_rotated(&mut app1, &mut session1, "FRONT", 1.0, Some(30.0))
        .expect("FRONT HIDDEN SCALE 1 ROTATE 30");
    let (mut app2, mut session2) = make_hidden_rotation_app(hidden_fixture());
    run_hidden_rotated(&mut app2, &mut session2, "FRONT", 2.0, Some(30.0))
        .expect("FRONT HIDDEN SCALE 2 ROTATE 30");

    for name in ["VIEW_TOP", "VIEW_FRONT", "VIEW_HIDDEN_FRONT"] {
        assert_eq!(
            layer_entities(drawing(&app1), name),
            layer_entities(drawing(&app2), name),
            "{name}: SCALE never changes the copy rows"
        );
    }
    let layout1 = active_layout(&session1);
    let layout2 = active_layout(&session2);
    assert_eq!(
        app1.drawing_view_rotations
            .get(&(DocumentId(1), layout1, layer_id(&app1, "VIEW_FRONT")))
            .copied(),
        Some((30.0, (15.0, 5.0)))
    );
    assert_eq!(
        app2.drawing_view_rotations
            .get(&(DocumentId(1), layout2, layer_id(&app2, "VIEW_FRONT")))
            .copied(),
        Some((30.0, (15.0, 5.0))),
        "SCALE does not change the recorded pre-rotation centre"
    );
    let sheet1 = drawing(&app1).layout(layout1).expect("sheet1");
    let sheet2 = drawing(&app2).layout(layout2).expect("sheet2");
    assert!(
        close(
            sheet2.viewports[1].model_to_paper.matrix[0][0],
            sheet1.viewports[1].model_to_paper.matrix[0][0] / 2.0
        ) && close(
            sheet2.viewports[1].model_to_paper.matrix[1][1],
            sheet1.viewports[1].model_to_paper.matrix[1][1] / 2.0
        ),
        "SCALE 2 halves both axes of the rotated side viewport"
    );
    assert_same_matrix(
        sheet1.viewports[0].model_to_paper.matrix,
        sheet2.viewports[0].model_to_paper.matrix,
        "the top viewport ignores SCALE and ROTATE",
    );
}
