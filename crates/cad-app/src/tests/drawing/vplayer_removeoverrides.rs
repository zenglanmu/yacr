
#[test]
pub(crate) fn vplayer_removeoverrides_clears_the_active_viewport_only_by_default() {
    let (mut app, mut session) = empty_fixture(2);
    app.execute(&mut session, vplayer(&["FREEZE", "WALLS", "HIDDEN", "[0]"]))
        .expect("seed viewport 0");
    app.execute(&mut session, vplayer(&["FREEZE", "WALLS", "[1]"]))
        .expect("seed viewport 1");
    let before = revision(&app);
    let depth = undo_depth(&app);

    let outcome = app
        .execute(&mut session, vplayer(&["REMOVEOVERRIDES"]))
        .expect("REMOVEOVERRIDES clears the active viewport");
    assert_eq!(codes(&outcome), vec!["vplayer.overrides_removed"]);
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), depth + 1, "exactly one undo step");
    assert!(frozen(&app, 0).is_empty(), "active viewport is cleared");
    assert_eq!(
        frozen(&app, 1),
        vec![LayerId(1)],
        "another viewport keeps its overrides"
    );
    assert!(drawing(&app).layer(LayerId(1)).unwrap().visible);

    undo(&mut app, &mut session);
    assert_eq!(frozen(&app, 0), vec![LayerId(1), LayerId(2)]);
    redo(&mut app, &mut session);
    assert!(frozen(&app, 0).is_empty());
}

#[test]
pub(crate) fn vplayer_removeoverrides_all_and_explicit_index_are_one_layout_patch() {
    let (mut app, mut session) = empty_fixture(3);
    app.execute(&mut session, vplayer(&["FREEZE", "WALLS", "[0]"]))
        .expect("seed viewport 0");
    app.execute(&mut session, vplayer(&["FREEZE", "HIDDEN", "[1]"]))
        .expect("seed viewport 1");
    app.execute(&mut session, vplayer(&["FREEZE", "WALLS", "HIDDEN", "[2]"]))
        .expect("seed viewport 2");

    let depth = undo_depth(&app);
    let one = app
        .execute(&mut session, vplayer(&["REMOVEOVERRIDES", "[1]"]))
        .expect("explicit index clears one viewport");
    assert_eq!(codes(&one), vec!["vplayer.overrides_removed"]);
    assert_eq!(undo_depth(&app), depth + 1);
    assert_eq!(frozen(&app, 0), vec![LayerId(1)]);
    assert!(frozen(&app, 1).is_empty());
    assert_eq!(frozen(&app, 2), vec![LayerId(1), LayerId(2)]);

    let depth = undo_depth(&app);
    let all = app
        .execute(&mut session, vplayer(&["REMOVEOVERRIDES", "ALL"]))
        .expect("ALL clears every viewport of the active layout");
    assert_eq!(codes(&all), vec!["vplayer.overrides_removed"]);
    assert_eq!(
        undo_depth(&app),
        depth + 1,
        "every viewport is cleared by one layout patch / one undo step"
    );
    for index in 0..3 {
        assert!(frozen(&app, index).is_empty(), "viewport {index} is clear");
    }
    assert!(drawing(&app).layer(LayerId(1)).unwrap().visible);
    assert!(drawing(&app).layer(LayerId(2)).unwrap().visible);
}

#[test]
pub(crate) fn vplayer_removeoverrides_without_overrides_is_a_named_no_op() {
    let (mut app, mut session) = empty_fixture(2);
    let before = revision(&app);
    let depth = undo_depth(&app);
    for tokens in [
        vec!["REMOVEOVERRIDES"],
        vec!["REMOVEOVERRIDES", "ALL"],
        vec!["REMOVEOVERRIDES", "[1]"],
    ] {
        let outcome = app
            .execute(&mut session, vplayer(&tokens))
            .expect("no override is a declared no-op");
        assert_eq!(codes(&outcome), vec!["vplayer.unchanged"], "{tokens:?}");
    }
    assert_eq!(revision(&app), before, "no revision bump");
    assert_eq!(undo_depth(&app), depth, "no new undo step");
}

#[test]
pub(crate) fn vplayer_reset_and_removeoverrides_refusals_write_nothing_and_handle_locks() {
    let (mut app, mut session) = empty_fixture(2);
    let before = revision(&app);
    for (tokens, needle) in [
        (vec!["RESET"], "vplayer.invalid_argument"),
        (vec!["RESET", "[2]"], "vplayer.invalid_argument"),
        (vec!["RESET", "NOPE"], "vplayer.unknown_layer"),
        (vec!["RESET", "WALLS", "9"], "vplayer.invalid_viewport"),
        (vec!["REMOVEOVERRIDES", "WALLS"], "vplayer.invalid_argument"),
        (
            vec!["REMOVEOVERRIDES", "1", "2"],
            "vplayer.invalid_argument",
        ),
        (vec!["REMOVEOVERRIDES", "[x]"], "vplayer.invalid_argument"),
        (vec!["REMOVEOVERRIDES", "9"], "vplayer.invalid_viewport"),
    ] {
        let refused = refusal(app.execute(&mut session, vplayer(&tokens)));
        assert!(refused.contains(needle), "{tokens:?}: {refused}");
    }
    assert_eq!(revision(&app), before, "a refusal writes nothing");
    assert_eq!(undo_depth(&app), 0);

    // Model space has no per-viewport state.
    session.active_space = SpaceId::Model;
    let model = refusal(app.execute(&mut session, vplayer(&["REMOVEOVERRIDES"])));
    assert!(model.contains("vplayer.paper_space_required"), "{model}");
    session.active_space = SpaceId::Paper(LayoutId(1));

    // The write forms are Work-only.
    session
        .switch_mode(AppMode::Viewer)
        .expect("Viewer is legal");
    for tokens in [
        vec!["RESET", "WALLS"],
        vec!["REMOVEOVERRIDES"],
        vec!["REMOVEOVERRIDES", "ALL"],
    ] {
        let denied = app
            .execute(&mut session, vplayer(&tokens))
            .expect_err("a Viewer session must not write per-viewport state");
        assert!(matches!(denied, CadError::PermissionDenied), "{denied:?}");
    }
    session.switch_mode(AppMode::Work).expect("Work is legal");

    // A missing/stale document is rejected by the shared command boundary.
    let mut stale = vplayer(&["REMOVEOVERRIDES"]);
    stale.document = DocumentId(99);
    let missing = app
        .execute(&mut session, stale)
        .expect_err("no document 99");
    assert_eq!(missing, CadError::StaleResult);

    // A layout without viewports refuses by name.
    let (mut app, mut session) = empty_fixture(0);
    let none = refusal(app.execute(&mut session, vplayer(&["REMOVEOVERRIDES"])));
    assert!(none.contains("vplayer.no_viewport"), "{none}");

    // A display-locked viewport still accepts the layer-state writes: the lock
    // protects the view transform, exactly as with FREEZE/THAW and LAYVPI.
    let (mut app, mut session) = empty_fixture(1);
    app.execute(&mut session, vplayer(&["FREEZE", "WALLS"]))
        .expect("seed one override");
    app.execute(&mut session, mview_lock(Some(0)))
        .expect("MVIEW LOCK sets the display lock");
    assert!(viewports(&app)[0].locked);
    let locked_reset = app
        .execute(&mut session, vplayer(&["RESET", "WALLS"]))
        .expect("RESET works on a display-locked viewport");
    assert_eq!(codes(&locked_reset), vec!["vplayer.reset"]);
    assert!(
        viewports(&app)[0].locked,
        "the lock flag itself is unchanged"
    );
    app.execute(&mut session, vplayer(&["FREEZE", "HIDDEN"]))
        .expect("seed again");
    let locked_remove = app
        .execute(&mut session, vplayer(&["REMOVEOVERRIDES"]))
        .expect("REMOVEOVERRIDES works on a display-locked viewport");
    assert_eq!(codes(&locked_remove), vec!["vplayer.overrides_removed"]);
    assert!(viewports(&app)[0].locked);
}
