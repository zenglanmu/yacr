
#[test]
fn component_pattern_circular_refuses_bad_arguments_and_non_component_selections() {
    let (mut app, mut session) = circular_app();
    select(&mut session, &[1]);
    for (count, angle_deg, center, code) in [
        (1, 90.0, pattern_origin(), "componentpattern.count"),
        (65, 90.0, pattern_origin(), "componentpattern.count"),
        (3, 0.0, pattern_origin(), "componentpattern.angle"),
        (3, 360.01, pattern_origin(), "componentpattern.angle"),
        (3, -360.01, pattern_origin(), "componentpattern.angle"),
        (3, f64::NAN, pattern_origin(), "componentpattern.angle"),
        (3, f64::INFINITY, pattern_origin(), "componentpattern.angle"),
        (
            3,
            90.0,
            point3(f64::NAN, 0.0, 0.0),
            "componentpattern.center",
        ),
        (
            3,
            90.0,
            point3(0.0, f64::INFINITY, 0.0),
            "componentpattern.center",
        ),
        (
            3,
            90.0,
            point3(0.0, 0.0, f64::NAN),
            "componentpattern.center",
        ),
    ] {
        assert_circular_refused(&mut app, &mut session, count, angle_deg, center, code);
    }

    session.selection = SelectionSet::default();
    assert_circular_refused(
        &mut app,
        &mut session,
        2,
        90.0,
        pattern_origin(),
        "componentpattern.selection",
    );
    // A model-space LINE is not a component.
    select(&mut session, &[3]);
    assert_circular_refused(
        &mut app,
        &mut session,
        2,
        90.0,
        pattern_origin(),
        "componentpattern.not_component",
    );
    // An INSERT outside model space is not a top-level component.
    select(&mut session, &[4]);
    assert_circular_refused(
        &mut app,
        &mut session,
        2,
        90.0,
        pattern_origin(),
        "componentpattern.not_component",
    );
    // One invalid member refuses the whole mixed selection before any write.
    select(&mut session, &[1, 3]);
    assert_circular_refused(
        &mut app,
        &mut session,
        2,
        90.0,
        pattern_origin(),
        "componentpattern.not_component",
    );
    // A sub-element reference is refused rather than treated as a whole INSERT.
    let mut with_sub = ref_of(1);
    with_sub.sub_element = Some(SubElementId {
        source_key: "face:0".into(),
        topology_revision: Revision(0),
    });
    session.selection = SelectionSet::from_refs([with_sub]);
    assert_circular_refused(
        &mut app,
        &mut session,
        2,
        90.0,
        pattern_origin(),
        "componentpattern.not_component",
    );
}

#[test]
fn component_pattern_circular_is_refused_in_viewer_mode_without_change() {
    let (mut app, mut session) = circular_app();
    select(&mut session, &[1]);
    session.switch_mode(AppMode::Viewer).unwrap();
    let before = revision(&app);
    let depth = undo_depth(&app);
    let error = pattern_circular(&mut app, &mut session, 2, 90.0, pattern_origin()).unwrap_err();
    assert!(matches!(error, CadError::PermissionDenied), "{error}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), depth);
}
