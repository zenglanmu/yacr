#[test]
pub(crate) fn alignspace_pans_and_zooms_the_first_viewport_in_one_undo_step() {
    let (mut app, mut session) = layout_fixture(vec![viewport(100.0, 0.0, 0.0)]);
    switch_to_sheet(&mut app, &mut session);
    let before = revision(&app);
    // model (1000, 500) -> paper (10, 20); the second pair only fixes the scale:
    // |paper| = 20 over |model| = 100, so paper_per_model = 0.2 (mpp = 5).
    let outcome = extended(
        &mut app,
        &mut session,
        ExtendedCommandId::AlignSpace,
        CommandPayload::Points(vec![
            point(1000.0, 500.0),
            point(10.0, 20.0),
            point(1100.0, 500.0),
            point(30.0, 20.0),
        ]),
    )
    .expect("ALIGNSPACE aligns the first viewport");
    let codes: Vec<&str> = outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert_eq!(
        codes,
        vec!["alignspace.aligned"],
        "parallel pairs: no rotation"
    );
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert!(app.can_undo(&DocumentId(1)), "one undo step");

    let aligned = stored_viewports(&app)[0].clone();
    assert_eq!(aligned.model_to_paper.matrix[0][0], 5.0);
    assert_eq!(aligned.model_to_paper.matrix[1][1], 5.0);
    assert_eq!(aligned.model_to_paper.matrix[0][3], 950.0);
    assert_eq!(aligned.model_to_paper.matrix[1][3], 400.0);
    assert_eq!(
        aligned.clip,
        paper_rect((0.0, 0.0), (100.0, 50.0)),
        "the clip is untouched"
    );
    // paper = (model - t) / mpp: the aligned model point lands on its paper point.
    let to_paper = |x: f64, y: f64| {
        (
            (x - aligned.model_to_paper.matrix[0][3]) / aligned.model_to_paper.matrix[0][0],
            (y - aligned.model_to_paper.matrix[1][3]) / aligned.model_to_paper.matrix[1][1],
        )
    };
    assert_eq!(to_paper(1000.0, 500.0), (10.0, 20.0));

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo restores the previous alignment");
    assert_eq!(stored_viewports(&app)[0], viewport(100.0, 0.0, 0.0));
}
#[test]
pub(crate) fn alignspace_reports_a_rotation_it_cannot_apply() {
    let (mut app, mut session) = layout_fixture(vec![viewport(100.0, 0.0, 0.0)]);
    switch_to_sheet(&mut app, &mut session);
    // The paper pair runs along +y while the model pair runs along +x: a plan
    // viewport can only pan and zoom, so the rotation is reported, not faked.
    let outcome = extended(
        &mut app,
        &mut session,
        ExtendedCommandId::AlignSpace,
        CommandPayload::Points(vec![
            point(1000.0, 500.0),
            point(10.0, 20.0),
            point(1100.0, 500.0),
            point(10.0, 40.0),
        ]),
    )
    .expect("the pan+zoom part is still applied");
    let codes: Vec<&str> = outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert_eq!(
        codes,
        vec!["alignspace.aligned", "alignspace.rotation_ignored"]
    );
    assert!(outcome.diagnostics[1].message.contains("90"));
}
#[test]
pub(crate) fn alignspace_refuses_bad_input_before_it_writes() {
    let (mut app, mut session) = layout_fixture(vec![viewport(100.0, 0.0, 0.0)]);
    let before = revision(&app);

    // No paper layout is active yet.
    let model = refusal_text(extended(
        &mut app,
        &mut session,
        ExtendedCommandId::AlignSpace,
        CommandPayload::Points(vec![point(0.0, 0.0), point(1.0, 1.0)]),
    ));
    assert!(model.contains("alignspace.paper_space_required"), "{model}");

    switch_to_sheet(&mut app, &mut session);
    for payload in [
        CommandPayload::None,
        CommandPayload::Points(vec![point(0.0, 0.0)]),
        CommandPayload::Points(vec![point(0.0, 0.0), point(10.0, 10.0)]),
    ] {
        let error = refusal_text(extended(
            &mut app,
            &mut session,
            ExtendedCommandId::AlignSpace,
            payload,
        ));
        assert!(error.contains("alignspace.points_required"), "{error}");
    }
    let degenerate = refusal_text(extended(
        &mut app,
        &mut session,
        ExtendedCommandId::AlignSpace,
        CommandPayload::Points(vec![
            point(1000.0, 500.0),
            point(10.0, 20.0),
            point(1000.0, 500.0),
            point(30.0, 20.0),
        ]),
    ));
    assert!(
        degenerate.contains("alignspace.degenerate_alignment"),
        "{degenerate}"
    );
    assert_eq!(revision(&app), before, "refusals write nothing");
    assert!(
        !app.can_undo(&DocumentId(1)),
        "refusals record no undo step"
    );

    // A layout with no viewport has nothing to align.
    let (mut empty, mut empty_session) = layout_fixture(Vec::new());
    switch_to_sheet(&mut empty, &mut empty_session);
    let no_viewport = refusal_text(extended(
        &mut empty,
        &mut empty_session,
        ExtendedCommandId::AlignSpace,
        CommandPayload::Points(vec![
            point(1000.0, 500.0),
            point(10.0, 20.0),
            point(1100.0, 500.0),
            point(30.0, 20.0),
        ]),
    ));
    assert!(
        no_viewport.contains("alignspace.no_viewport"),
        "{no_viewport}"
    );
}
