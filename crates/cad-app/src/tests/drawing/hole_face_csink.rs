
#[test]
fn hole_face_csink_refuses_bad_values_before_the_kernel_or_any_write() {
    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    for (input, code) in [
        (
            face_hole_csink(0.4, Some(0.5), 0.4, 90.0),
            "hole.countersink_diameter",
        ),
        (
            face_hole_csink(0.4, Some(0.5), 0.2, 90.0),
            "hole.countersink_diameter",
        ),
        (
            face_hole_csink(0.4, Some(0.5), f64::NAN, 90.0),
            "hole.countersink_diameter",
        ),
        (
            face_hole_csink(0.4, Some(0.5), f64::INFINITY, 90.0),
            "hole.countersink_diameter",
        ),
        (
            face_hole_csink(0.4, Some(0.5), 0.8, 0.0),
            "hole.countersink_angle",
        ),
        (
            face_hole_csink(0.4, Some(0.5), 0.8, -10.0),
            "hole.countersink_angle",
        ),
        (
            face_hole_csink(0.4, Some(0.5), 0.8, 180.0),
            "hole.countersink_angle",
        ),
        (
            face_hole_csink(0.4, Some(0.5), 0.8, 200.0),
            "hole.countersink_angle",
        ),
        (
            face_hole_csink(0.4, Some(0.5), 0.8, f64::NAN),
            "hole.countersink_angle",
        ),
        (
            face_hole_csink(0.4, Some(0.5), 0.8, f64::INFINITY),
            "hole.countersink_angle",
        ),
        (
            face_hole_csink(0.4, None, 0.8, 1e-6),
            "hole.countersink_depth",
        ),
        (
            face_hole_csink(0.4, Some(0.2), 0.8, 90.0),
            "hole.countersink_depth",
        ),
        (
            face_hole_csink(0.4, Some(0.1), 0.8, 90.0),
            "hole.countersink_depth",
        ),
    ] {
        let error = run_hole(&mut app, &mut session, input).expect_err(code);
        assert!(refusal_text(error).starts_with(code));
    }
    let error = run_hole(
        &mut app,
        &mut session,
        face_hole_csink(0.4, Some(0.2), 0.8, 90.0),
    )
    .expect_err("a countersink as deep as the blind hole");
    assert_eq!(
        refusal_text(error),
        "hole.countersink_depth: the countersink must be shallower than the blind hole"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn hole_face_refuses_both_features_and_bad_selection_before_the_kernel() {
    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let both = HoleInput {
        counterbore: Some(HoleCounterbore {
            diameter: 0.8,
            depth: 0.2,
        }),
        countersink: Some(HoleCountersink {
            diameter: 0.8,
            angle: 90.0,
        }),
        ..face_hole(0.4, Some(0.5))
    };
    let error = run_hole(&mut app, &mut session, both).expect_err("CBORE and CSINK together");
    assert!(
        refusal_text(error).starts_with("hole.counterbore_csink"),
        "CBORE and CSINK stay mutually exclusive on the face form"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(calls.lock().unwrap().is_empty());

    // Bad feature values are refused before even resolving the selection.
    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![]);
    let before = revision(&app);
    let error = run_hole(
        &mut app,
        &mut session,
        face_hole_cbore(0.4, Some(0.5), 0.4, 0.2),
    )
    .expect_err("bad counterbore with no face selection");
    assert!(refusal_text(error).starts_with("hole.counterbore_diameter"));
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn hole_face_feature_kernel_failure_or_viewer_writes_nothing() {
    // The fake fails its first transform: the feature extrusion and the failed
    // transform are recorded, no subtract runs, and nothing is committed.
    let (mut app, mut session, calls) = face_fixture_with(vec![exact_target(BODY)], true);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let error = run_hole(
        &mut app,
        &mut session,
        face_hole_cbore(0.4, Some(0.5), 0.8, 0.2),
    )
    .expect_err("the feature transform fails");
    assert!(refusal_text(error).starts_with("solid.kernel_failed"));
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert_eq!(stored_shell_id(&app), 0, "no result was committed");
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(
        recorded.len(),
        2,
        "cbore extrude then the failed transform; no subtract"
    );
    assert!(matches!(recorded[0], FaceHoleCall::Extrude { .. }));
    assert!(matches!(recorded[1], FaceHoleCall::Transform { .. }));

    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    session.switch_mode(AppMode::Viewer).expect("Viewer mode");
    let before = revision(&app);
    let error = run_hole(
        &mut app,
        &mut session,
        face_hole_csink(0.4, Some(0.5), 0.8, 90.0),
    )
    .expect_err("Viewer");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(revision(&app), before);
    assert!(calls.lock().unwrap().is_empty());
}
