
#[test]
fn textunmask_drops_a_stale_group_when_its_mask_is_already_gone() {
    let (mut app, mut session) = app_with(vec![simple_text(1, "abcd", p3(0.0, 0.0, 0.0), 5)]);
    select(&mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        CommandId::TextMask,
        CommandPayload::None,
    )
    .expect("TEXTMASK");
    let mask = find_by_type(&app, "AcDbWipeout").expect("mask").id;
    assert_eq!(session.textmask_groups.len(), 1);

    // Erase the mask row directly, as any other erase path would.
    select(&mut session, &[mask.0]);
    execute(
        &mut app,
        &mut session,
        CommandId::EraseEntities,
        CommandPayload::None,
    )
    .expect("ERASE the mask");
    assert!(masks(&app).is_empty());
    assert_eq!(
        session.textmask_groups.len(),
        1,
        "ERASE leaves the session group (it is not drawing data)"
    );

    // ERASE clears the selection; select the surviving text again.
    select(&mut session, &[1]);
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::TextUnmask,
        CommandPayload::None,
    )
    .expect("a stale association is cleaned up, not an error");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "textunmask.stale_group"),
        "{:?}",
        outcome.diagnostics
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "textunmask.unchanged"),
        "{:?}",
        outcome.diagnostics
    );
    assert!(outcome.changes.is_none(), "no drawing transaction");
    assert!(
        session.textmask_groups.is_empty(),
        "the stale group is gone"
    );
    assert_eq!(revision(&app), before, "no revision bump");
}
