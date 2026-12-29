
#[test]
fn component_pattern_linear_copies_every_selected_insert_and_keeps_attributes() {
    let (mut app, mut session) = assembly_app();
    select(&mut session, &[1, 2, 1]);
    let outcome = component_pattern(
        &mut app,
        &mut session,
        2,
        Point3 {
            x: 0.0,
            y: 5.0,
            z: 2.0,
        },
    )
    .expect("the linear pattern commits");
    // Duplicate refs collapse to two sources; count 2 produces one copy each.
    assert_eq!(outcome.objects.len(), 2);
    let (_, _, attrs_one) = insert_parts(&app, outcome.objects[0].0);
    let (_, _, attrs_two) = insert_parts(&app, outcome.objects[1].0);
    assert_eq!(attrs_one[0].value, "A");
    assert_eq!(attrs_two[0].value, "B");

    // Source 2 is scaled by 2, so `source.transform * T(0,5,2)` moves its
    // translation column by the scaled offset (0,10,4).
    let (_, transform_two, _) = insert_parts(&app, outcome.objects[1].0);
    let expected = Transform3::scale(2.0).matrix_mul(&Transform3::translation(Point3 {
        x: 0.0,
        y: 5.0,
        z: 2.0,
    }));
    assert_eq!(transform_two, expected);
    assert_eq!(
        insert_parts(&app, 1).1,
        Transform3::translation(point(1.0, 2.0))
    );
    assert_eq!(insert_parts(&app, 2).1, Transform3::scale(2.0));
}

#[test]
fn component_pattern_refuses_bad_counts_offsets_and_non_component_selections() {
    let (mut app, mut session) = assembly_app();
    select(&mut session, &[1]);
    assert_pattern_refused(
        &mut app,
        &mut session,
        1,
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        "componentpattern.count",
    );
    assert_pattern_refused(
        &mut app,
        &mut session,
        65,
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        "componentpattern.count",
    );
    assert_pattern_refused(
        &mut app,
        &mut session,
        3,
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        "componentpattern.offset",
    );
    assert_pattern_refused(
        &mut app,
        &mut session,
        3,
        Point3 {
            x: f64::NAN,
            y: 0.0,
            z: 0.0,
        },
        "componentpattern.offset",
    );
    assert_pattern_refused(
        &mut app,
        &mut session,
        3,
        Point3 {
            x: 0.0,
            y: f64::INFINITY,
            z: 0.0,
        },
        "componentpattern.offset",
    );

    session.selection = SelectionSet::default();
    assert_pattern_refused(
        &mut app,
        &mut session,
        2,
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        "componentpattern.selection",
    );

    // A model-space LINE is not a component.
    select(&mut session, &[3]);
    assert_pattern_refused(
        &mut app,
        &mut session,
        2,
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        "componentpattern.not_component",
    );
    // An INSERT outside model space is not a top-level component.
    select(&mut session, &[4]);
    assert_pattern_refused(
        &mut app,
        &mut session,
        2,
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        "componentpattern.not_component",
    );
    // One invalid member refuses the whole mixed selection before any write.
    select(&mut session, &[1, 3]);
    assert_pattern_refused(
        &mut app,
        &mut session,
        2,
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        "componentpattern.not_component",
    );
    // A sub-element reference is refused rather than treated as a whole INSERT.
    let mut with_sub = ref_of(1);
    with_sub.sub_element = Some(SubElementId {
        source_key: "face:0".into(),
        topology_revision: Revision(0),
    });
    session.selection = SelectionSet::from_refs([with_sub]);
    assert_pattern_refused(
        &mut app,
        &mut session,
        2,
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        "componentpattern.not_component",
    );
}

#[test]
fn component_pattern_is_refused_in_viewer_mode_without_change() {
    let (mut app, mut session) = assembly_app();
    select(&mut session, &[1]);
    session.switch_mode(AppMode::Viewer).unwrap();
    let before = revision(&app);
    let depth = undo_depth(&app);
    let error = component_pattern(
        &mut app,
        &mut session,
        2,
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
    )
    .unwrap_err();
    assert!(matches!(error, CadError::PermissionDenied), "{error}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), depth);
}
