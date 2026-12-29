
#[test]
fn sectionview_beside_a_side_view_keeps_angle_hatch_scale_and_viewscale() {
    let setup = |app: &mut Application, session: &mut SessionState| {
        execute(app, session, CommandId::MakeDrawing);
        drawview(app, session, "FRONT");
    };
    let (mut plain_app, mut plain_session) = section_app();
    setup(&mut plain_app, &mut plain_session);
    cut(
        &mut plain_app,
        &mut plain_session,
        [0.0, 30.0],
        [100.0, 30.0],
    )
    .expect("plain section");
    let plain_rows = section_rows(&plain_app);
    let plain_drawing = plain_app.workspace.documents[&DocumentId(1)]
        .drawing
        .clone();
    let plain_sheet = plain_drawing
        .layout(layout_id(&plain_app))
        .expect("sheet")
        .clone();

    let (mut hatch_app, mut hatch_session) = section_app();
    setup(&mut hatch_app, &mut hatch_session);
    cut_with(
        &mut hatch_app,
        &mut hatch_session,
        [0.0, 30.0],
        [100.0, 30.0],
        Some(30.0),
        Some(2.0),
        None,
    )
    .expect("angled scaled hatch section");
    let hatch_rows = section_rows(&hatch_app);
    assert_ne!(
        hatch_rows, plain_rows,
        "ANGLE and SCALE change the hatch on the two-view path"
    );
    let hatch_drawing = hatch_app.workspace.documents[&DocumentId(1)]
        .drawing
        .clone();
    let hatch_sheet = hatch_drawing
        .layout(layout_id(&hatch_app))
        .expect("sheet")
        .clone();
    assert_eq!(hatch_sheet.viewports[2].clip, plain_sheet.viewports[2].clip);
    assert_eq!(
        hatch_sheet.viewports[2].model_to_paper, plain_sheet.viewports[2].model_to_paper,
        "hatch options never move the section viewport"
    );
    assert_eq!(hatch_sheet.viewports[0], plain_sheet.viewports[0]);
    assert_eq!(hatch_sheet.viewports[1], plain_sheet.viewports[1]);
    assert_eq!(
        section_label(&hatch_app),
        section_label(&plain_app),
        "hatch options never move the section label"
    );

    let (mut scaled_app, mut scaled_session) = section_app();
    setup(&mut scaled_app, &mut scaled_session);
    let outcome = cut_with(
        &mut scaled_app,
        &mut scaled_session,
        [0.0, 30.0],
        [100.0, 30.0],
        Some(30.0),
        Some(2.0),
        Some(2.0),
    )
    .expect("viewscaled section");
    assert_eq!(outcome.diagnostics[0].code, "drawing.section_created");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("hatch 30 deg, scale 2"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert_eq!(
        section_rows(&scaled_app),
        hatch_rows,
        "VIEWSCALE keeps the same section rectangle and hatch rows"
    );
    assert_eq!(section_label(&scaled_app), section_label(&hatch_app));
    let scaled_drawing = scaled_app.workspace.documents[&DocumentId(1)]
        .drawing
        .clone();
    let scaled_sheet = scaled_drawing
        .layout(layout_id(&scaled_app))
        .expect("sheet")
        .clone();
    assert_eq!(scaled_sheet.viewports[0], hatch_sheet.viewports[0]);
    assert_eq!(scaled_sheet.viewports[1], hatch_sheet.viewports[1]);
    assert_eq!(
        scaled_sheet.viewports[2].clip,
        hatch_sheet.viewports[2].clip
    );
    let base = hatch_sheet.viewports[2].model_to_paper;
    let scaled = scaled_sheet.viewports[2].model_to_paper;
    assert_near(
        scaled.matrix[0][0],
        base.matrix[0][0] / 2.0,
        "VIEWSCALE 2 halves the stored x linear part",
    );
    assert_near(
        scaled.matrix[1][1],
        base.matrix[1][1] / 2.0,
        "VIEWSCALE 2 halves the stored y linear part",
    );
    // The scale pivots about the right-bottom band centre (218.5, 90): the
    // pivot maps to the same model point (50, 20) before and after.
    let center = p3(218.5, 90.0, 0.0);
    let base_anchor = base.apply_point(center);
    let scaled_anchor = scaled.apply_point(center);
    assert_near(base_anchor.x, 50.0, "base pivot model x");
    assert_near(base_anchor.y, 20.0, "base pivot model z");
    assert_near(scaled_anchor.x, 50.0, "scaled pivot model x");
    assert_near(scaled_anchor.y, 20.0, "scaled pivot model z");
}

#[test]
fn undo_restores_the_two_viewport_layout_after_a_section_beside_a_side_view() {
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    drawview(&mut app, &mut session, "FRONT");
    let layout = layout_id(&app);
    let before = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let before_sheet = before.layout(layout).expect("sheet").clone();
    let revision = before.revision();
    cut(&mut app, &mut session, [0.0, 30.0], [100.0, 30.0]).expect("section");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(revision.0 + 1)
    );
    execute(&mut app, &mut session, CommandId::Undo);
    let after = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let sheet = after.layout(layout).expect("sheet");
    assert_eq!(sheet.viewports.len(), 2);
    assert_eq!(
        sheet.viewports, before_sheet.viewports,
        "undo restores the parent and projected side viewport clips/transforms/overrides"
    );
    assert_eq!(
        after.revision(),
        Revision(revision.0 + 2),
        "the section command and its undo each bump the revision"
    );
    assert_eq!(after.entities().count(), before.entities().count());
    assert!(!after
        .layers()
        .any(|layer| layer.name.starts_with("SECTION_")));
    assert!(!after
        .layers()
        .any(|layer| layer.name.starts_with("CUTMARK_")));
}

#[test]
fn sectionview_without_a_side_view_keeps_the_historical_a4_bands() {
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let layout = layout_id(&app);
    cut(&mut app, &mut session, [0.0, 30.0], [100.0, 30.0]).expect("section");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let sheet = drawing.layout(layout).expect("sheet");
    assert_eq!(sheet.viewports.len(), 2);
    assert_eq!(
        clip_bounds(&sheet.viewports[0].clip),
        ((30.0, 60.0), (150.0, 190.0))
    );
    assert_eq!(
        clip_bounds(&sheet.viewports[1].clip),
        ((160.0, 60.0), (277.0, 190.0)),
        "the section keeps the full right band without a second view"
    );
    assert_near(
        sheet.viewports[0].model_to_paper.matrix[0][0],
        1.0 / (0.9 * 1.2),
        "parent view scale",
    );
    assert_near(
        sheet.viewports[1].model_to_paper.matrix[0][0],
        1.0 / (0.9 * 1.17),
        "section view scale",
    );
    let center = sheet.viewports[1]
        .model_to_paper
        .apply_point(p3(218.5, 125.0, 0.0));
    assert_near(center.x, 50.0, "section model x centre");
    assert_near(center.y, 20.0, "section model z centre");
    let label = section_label(&app);
    assert_near(label.x, 164.0, "historical label x");
    assert_near(label.y, 193.0, "historical label y");
}
