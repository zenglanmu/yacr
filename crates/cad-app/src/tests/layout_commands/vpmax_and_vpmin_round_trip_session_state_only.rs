#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn vpmax_and_vpmin_round_trip_session_state_only() {
    let (mut app, mut session) = standard_fixture();
    let before = revision(&app);
    let model = refusal(app.execute(
        &mut session,
        command(CommandId::VpMax, CommandPayload::None),
    ));
    assert!(model.contains("vpmax.paper_space_required"), "{model}");

    switch_to(&mut app, &mut session, "Sheet1");
    let maximized = app
        .execute(
            &mut session,
            command(CommandId::VpMax, CommandPayload::None),
        )
        .expect("VPMAX in a paper layout with a viewport");
    assert_eq!(codes(&maximized), vec!["vpmax.maximized"]);
    assert_eq!(
        session.maximized_viewport(),
        Some(LayoutViewportRef {
            layout: LayoutId(1),
            index: 0
        })
    );
    assert_eq!(revision(&app), before);
    assert!(!undo_available(&app));

    let again = app
        .execute(
            &mut session,
            command(CommandId::VpMax, CommandPayload::None),
        )
        .expect("a repeated VPMAX is a named no-op");
    assert_eq!(codes(&again), vec!["vpmax.already_maximized"]);

    let restored = app
        .execute(
            &mut session,
            command(CommandId::VpMin, CommandPayload::None),
        )
        .expect("VPMIN restores");
    assert_eq!(codes(&restored), vec!["vpmin.restored"]);
    assert_eq!(session.maximized_viewport(), None);
    let empty = app
        .execute(
            &mut session,
            command(CommandId::VpMin, CommandPayload::None),
        )
        .expect("VPMIN with an empty state is a named no-op");
    assert_eq!(codes(&empty), vec!["vpmin.nothing_to_restore"]);
}
