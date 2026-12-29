
#[test]
fn side_on_circle_and_arc_are_still_skipped() {
    let entities = vec![
        circle(10, p3(0.0, 0.0, 5.0), p3(0.0, 0.0, 1.0), 10.0),
        arc(
            11,
            p3(0.0, 0.0, 10.0),
            p3(0.0, 0.0, 1.0),
            5.0,
            0.0,
            std::f64::consts::FRAC_PI_2,
        ),
    ];
    let (mut app, mut session) = app_with_model(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    select(&app, &mut session, "VIEW_FRONT");
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let error = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect_err("edge-on XY circle and arc leave nothing to dimension");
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
    let texts = paper_texts(&app);
    assert!(!texts.iter().any(|text| text.starts_with('Ø')), "{texts:?}");
    assert!(!texts.iter().any(|text| text.starts_with('R')), "{texts:?}");
}

#[test]
fn iso_tilted_curves_with_extra_view_rotation_align() {
    let entities = vec![
        circle(10, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 1.0), 5.0),
        arc(
            11,
            p3(20.0, 0.0, 0.0),
            p3(0.0, 0.0, 1.0),
            5.0,
            0.0,
            std::f64::consts::FRAC_PI_2,
        ),
    ];
    let (mut app, mut session) = app_with_model(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview_rotated(&mut app, &mut session, "ISO", Some(30.0));
    let extra = rotation_record(&app, &session, "VIEW_ISO").expect("rotation record");
    assert_eq!(extra.0, 30.0);
    select(&app, &mut session, "VIEW_ISO");
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(outcome.objects.len(), 4, "circle and arc leader + text");
    let written = written_entities(&app, &outcome);
    assert_eq!(
        written_texts(&written),
        vec!["R5.00".to_string(), "Ø10.00".to_string()]
    );
    let iso = viewport_transform(&app, &session, 1);
    let (rim, anchor) = expected_tilted_circle_leader(
        "ISO",
        &iso,
        p3(0.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        5.0,
        Some(extra),
    );
    assert_has_line(&written, rim, anchor, "rotated iso tilted circle leader");
    assert_has_text(
        &written,
        "Ø10.00",
        anchor,
        "rotated iso tilted circle value",
    );
    let (mid, arc_anchor) = expected_arc_leader(
        "ISO",
        &iso,
        p3(20.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        5.0,
        0.0,
        std::f64::consts::FRAC_PI_2,
        Some(extra),
    );
    assert_has_line(&written, mid, arc_anchor, "rotated iso tilted arc leader");
    assert_has_text(
        &written,
        "R5.00",
        arc_anchor,
        "rotated iso tilted arc value",
    );
    let (unrotated_rim, unrotated_anchor) =
        expected_tilted_circle_leader("ISO", &iso, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 1.0), 5.0, None);
    assert!(
        !written
            .iter()
            .any(|entity| line_matches(entity, unrotated_rim, unrotated_anchor)),
        "the rotated output must not use the unrotated projection"
    );
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 2 dimension(s)"),
        "{}",
        diagnostic.message
    );
}
