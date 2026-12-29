
#[test]
fn detach_refuses_viewer_mode_and_a_second_name_rolls_back_the_first() {
    let (mut app, mut session) = fixture();
    let before = revision(&app);
    // A refused name in the same invocation refuses the whole line: the first
    // (valid) name is not detached.
    let error =
        detach(&mut app, &mut session, &["XREF-A", "NOPE"]).expect_err("one bad name refuses all");
    assert!(
        format!("{error:?}").contains("xref.detach_unknown"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(db_of(&app).external_references().count(), 2);
    assert!(db_of(&app).block(BlockId(1)).is_some());

    session.switch_mode(AppMode::Viewer).expect("Viewer");
    let error = detach(&mut app, &mut session, &["XREF-A"]).expect_err("Viewer refuses detach");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(revision(&app), before);
    assert!(db_of(&app).external_reference("XREF-A").is_some());
}
