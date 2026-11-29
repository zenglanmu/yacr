#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn vpmax_enters_a_real_maximized_state_and_vpmin_restores_the_camera_exactly() {
    let (mut app, mut session) = empty_fixture(1);
    let before = revision(&app);
    let generation = session.generation;
    let saved_view = view_state(&app);
    session.active_space = SpaceId::Model;
    // A model-space start is refused by name.
    let model = refusal(app.execute(
        &mut session,
        command(CommandId::VpMax, CommandPayload::None),
    ));
    assert!(model.contains("vpmax.paper_space_required"), "{model}");

    session.active_space = SpaceId::Paper(LayoutId(1));
    let outcome = app
        .execute(
            &mut session,
            command(CommandId::VpMax, CommandPayload::None),
        )
        .expect("VPMAX enters the editing state");
    assert_eq!(codes(&outcome), vec!["vpmax.maximized"]);
    assert_eq!(
        session.maximized_viewport(),
        Some(LayoutViewportRef {
            layout: LayoutId(1),
            index: 0
        })
    );
    assert_ne!(camera(&app), saved_view.0, "the camera really moved");
    // The maximized camera frames the viewport's own model window: the paper
    // clip 100 x 50 at 1:100 is a 10000 x 5000 model rectangle, centred on
    // (5000, 2500), filling an 800 x 600 display ⇒ 12.5 world units per pixel.
    assert_eq!(camera(&app).eye.x, 5000.0);
    assert_eq!(camera(&app).eye.y, 2500.0);
    assert_eq!(camera(&app).target.x, 5000.0);
    assert_eq!(camera(&app).target.y, 2500.0);
    match camera(&app).projection {
        Projection::Orthographic { scale } => assert!((scale - 12.5).abs() < 1e-12),
        other => panic!("the maximized view is a 2D orthographic camera, got {other:?}"),
    }
    assert!(
        matches!(
            app.workspace.viewports[&ViewportId(1)].view_mode,
            ViewMode2d3d::TwoD { .. }
        ),
        "maximizing shows the plan view"
    );
    assert_eq!(session.generation, generation + 1, "the view changed");
    assert_eq!(revision(&app), before, "no drawing write");
    assert_eq!(undo_depth(&app), 0, "no undo entry");
    assert!(
        session
            .view_states
            .resolve(crate::app_layout_session::VPMAX_RESTORE_VIEW)
            .is_some(),
        "the pre-maximize view snapshot is stored"
    );

    let restored = app
        .execute(
            &mut session,
            command(CommandId::VpMin, CommandPayload::None),
        )
        .expect("VPMIN restores the captured view");
    assert_eq!(codes(&restored), vec!["vpmin.restored"]);
    assert_eq!(
        view_state(&app),
        saved_view,
        "the camera/mode/plane are exact"
    );
    assert_eq!(session.active_space, SpaceId::Paper(LayoutId(1)));
    assert_eq!(session.maximized_viewport(), None);
    assert!(
        session
            .view_states
            .resolve(crate::app_layout_session::VPMAX_RESTORE_VIEW)
            .is_none(),
        "the restore snapshot is consumed"
    );
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn vpmax_restores_the_space_a_paper_viewport_was_maximized_from() {
    let (mut app, mut session) = empty_fixture(2);
    app.execute(
        &mut session,
        command(CommandId::VpMax, CommandPayload::None),
    )
    .expect("VPMAX in paper space");
    // Leaving paper space while maximized must not lose the restore space.
    session.active_space = SpaceId::Model;
    app.execute(
        &mut session,
        command(CommandId::VpMin, CommandPayload::None),
    )
    .expect("VPMIN restores");
    assert_eq!(
        session.active_space,
        SpaceId::Paper(LayoutId(1)),
        "VPMIN restores the captured space"
    );
}
#[test]
pub(crate) fn vpmax_and_vpmin_refusals_leave_the_state_untouched() {
    let (mut app, mut session) = empty_fixture(1);
    let empty = app
        .execute(
            &mut session,
            command(CommandId::VpMin, CommandPayload::None),
        )
        .expect("VPMIN with no maximized viewport is a no-op");
    assert_eq!(codes(&empty), vec!["vpmin.nothing_to_restore"]);

    let (mut app, mut session) = empty_fixture(0);
    let none = refusal(app.execute(
        &mut session,
        command(CommandId::VpMax, CommandPayload::None),
    ));
    assert!(none.contains("vpmax.no_viewport"), "{none}");

    let (mut app, mut session) = empty_fixture(1);
    let payload = refusal(app.execute(
        &mut session,
        command(
            CommandId::VpMax,
            CommandPayload::Points(vec![point(1.0, 1.0)]),
        ),
    ));
    assert!(payload.contains("vpmax.invalid_payload"), "{payload}");
}
#[test]
pub(crate) fn vpmin_refuses_by_name_when_the_restore_snapshot_was_deleted() {
    let (mut app, mut session) = empty_fixture(1);
    let saved_view = view_state(&app);
    app.execute(
        &mut session,
        command(CommandId::VpMax, CommandPayload::None),
    )
    .expect("VPMAX in paper space");
    let maximized = camera(&app);
    // The restore state lives in the session view store; deleting it destroys
    // the exact camera, and VPMIN must say so instead of guessing one.
    assert!(session
        .view_states
        .remove(crate::app_layout_session::VPMAX_RESTORE_VIEW));
    let missing = refusal(app.execute(
        &mut session,
        command(CommandId::VpMin, CommandPayload::None),
    ));
    assert!(missing.contains("vpmin.restore_state_missing"), "{missing}");
    assert_eq!(camera(&app), maximized, "the camera is left unchanged");
    assert!(
        session.maximized_viewport().is_some(),
        "the marker survives"
    );
    assert_ne!(camera(&app), saved_view.0);
}
#[test]
pub(crate) fn vpmax_while_another_layout_viewport_is_maximized_is_refused() {
    let (mut app, mut session) = empty_fixture(1);
    app.execute(
        &mut session,
        command(CommandId::VpMax, CommandPayload::None),
    )
    .expect("VPMAX in paper space");
    let maximized = camera(&app);
    // The marker is the (layout, index) pair; a second VPMAX on the same pair is
    // the named no-op, so retarget the marker to a different layout to prove the
    // "one at a time" rule.
    session.set_maximized_viewport(LayoutViewportRef {
        layout: LayoutId(9),
        index: 0,
    });
    let refused = refusal(app.execute(
        &mut session,
        command(CommandId::VpMax, CommandPayload::None),
    ));
    assert!(refused.contains("vpmax.already_maximized"), "{refused}");
    assert_eq!(camera(&app), maximized, "the camera is left unchanged");
}
