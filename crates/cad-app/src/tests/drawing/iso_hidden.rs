
fn hidden_payload(direction: &str, scale: f64, rotate: Option<f64>) -> CommandPayload {
    CommandPayload::DrawingView(crate::DrawingViewInput {
        direction: direction.into(),
        scale,
        rotate,
        hidden: true,
    })
}

fn plain_payload(direction: &str, scale: f64) -> CommandPayload {
    CommandPayload::DrawingView(crate::DrawingViewInput {
        direction: direction.into(),
        scale,
        rotate: None,
        hidden: false,
    })
}

fn run_hidden(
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
        hidden_payload(direction, scale, rotate),
    )
}

fn layer_named(app: &Application, name: &str) -> bool {
    drawing(app).layers().any(|layer| layer.name == name)
}

#[test]
fn iso_hidden_creates_paired_layers_dashed_linetype_and_flat_rows() {
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    let revision_before = drawing(&app).revision();
    let layers_before = drawing(&app).layers().count();
    let outcome = run_hidden(&mut app, &mut session, "ISO", 1.0, None).expect("ISO HIDDEN");
    assert_eq!(drawing(&app).revision(), Revision(revision_before.0 + 1));
    assert_eq!(drawing(&app).layers().count(), layers_before + 3);
    let hidden_diag = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "drawing.view_hidden_created")
        .unwrap_or_else(|| panic!("missing diagnostic: {:?}", outcome.diagnostics));
    assert!(hidden_diag.message.contains("DRAWVIEW ISO HIDDEN"));
    assert!(hidden_diag.message.contains("VIEW_ISO/VIEW_HIDDEN_ISO"));
    assert!(
        !outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "drawing.view_created"),
        "the hidden view reports its own diagnostic code"
    );

    assert!(layer_named(&app, "VIEW_TOP"));
    assert!(layer_named(&app, "VIEW_ISO"));
    assert!(layer_named(&app, "VIEW_HIDDEN_ISO"));
    let visible_layer = layer_id(&app, "VIEW_ISO");
    let hidden_layer = layer_id(&app, "VIEW_HIDDEN_ISO");
    let top_layer = layer_id(&app, "VIEW_TOP");
    let dashed: Vec<&cad_db::LineType> = drawing(&app)
        .linetypes()
        .filter(|linetype| linetype.name.eq_ignore_ascii_case("DASHED"))
        .collect();
    assert_eq!(dashed.len(), 1, "the hidden view creates one DASHED row");
    assert_eq!(dashed[0].name, "DASHED");
    assert_eq!(dashed[0].pattern.elements, vec![0.5, -0.25]);
    assert_eq!(dashed[0].pattern.cycle, 0.75);
    assert!(!dashed[0].complex);
    assert_eq!(
        drawing(&app).layer_attributes(hidden_layer).linetype,
        "DASHED",
        "the hidden layer references the DASHED row"
    );
    assert_eq!(
        drawing(&app).layer_attributes(visible_layer).linetype,
        "Continuous",
        "the visible layer keeps the drawing default"
    );

    let visible = layer_entities(drawing(&app), "VIEW_ISO");
    let hidden = layer_entities(drawing(&app), "VIEW_HIDDEN_ISO");
    assert!(!visible.is_empty(), "ISO visible rows");
    assert!(!hidden.is_empty(), "ISO hidden rows");
    assert!(
        visible.len() + hidden.len() >= 13,
        "box edges plus the model line survive projection"
    );
    for (rows, layer, base_order) in [
        (&visible, visible_layer, 1000i64),
        (&hidden, hidden_layer, 900i64),
    ] {
        for (index, row) in rows.iter().enumerate() {
            let SemanticGeometry::Line { start, end } = &row.geometry else {
                panic!("expected LINE, got {:?}", row.geometry);
            };
            assert!(close(start.z, 0.0) && close(end.z, 0.0), "flat z=0");
            assert_eq!(row.layer, layer, "layer");
            assert_eq!(row.space, SpaceId::Model, "model space");
            assert_eq!(row.object.type_key, "AcDbLine", "type_key");
            assert_eq!(row.object.revision, Revision(0), "copy revision");
            assert_eq!(row.draw_order, base_order + index as i64, "draw_order");
        }
    }

    let layout = first_layout(&app);
    assert_eq!(layout.viewports.len(), 2);
    assert!(!frozen(&layout.viewports[0], top_layer));
    assert!(frozen(&layout.viewports[0], visible_layer));
    assert!(frozen(&layout.viewports[0], hidden_layer));
    assert!(frozen(&layout.viewports[1], top_layer));
    assert!(!frozen(&layout.viewports[1], visible_layer));
    assert!(!frozen(&layout.viewports[1], hidden_layer));

    // The first HIDDEN view still writes VIEW_TOP through the old exact path.
    let (mut plain_app, mut plain_session) = sheet_app(hidden_fixture());
    make_sheet(&mut plain_app, &mut plain_session);
    run(
        &mut plain_app,
        &mut plain_session,
        CommandId::DrawView,
        plain_payload("ISO", 1.0),
    )
    .expect("plain ISO");
    let top = layer_entities(drawing(&app), "VIEW_TOP");
    let plain_top = layer_entities(drawing(&plain_app), "VIEW_TOP");
    assert_eq!(top.len(), plain_top.len(), "VIEW_TOP row count");
    for (got, want) in top.iter().zip(plain_top.iter()) {
        assert_eq!(got.geometry, want.geometry, "VIEW_TOP geometry");
        assert_eq!(got.draw_order, want.draw_order, "VIEW_TOP draw_order");
        assert_eq!(got.space, want.space, "VIEW_TOP space");
        assert_eq!(
            got.object.type_key, want.object.type_key,
            "VIEW_TOP type_key"
        );
    }

    // One undo removes the whole hidden view (including DASHED); redo restores.
    let visible_count = visible.len();
    let hidden_count = hidden.len();
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(!layer_named(&app, "VIEW_ISO"));
    assert!(!layer_named(&app, "VIEW_HIDDEN_ISO"));
    assert_eq!(first_layout(&app).viewports.len(), 1);
    assert!(
        drawing(&app)
            .linetypes()
            .all(|linetype| !linetype.name.eq_ignore_ascii_case("DASHED")),
        "one undo also removes the DASHED row"
    );
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert_eq!(
        layer_entities(drawing(&app), "VIEW_ISO").len(),
        visible_count
    );
    assert_eq!(
        layer_entities(drawing(&app), "VIEW_HIDDEN_ISO").len(),
        hidden_count
    );
    assert_eq!(first_layout(&app).viewports.len(), 2);
    assert_eq!(
        drawing(&app)
            .linetypes()
            .filter(|linetype| linetype.name.eq_ignore_ascii_case("DASHED"))
            .count(),
        1,
        "redo restores the DASHED row"
    );
}

#[test]
fn axonometric_hidden_geometry_matches_plain_drawview_projection() {
    let fixture = vec![entity(
        1,
        "AcDbLine",
        line_geometry((0.0, 0.0, 0.0), (10.0, 20.0, 30.0)),
        1,
    )];
    for direction in ["ISO", "DIMETRIC", "TRIMETRIC"] {
        let (mut plain_app, mut plain_session) = sheet_app(fixture.clone());
        make_sheet(&mut plain_app, &mut plain_session);
        run(
            &mut plain_app,
            &mut plain_session,
            CommandId::DrawView,
            plain_payload(direction, 1.0),
        )
        .unwrap_or_else(|error| panic!("plain {direction}: {error}"));
        let plain_side = layer_entities(drawing(&plain_app), &format!("VIEW_{direction}"));
        assert_eq!(plain_side.len(), 1, "{direction}: plain side copy");

        let (mut app, mut session) = sheet_app(fixture.clone());
        make_sheet(&mut app, &mut session);
        let outcome = run_hidden(&mut app, &mut session, direction, 1.0, None)
            .unwrap_or_else(|error| panic!("{direction} HIDDEN: {error}"));
        assert!(
            outcome.diagnostics[0]
                .message
                .contains(&format!("DRAWVIEW {direction} HIDDEN")),
            "{}",
            outcome.diagnostics[0].message
        );
        let visible = layer_entities(drawing(&app), &format!("VIEW_{direction}"));
        let hidden = layer_entities(drawing(&app), &format!("VIEW_HIDDEN_{direction}"));
        assert_eq!(visible.len(), 1, "{direction}: one visible run");
        assert!(hidden.is_empty(), "{direction}: no occluders");
        let SemanticGeometry::Line { start: ps, end: pe } = &plain_side[0].geometry else {
            panic!("plain {direction} copy is a LINE");
        };
        let SemanticGeometry::Line { start: hs, end: he } = &visible[0].geometry else {
            panic!("hidden {direction} visible run is a LINE");
        };
        assert!(
            segment_close(
                (ps.x, ps.y, 0.0),
                (pe.x, pe.y, 0.0),
                (hs.x, hs.y, 0.0),
                (he.x, he.y, 0.0),
            ),
            "{direction}: HIDDEN visible run matches plain DRAWVIEW projection"
        );
        let plain_layout = first_layout(&plain_app);
        let hidden_layout = first_layout(&app);
        assert_eq!(plain_layout.viewports.len(), 2);
        assert_eq!(hidden_layout.viewports.len(), 2);
        for row in 0..4 {
            for column in 0..4 {
                assert!(
                    close(
                        plain_layout.viewports[1].model_to_paper.matrix[row][column],
                        hidden_layout.viewports[1].model_to_paper.matrix[row][column],
                    ),
                    "{direction}: side fit matrix [{row}][{column}]"
                );
            }
        }
        assert_eq!(
            clip_bounds(&plain_layout.viewports[1].clip),
            clip_bounds(&hidden_layout.viewports[1].clip),
            "{direction}: side clip"
        );
    }
}

#[test]
fn axonometric_hidden_box_bounds_follow_the_projected_corners() {
    for direction in ["ISO", "DIMETRIC", "TRIMETRIC"] {
        let (mut app, mut session) = sheet_app(box_only_fixture());
        make_sheet(&mut app, &mut session);
        let outcome = run_hidden(&mut app, &mut session, direction, 1.0, None)
            .unwrap_or_else(|error| panic!("{direction} HIDDEN: {error}"));
        assert_eq!(outcome.diagnostics[0].code, "drawing.view_hidden_created");
        let visible = layer_entities(drawing(&app), &format!("VIEW_{direction}"));
        let hidden = layer_entities(drawing(&app), &format!("VIEW_HIDDEN_{direction}"));
        assert!(!visible.is_empty(), "{direction}: visible box edges");
        assert!(!hidden.is_empty(), "{direction}: hidden box edges");
        let rows = pair_entities(&app, direction);
        let (min, max) = bounds_of_rows(&rows);
        let (want_min, want_max) = projected_bounds(&box_points(), direction);
        assert!(
            close(min.x, want_min.x)
                && close(min.y, want_min.y)
                && close(max.x, want_max.x)
                && close(max.y, want_max.y),
            "{direction}: box bounds got ({min:?}, {max:?}), want ({want_min:?}, {want_max:?})"
        );
    }
}

#[test]
fn iso_hidden_scale_and_rotate_transform_both_layers_and_refit() {
    let (mut base_app, mut base_session) = sheet_app(hidden_fixture());
    make_sheet(&mut base_app, &mut base_session);
    run_hidden(&mut base_app, &mut base_session, "ISO", 1.0, None).expect("ISO HIDDEN base");

    let (mut rot_app, mut rot_session) = sheet_app(hidden_fixture());
    make_sheet(&mut rot_app, &mut rot_session);
    run_hidden(&mut rot_app, &mut rot_session, "ISO", 1.0, Some(30.0))
        .expect("ISO HIDDEN ROTATE 30");
    let (mut scaled_app, mut scaled_session) = sheet_app(hidden_fixture());
    make_sheet(&mut scaled_app, &mut scaled_session);
    run_hidden(&mut scaled_app, &mut scaled_session, "ISO", 2.0, Some(30.0))
        .expect("ISO HIDDEN SCALE 2 ROTATE 30");

    let (min, max) = bounds_of_rows(&pair_entities(&base_app, "ISO"));
    let center = ((min.x + max.x) * 0.5, (min.y + max.y) * 0.5);
    let expected_center = fixture_center("ISO");
    assert!(
        close(center.0, expected_center.0) && close(center.1, expected_center.1),
        "combined pre-rotation centre: got {center:?}, want {expected_center:?}"
    );
    let layout = active_layout(&rot_session);
    let visible_layer = layer_id(&rot_app, "VIEW_ISO");
    let hidden_layer = layer_id(&rot_app, "VIEW_HIDDEN_ISO");
    assert_record(
        &rot_app,
        DocumentId(1),
        layout,
        visible_layer,
        (30.0, center),
    );
    assert!(
        !rot_app
            .drawing_view_rotations
            .contains_key(&(DocumentId(1), layout, hidden_layer)),
        "hidden layer has no rotation record"
    );

    let rotation = rotation_transform(30.0, center);
    for base_row in pair_entities(&base_app, "ISO") {
        let rotated_row = drawing(&rot_app)
            .entity(base_row.id)
            .unwrap_or_else(|| panic!("rotated row {:?}", base_row.id));
        let expected =
            cad_db::transform_geometry(&base_row.geometry, &rotation).expect("expected rotation");
        assert_eq!(
            rotated_row.geometry, expected,
            "both layers rotate about the combined centre"
        );
        let scaled_row = drawing(&scaled_app)
            .entity(base_row.id)
            .unwrap_or_else(|| panic!("scaled row {:?}", base_row.id));
        assert_eq!(
            scaled_row.geometry, rotated_row.geometry,
            "SCALE does not change the rotated copy geometry"
        );
    }
    let rotated_layout = first_layout(&rot_app);
    let scaled_layout = first_layout(&scaled_app);
    for row in 0..2 {
        assert!(
            close(
                scaled_layout.viewports[1].model_to_paper.matrix[row][row],
                rotated_layout.viewports[1].model_to_paper.matrix[row][row] / 2.0,
            ),
            "SCALE 2 halves side fit diagonal [{row}]"
        );
        for column in 0..4 {
            assert!(
                close(
                    scaled_layout.viewports[0].model_to_paper.matrix[row][column],
                    rotated_layout.viewports[0].model_to_paper.matrix[row][column],
                ),
                "top viewport is not scaled [{row}][{column}]"
            );
        }
    }
    let base_layout = first_layout(&base_app);
    for row in 0..4 {
        for column in 0..4 {
            assert!(
                close(
                    base_layout.viewports[0].model_to_paper.matrix[row][column],
                    rotated_layout.viewports[0].model_to_paper.matrix[row][column],
                ),
                "ROTATE does not change VIEW_TOP [{row}][{column}]"
            );
        }
    }
}

#[test]
fn axonometric_hidden_appends_with_plain_and_hidden_views() {
    // Plain ISO first, then FRONT HIDDEN.
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        plain_payload("ISO", 1.0),
    )
    .expect("plain ISO");
    let iso_before = layer_entities(drawing(&app), "VIEW_ISO");
    let outcome = run_hidden(&mut app, &mut session, "FRONT", 1.0, None).expect("FRONT HIDDEN");
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_hidden_created");
    assert!(outcome.diagnostics[0]
        .message
        .contains("DRAWVIEW FRONT HIDDEN"));
    assert_eq!(first_layout(&app).viewports.len(), 3);
    assert_eq!(
        layer_entities(drawing(&app), "VIEW_ISO"),
        iso_before,
        "the old plain ISO layer stays untouched"
    );
    let top = layer_id(&app, "VIEW_TOP");
    let iso = layer_id(&app, "VIEW_ISO");
    let front = layer_id(&app, "VIEW_FRONT");
    let front_hidden = layer_id(&app, "VIEW_HIDDEN_FRONT");
    let layout = first_layout(&app);
    let region =
        crate::app_drawing_sheet::layout_view_region(drawing(&app), active_layout(&session));
    let clips = crate::app_drawing_sheet::projected_view_clips(region, 3);
    for (index, (viewport, clip)) in layout.viewports.iter().zip(clips.iter()).enumerate() {
        assert_eq!(clip_bounds(&viewport.clip), *clip, "band clip {index}");
    }
    assert!(!frozen(&layout.viewports[0], top));
    assert!(frozen(&layout.viewports[0], iso));
    assert!(frozen(&layout.viewports[0], front));
    assert!(frozen(&layout.viewports[0], front_hidden));
    assert!(!frozen(&layout.viewports[1], iso));
    assert!(frozen(&layout.viewports[1], top));
    assert!(frozen(&layout.viewports[1], front));
    assert!(frozen(&layout.viewports[1], front_hidden));
    assert!(frozen(&layout.viewports[2], top));
    assert!(frozen(&layout.viewports[2], iso));
    assert!(!frozen(&layout.viewports[2], front));
    assert!(!frozen(&layout.viewports[2], front_hidden));

    // FRONT HIDDEN first, then ISO HIDDEN.
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    run_hidden(&mut app, &mut session, "FRONT", 1.0, None).expect("FRONT HIDDEN");
    let front_before = layer_entities(drawing(&app), "VIEW_FRONT");
    let front_hidden_before = layer_entities(drawing(&app), "VIEW_HIDDEN_FRONT");
    let outcome = run_hidden(&mut app, &mut session, "ISO", 1.0, None).expect("ISO HIDDEN");
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_hidden_created");
    assert!(outcome.diagnostics[0]
        .message
        .contains("DRAWVIEW ISO HIDDEN"));
    assert!(layer_named(&app, "VIEW_HIDDEN_ISO"));
    assert_eq!(first_layout(&app).viewports.len(), 3);
    assert_eq!(
        layer_entities(drawing(&app), "VIEW_FRONT"),
        front_before,
        "old front visible layer stays untouched"
    );
    assert_eq!(
        layer_entities(drawing(&app), "VIEW_HIDDEN_FRONT"),
        front_hidden_before,
        "old front hidden layer stays untouched"
    );
    let top = layer_id(&app, "VIEW_TOP");
    let front = layer_id(&app, "VIEW_FRONT");
    let front_hidden = layer_id(&app, "VIEW_HIDDEN_FRONT");
    let iso = layer_id(&app, "VIEW_ISO");
    let iso_hidden = layer_id(&app, "VIEW_HIDDEN_ISO");
    let layout = first_layout(&app);
    assert!(!frozen(&layout.viewports[0], top));
    assert!(frozen(&layout.viewports[0], iso));
    assert!(frozen(&layout.viewports[0], iso_hidden));
    assert!(!frozen(&layout.viewports[1], front));
    assert!(!frozen(&layout.viewports[1], front_hidden));
    assert!(frozen(&layout.viewports[1], iso));
    assert!(frozen(&layout.viewports[1], iso_hidden));
    assert!(frozen(&layout.viewports[2], top));
    assert!(frozen(&layout.viewports[2], front));
    assert!(frozen(&layout.viewports[2], front_hidden));
    assert!(!frozen(&layout.viewports[2], iso));
    assert!(!frozen(&layout.viewports[2], iso_hidden));
}

#[test]
fn four_side_views_with_axonometric_hidden_and_the_fifth_is_refused() {
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    run_hidden(&mut app, &mut session, "FRONT", 1.0, None).expect("FRONT HIDDEN");
    for direction in ["RIGHT", "ISO", "BACK"] {
        run_hidden(&mut app, &mut session, direction, 1.0, None)
            .unwrap_or_else(|error| panic!("{direction} HIDDEN: {error}"));
    }
    assert_eq!(first_layout(&app).viewports.len(), 5, "top + four sides");
    for direction in ["FRONT", "RIGHT", "ISO", "BACK"] {
        assert!(layer_named(&app, &format!("VIEW_{direction}")));
        assert!(layer_named(&app, &format!("VIEW_HIDDEN_{direction}")));
    }
    let revision_before = revision(&app);
    let layers_before = drawing(&app).layers().count();
    let error = run_hidden(&mut app, &mut session, "BOTTOM", 1.0, None)
        .expect_err("a fifth side view is refused");
    assert!(format!("{error}").contains("drawing.view_limit"), "{error}");
    assert_zero_write(&app, revision_before, 5, layers_before);
    let error = run_hidden(&mut app, &mut session, "ISO", 1.0, None)
        .expect_err("a repeated axonometric direction is refused");
    assert!(
        format!("{error}").contains("drawing.view_exists"),
        "{error}"
    );
    assert_zero_write(&app, revision_before, 5, layers_before);
}
