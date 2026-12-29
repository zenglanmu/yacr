
#[test]
fn an_invalid_hatch_scale_is_refused_without_writing() {
    for scale in [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        0.0,
        -0.5,
        1000.5,
    ] {
        let (mut app, mut session) = section_app();
        execute(&mut app, &mut session, CommandId::MakeDrawing);
        let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
        let error = cut_with_scale(
            &mut app,
            &mut session,
            [0.0, 30.0],
            [100.0, 30.0],
            None,
            Some(scale),
        )
        .expect_err("invalid hatch scale");
        assert!(
            format!("{error}").contains("drawing.section_argument"),
            "{error}"
        );
        let after = app.workspace.documents[&DocumentId(1)].drawing.revision();
        assert_eq!(after, before, "a refused scale must not write the drawing");
    }
    // The inclusive upper bound is accepted by the host.
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    cut_with_scale(
        &mut app,
        &mut session,
        [0.0, 30.0],
        [100.0, 30.0],
        None,
        Some(1000.0),
    )
    .expect("the upper bound 1000 is accepted");
}

#[test]
fn a_scaled_section_undoes_in_one_step() {
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let layout_id = app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .next()
        .expect("sheet")
        .id;
    let before_cut = app.workspace.documents[&DocumentId(1)].drawing.revision();
    cut_with_scale(
        &mut app,
        &mut session,
        [0.0, 30.0],
        [100.0, 30.0],
        None,
        Some(2.0),
    )
    .expect("section");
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
