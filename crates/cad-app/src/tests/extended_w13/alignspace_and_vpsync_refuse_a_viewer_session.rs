#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn alignspace_and_vpsync_refuse_a_viewer_session() {
    let (mut app, mut session) =
        layout_fixture(vec![viewport(100.0, 0.0, 0.0), viewport(1.0, 0.0, 0.0)]);
    switch_to_sheet(&mut app, &mut session);
    session
        .switch_mode(AppMode::Viewer)
        .expect("Viewer is legal");
    let before = revision(&app);
    // Both selectors are declared Work-only, so the session authorization gate
    // refuses a Viewer before the handler runs: `PermissionDenied`, never a
    // handler-level `*.work_mode_required` string.
    let align = extended(
        &mut app,
        &mut session,
        ExtendedCommandId::AlignSpace,
        CommandPayload::Points(vec![
            point(1000.0, 500.0),
            point(10.0, 20.0),
            point(1100.0, 500.0),
            point(30.0, 20.0),
        ]),
    );
    assert!(
        matches!(align, Err(CadError::PermissionDenied)),
        "{align:?}"
    );
    let sync = extended(
        &mut app,
        &mut session,
        ExtendedCommandId::VpSync,
        CommandPayload::None,
    );
    assert!(matches!(sync, Err(CadError::PermissionDenied)), "{sync:?}");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn vpsync_copies_the_master_alignment_in_one_undo_step() {
    let (mut app, mut session) =
        layout_fixture(vec![viewport(100.0, 70.0, 30.0), viewport(1.0, 0.0, 0.0)]);
    switch_to_sheet(&mut app, &mut session);
    let before = revision(&app);
    let outcome = extended(
        &mut app,
        &mut session,
        ExtendedCommandId::VpSync,
        CommandPayload::None,
    )
    .expect("VPSYNC copies viewport 0 onto viewport 1");
    let codes: Vec<&str> = outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert_eq!(codes, vec!["vpsync.applied"]);
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    let viewports = stored_viewports(&app);
    assert_eq!(viewports[1].model_to_paper, viewports[0].model_to_paper);
    assert_eq!(
        viewports[1].clip,
        paper_rect((0.0, 0.0), (100.0, 50.0)),
        "the clip of the synchronized viewport is untouched"
    );

    // A second run has nothing left to copy: named no-op, no revision.
    let written = revision(&app);
    let again = extended(
        &mut app,
        &mut session,
        ExtendedCommandId::VpSync,
        CommandPayload::None,
    )
    .expect("an already-synchronized layout is a named no-op");
    assert_eq!(
        again
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.code.as_str())
            .collect::<Vec<_>>(),
        vec!["vpsync.unchanged"]
    );
    assert!(again.changes.is_none());
    assert_eq!(revision(&app), written);

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo restores the synchronized viewport");
    assert_eq!(stored_viewports(&app)[1], viewport(1.0, 0.0, 0.0));
}
#[test]
pub(crate) fn vpsync_refuses_a_single_viewport_and_a_non_uniform_master() {
    let (mut single, mut single_session) = layout_fixture(vec![viewport(100.0, 0.0, 0.0)]);
    switch_to_sheet(&mut single, &mut single_session);
    let before = revision(&single);
    let insufficient = refusal_text(extended(
        &mut single,
        &mut single_session,
        ExtendedCommandId::VpSync,
        CommandPayload::None,
    ));
    assert!(
        insufficient.contains("vpsync.insufficient_viewports"),
        "{insufficient}"
    );
    assert_eq!(revision(&single), before);
    assert!(!single.can_undo(&DocumentId(1)));

    // Model space is not a layout the command can synchronize.
    let (mut model, mut model_session) = application_with_document();
    let no_paper = refusal_text(extended(
        &mut model,
        &mut model_session,
        ExtendedCommandId::VpSync,
        CommandPayload::None,
    ));
    assert!(
        no_paper.contains("vpsync.paper_space_required"),
        "{no_paper}"
    );

    // A mirrored master is not a pan+zoom alignment: refuse by name.
    //
    // The fixture stores a viewport the representation layer refuses to draw,
    // so the validated space switch would refuse first; the session is placed on
    // the layout directly to exercise the handler's own defensive guard (an
    // imported or undone viewport can carry such a matrix).
    let mut mirrored = viewport(1.0, 0.0, 0.0);
    mirrored.model_to_paper.matrix[0][0] = -2.0;
    mirrored.model_to_paper.matrix[1][1] = -2.0;
    let (mut app, mut session) = layout_fixture(vec![mirrored, viewport(1.0, 0.0, 0.0)]);
    session.active_space = SpaceId::Paper(LayoutId(1));
    let invalid_master = refusal_text(extended(
        &mut app,
        &mut session,
        ExtendedCommandId::VpSync,
        CommandPayload::None,
    ));
    assert!(
        invalid_master.contains("vpsync.invalid_master"),
        "{invalid_master}"
    );
}
#[test]
pub(crate) fn vpsync_copies_an_explicit_master_and_refuses_a_bad_index_without_writing() {
    let (mut app, mut session) = layout_fixture(vec![
        viewport(1.0, 0.0, 0.0),
        viewport(2.0, 5.0, 6.0),
        viewport(100.0, 70.0, 30.0),
    ]);
    switch_to_sheet(&mut app, &mut session);
    let before = revision(&app);

    // Out-of-range master: named refusal, no revision and no undo step.
    let out_of_range = refusal_text(extended(
        &mut app,
        &mut session,
        ExtendedCommandId::VpSync,
        CommandPayload::VpSyncMaster(3),
    ));
    assert!(
        out_of_range.contains("vpsync.master_out_of_range"),
        "{out_of_range}"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));

    // Master index 2 (zero-based) is copied onto viewports 0 and 1, and the
    // master itself is untouched. One transaction / one undo step.
    let outcome = extended(
        &mut app,
        &mut session,
        ExtendedCommandId::VpSync,
        CommandPayload::VpSyncMaster(2),
    )
    .expect("VPSYNC copies the third viewport onto the other two");
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.code.as_str())
            .collect::<Vec<_>>(),
        vec!["vpsync.applied"]
    );
    let viewports = stored_viewports(&app);
    assert_eq!(viewports[0].model_to_paper, viewports[2].model_to_paper);
    assert_eq!(viewports[1].model_to_paper, viewports[2].model_to_paper);
    assert_eq!(
        viewports[2],
        viewport(100.0, 70.0, 30.0),
        "the master viewport itself is not rewritten"
    );
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo restores both synchronized viewports");
    let restored = stored_viewports(&app);
    assert_eq!(restored[0], viewport(1.0, 0.0, 0.0));
    assert_eq!(restored[1], viewport(2.0, 5.0, 6.0));
}
