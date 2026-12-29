
#[test]
fn angle_scale_and_viewscale_apply_together() {
    let (base_app, _, base_outcome) = make_section(Some(30.0), Some(2.0), None);
    let (combo_app, _, combo_outcome) = make_section(Some(30.0), Some(2.0), Some(0.5));
    let (angle_only_app, _, _) = make_section(Some(30.0), None, None);
    let (default_app, _, _) = make_section(None, None, None);

    assert_eq!(
        section_rows(&combo_app),
        section_rows(&base_app),
        "VIEWSCALE leaves the ANGLE 30 SCALE 2 hatch rows identical"
    );
    assert_ne!(
        section_rows(&base_app),
        section_rows(&angle_only_app),
        "SCALE 2 changes the ANGLE 30 hatch spacing"
    );
    assert_ne!(
        section_rows(&base_app),
        section_rows(&default_app),
        "ANGLE 30 changes the default 45 degree hatch"
    );
    assert_eq!(label_position(&combo_app), label_position(&base_app));
    assert_eq!(cutmark_rows(&combo_app), cutmark_rows(&base_app));
    assert_eq!(viewports(&combo_app)[0], viewports(&base_app)[0]);
    let diagnostic = &combo_outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.section_created");
    assert!(
        diagnostic.message.contains("hatch 30 deg, scale 2"),
        "{}",
        diagnostic.message
    );
    assert_eq!(diagnostic.message, base_outcome.diagnostics[0].message);

    let base_drawing = base_app.workspace.documents[&DocumentId(1)].drawing.clone();
    let combo_drawing = combo_app.workspace.documents[&DocumentId(1)]
        .drawing
        .clone();
    let base_layout = base_drawing.layouts().next().expect("sheet").clone();
    let combo_layout = combo_drawing.layouts().next().expect("sheet").clone();
    let center = clip_center(&combo_layout.viewports[1]);
    assert_transform_scaled_by(
        base_layout.viewports[1].model_to_paper,
        combo_layout.viewports[1].model_to_paper,
        center,
        0.5,
    );
}

#[test]
fn invalid_view_scale_factors_are_refused_without_writing() {
    for factor in [
        0.0,
        -0.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        1000.1,
    ] {
        let (mut app, mut session) = section_app();
        execute(&mut app, &mut session, CommandId::MakeDrawing);
        let layout_id = sheet(&app);
        let before = app.workspace.documents[&DocumentId(1)].drawing.clone();
        let error = cut_with_view_scale(
            &mut app,
            &mut session,
            [0.0, 30.0],
            [100.0, 30.0],
            None,
            None,
            Some(factor),
        )
        .expect_err("an invalid view scale is refused");
        assert!(
            format!("{error}").contains("drawing.section_argument"),
            "view scale {factor}: unexpected error {error}"
        );
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        assert_eq!(
            drawing.revision(),
            before.revision(),
            "no write for view scale {factor}"
        );
        assert_eq!(drawing.entities().count(), before.entities().count());
        assert_eq!(drawing.layers().count(), before.layers().count());
        assert_eq!(
            drawing.layout(layout_id).expect("sheet").viewports.len(),
            1,
            "no viewport added for view scale {factor}"
        );
        assert!(!drawing.layers().any(|layer| {
            layer.name.starts_with("SECTION_") || layer.name.starts_with("CUTMARK_")
        }));
        assert_eq!(layer_keys(drawing), layer_keys(&before));
    }
    // The inclusive upper bound is accepted by the host.
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    cut_with_view_scale(
        &mut app,
        &mut session,
        [0.0, 30.0],
        [100.0, 30.0],
        None,
        None,
        Some(1000.0),
    )
    .expect("the upper bound 1000 is accepted");
}

#[test]
fn a_view_scaled_section_undoes_in_one_step() {
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let layout_id = sheet(&app);
    let before_cut = app.workspace.documents[&DocumentId(1)].drawing.revision();
    cut_with_view_scale(
        &mut app,
        &mut session,
        [0.0, 30.0],
        [100.0, 30.0],
        None,
        None,
        Some(2.0),
    )
    .expect("section");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(
        drawing.revision(),
        Revision(before_cut.0 + 1),
        "one transaction"
    );
    assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 2);
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 1);
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("SECTION_")));
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("CUTMARK_")));
    assert_eq!(
        drawing.revision(),
        Revision(before_cut.0 + 2),
        "the section command and its undo each bump the revision"
    );
}
