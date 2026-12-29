
#[test]
fn iso_tilted_ellipse_writes_true_major_diameter_at_projected_svd_position() {
    assert_tilted_ellipse_dimension(
        "ISO",
        vec![ellipse(
            10,
            p3(0.0, 0.0, 0.0),
            p3(0.0, 0.0, 1.0),
            p3(10.0, 0.0, 0.0),
            0.5,
            0.0,
            TAU,
        )],
        "Ø20.00",
    );
}

#[test]
fn dimetric_and_trimetric_tilted_ellipses_use_the_same_svd_rule() {
    for direction in ["DIMETRIC", "TRIMETRIC"] {
        assert_tilted_ellipse_dimension(
            direction,
            vec![ellipse(
                10,
                p3(0.0, 0.0, 0.0),
                p3(0.0, 0.0, 1.0),
                p3(10.0, 0.0, 0.0),
                0.5,
                0.0,
                TAU,
            )],
            "Ø20.00",
        );
    }
}

#[test]
fn facing_ellipse_keeps_the_old_major_axis_path() {
    // Top view (first supported viewport, identity rotation): an XY ellipse
    // faces the view.
    let (mut app, mut session) = app_with_model(vec![ellipse(
        10,
        p3(50.0, 40.0, 0.0),
        p3(0.0, 0.0, 1.0),
        p3(10.0, 0.0, 0.0),
        0.5,
        0.0,
        TAU,
    )]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let top = viewport_transform(&app, &session, 0);
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(outcome.objects.len(), 2);
    let written = written_entities(&app, &outcome);
    assert_eq!(written_texts(&written), vec!["Ø20.00".to_string()]);
    let (rim, anchor) =
        expected_facing_ellipse_leader(None, &top, p3(50.0, 40.0, 0.0), p3(10.0, 0.0, 0.0), None);
    assert_has_line(&written, rim, anchor, "facing top ellipse leader");
    assert_has_text(&written, "Ø20.00", anchor, "facing top ellipse value");

    // FRONT view: an XZ ellipse (normal ±Y) faces the view.
    let (mut app, mut session) = app_with_model(vec![ellipse(
        10,
        p3(0.0, 0.0, 10.0),
        p3(0.0, 1.0, 0.0),
        p3(10.0, 0.0, 0.0),
        0.5,
        0.0,
        TAU,
    )]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    select(&app, &mut session, "VIEW_FRONT");
    let front = viewport_transform(&app, &session, 1);
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(outcome.objects.len(), 2);
    let written = written_entities(&app, &outcome);
    assert_eq!(written_texts(&written), vec!["Ø20.00".to_string()]);
    let (rim, anchor) = expected_facing_ellipse_leader(
        Some("FRONT"),
        &front,
        p3(0.0, 0.0, 10.0),
        p3(10.0, 0.0, 0.0),
        None,
    );
    assert_has_line(&written, rim, anchor, "facing front ellipse leader");
    assert_has_text(&written, "Ø20.00", anchor, "facing front ellipse value");
}

#[test]
fn iso_skips_partial_elliptical_arc_but_keeps_the_full_ellipse() {
    let (mut app, mut session) = app_with_model(vec![
        ellipse(
            10,
            p3(0.0, 0.0, 0.0),
            p3(0.0, 0.0, 1.0),
            p3(10.0, 0.0, 0.0),
            0.5,
            0.0,
            TAU,
        ),
        ellipse(
            11,
            p3(20.0, 0.0, 0.0),
            p3(0.0, 0.0, 1.0),
            p3(10.0, 0.0, 0.0),
            0.5,
            0.0,
            std::f64::consts::FRAC_PI_2,
        ),
    ]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "ISO");
    select(&app, &mut session, "VIEW_ISO");
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(
        outcome.objects.len(),
        2,
        "only the full ellipse yields a leader line and value text"
    );
    let written = written_entities(&app, &outcome);
    assert_eq!(written_texts(&written), vec!["Ø20.00".to_string()]);
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("wrote 1 dimension(s)"),
        "{}",
        outcome.diagnostics[0].message
    );

    // A lone partial arc in a tilted view leaves nothing to dimension.
    let (mut app, mut session) = app_with_model(vec![ellipse(
        11,
        p3(0.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        p3(10.0, 0.0, 0.0),
        0.5,
        0.0,
        std::f64::consts::FRAC_PI_2,
    )]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "ISO");
    select(&app, &mut session, "VIEW_ISO");
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let error = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect_err("a partial elliptical arc in a tilted view is skipped");
    let text = format!("{error}");
    assert!(text.contains("drawitem.nothing"), "{text}");
    assert!(
        text.contains("no visible model geometry to dimension"),
        "{text}"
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
    assert!(
        !paper_texts(&app).iter().any(|text| text.starts_with('Ø')),
        "no major-diameter text for a partial elliptical arc"
    );
}

#[test]
fn side_on_ellipse_is_skipped_and_degenerate_tilted_ones_do_not_write() {
    // FRONT view of an XY full ellipse: its normal has no view-depth
    // component, so the projected image is a line segment and the ellipse is
    // skipped.
    let (mut app, mut session) = app_with_model(vec![ellipse(
        10,
        p3(0.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        p3(10.0, 0.0, 0.0),
        0.5,
        0.0,
        TAU,
    )]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    select(&app, &mut session, "VIEW_FRONT");
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let error = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect_err("an edge-on XY ellipse leaves nothing to dimension");
    let text = format!("{error}");
    assert!(text.contains("drawitem.nothing"), "{text}");
    assert!(
        text.contains("no visible model geometry to dimension"),
        "{text}"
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

    // ISO view: only the valid full ellipse is dimensioned; the zero-ratio,
    // out-of-range-ratio and non-finite-ratio ellipses are skipped item by
    // item without aborting the command.
    let (mut app, mut session) = app_with_model(vec![
        ellipse(
            10,
            p3(0.0, 0.0, 0.0),
            p3(0.0, 0.0, 1.0),
            p3(10.0, 0.0, 0.0),
            0.5,
            0.0,
            TAU,
        ),
        ellipse(
            11,
            p3(30.0, 0.0, 0.0),
            p3(0.0, 0.0, 1.0),
            p3(10.0, 0.0, 0.0),
            0.0,
            0.0,
            TAU,
        ),
        ellipse(
            12,
            p3(0.0, 30.0, 0.0),
            p3(0.0, 0.0, 1.0),
            p3(10.0, 0.0, 0.0),
            1.5,
            0.0,
            TAU,
        ),
        ellipse(
            13,
            p3(-30.0, 0.0, 0.0),
            p3(0.0, 0.0, 1.0),
            p3(10.0, 0.0, 0.0),
            f64::NAN,
            0.0,
            TAU,
        ),
    ]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "ISO");
    select(&app, &mut session, "VIEW_ISO");
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(outcome.objects.len(), 2, "only the valid full ellipse");
    let written = written_entities(&app, &outcome);
    assert_eq!(written_texts(&written), vec!["Ø20.00".to_string()]);
}

#[test]
fn iso_rotated_tilted_ellipse_with_extra_view_rotation_aligns() {
    let (mut app, mut session) = app_with_model(vec![ellipse(
        10,
        p3(0.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        p3(10.0, 0.0, 0.0),
        0.5,
        0.0,
        TAU,
    )]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview_rotated(&mut app, &mut session, "ISO", Some(30.0));
    let extra = rotation_record(&app, &session, "VIEW_ISO").expect("rotation record");
    assert_eq!(extra.0, 30.0);
    select(&app, &mut session, "VIEW_ISO");
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(outcome.objects.len(), 2, "ellipse leader + text");
    let written = written_entities(&app, &outcome);
    assert_eq!(written_texts(&written), vec!["Ø20.00".to_string()]);
    let iso = viewport_transform(&app, &session, 1);
    let (rim, anchor) = expected_tilted_ellipse_leader(
        "ISO",
        &iso,
        p3(0.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        p3(10.0, 0.0, 0.0),
        0.5,
        Some(extra),
    );
    assert_has_line(&written, rim, anchor, "rotated iso tilted ellipse leader");
    assert_has_text(
        &written,
        "Ø20.00",
        anchor,
        "rotated iso tilted ellipse value",
    );
    let (unrotated_rim, unrotated_anchor) = expected_tilted_ellipse_leader(
        "ISO",
        &iso,
        p3(0.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        p3(10.0, 0.0, 0.0),
        0.5,
        None,
    );
    assert!(
        !written
            .iter()
            .any(|entity| line_matches(entity, unrotated_rim, unrotated_anchor)),
        "the rotated output must not use the unrotated projection"
    );
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 1 dimension(s)"),
        "{}",
        diagnostic.message
    );
}

#[test]
fn drawsmartdim_facing_ellipse_keeps_old_output_and_off_plane_error() {
    // Facing model ellipse: the old major-axis path and diameter text.
    let (mut app, mut session) = app_with_model(vec![ellipse(
        20,
        p3(60.0, 35.0, 0.0),
        p3(0.0, 0.0, 1.0),
        p3(30.0, 0.0, 0.0),
        0.5,
        0.0,
        TAU,
    )]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    session.selection.replace([SelectionRef {
        document: DocumentId(1),
        entity: EntityId(20),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let viewport = viewport_transform(&app, &session, 0);
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
    assert_eq!(outcome.objects.len(), 2);
    let written = written_entities(&app, &outcome);
    assert_eq!(written_texts(&written), vec!["Ø60.00".to_string()]);
    let (rim, anchor) = expected_facing_ellipse_leader(
        None,
        &viewport,
        p3(60.0, 35.0, 0.0),
        p3(30.0, 0.0, 0.0),
        None,
    );
    assert_has_line(&written, rim, anchor, "smart dim facing ellipse leader");
    assert_has_text(&written, "Ø60.00", anchor, "smart dim facing ellipse value");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("major diameter 60.00"),
        "{}",
        outcome.diagnostics[0].message
    );

    // Edge-on model ellipse (normal +X in the top view): the old
    // `drawsmartdim.not_in_view` refusal is unchanged; a non-edge-on tilted
    // ellipse now takes the projected SVD path (see
    // `smart_dim_tilted_ellipse.rs`).
    let (mut app, mut session) = app_with_model(vec![ellipse(
        20,
        p3(60.0, 35.0, 0.0),
        p3(1.0, 0.0, 0.0),
        p3(30.0, 0.0, 0.0),
        0.5,
        0.0,
        TAU,
    )]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    session.selection.replace([SelectionRef {
        document: DocumentId(1),
        entity: EntityId(20),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("an off-plane ellipse does not face the view");
    assert!(
        format!("{error}").contains("drawsmartdim.not_in_view"),
        "{error}"
    );
}
