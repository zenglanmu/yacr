
#[test]
fn a_profile_on_the_top_face_cuts_downward_by_the_blind_depth() {
    let (mut controller, calls) = fixture(TARGET_TOP);
    select(&mut controller, &[LINE_A, LINE_B, LINE_C, LINE_D, TARGET]);
    extrudecut(&mut controller, CommandPayload::ExtrudeCutDepth(2.5)).expect("blind cut");
    let calls = calls.lock().unwrap().clone();
    let CutCall::Extrude {
        direction,
        distance,
        profile,
        ..
    } = &calls[0]
    else {
        panic!("the first call must be the extrusion");
    };
    assert!(
        (direction.z + 1.0).abs() < 1e-9,
        "the target centroid is below the z=10 profile: {direction:?}"
    );
    assert!((*distance - 2.5).abs() < 1e-9, "{distance}");
    assert!(
        line_heights(profile)
            .iter()
            .all(|z| (*z - TARGET_TOP).abs() < 1e-9),
        "the cutter starts on the top-face profile"
    );
}

#[test]
fn a_straddling_target_follows_its_centroid_and_an_on_plane_centroid_picks_plus_z() {
    // Centroid z=5: a profile at z=2.5 is below it and at z=7.5 above it; both
    // straddle the target's z extent [0,10].
    for (profile_z, expected_z, depth) in [
        (2.5, 1.0, 3.0),
        (7.5, -1.0, 1.0),
        (5.0, 1.0, 2.0),
        // Centroid within 1e-12 of the plane still picks +Z.
        (5.0 + 5e-13, 1.0, 1.5),
        (5.0 + 2e-12, -1.0, 1.5),
    ] {
        let (mut controller, calls) = fixture(profile_z);
        select(&mut controller, &[LINE_A, LINE_B, LINE_C, LINE_D, TARGET]);
        extrudecut(&mut controller, CommandPayload::ExtrudeCutDepth(depth)).expect("blind cut");
        let calls = calls.lock().unwrap().clone();
        let CutCall::Extrude {
            direction,
            distance,
            profile,
            ..
        } = &calls[0]
        else {
            panic!("the first call must be the extrusion");
        };
        assert!(
            (direction.z - expected_z).abs() < 1e-9,
            "profile z={profile_z}: direction {direction:?} must follow the target centroid"
        );
        assert!((*distance - depth).abs() < 1e-9);
        assert!(line_heights(profile)
            .iter()
            .all(|z| (*z - profile_z).abs() < 1e-9));
    }
}

#[test]
fn a_blind_depth_ignores_the_midplane_tool_flag() {
    let (mut controller, calls) = fixture(0.0);
    controller
        .session
        .set_tool_parameter(ToolParameter::ExtrudeSymmetric, ToolValue::Number(1.0))
        .expect("the flag is a legal stored value");
    select(&mut controller, &[LINE_A, LINE_B, LINE_C, LINE_D, TARGET]);
    extrudecut(&mut controller, CommandPayload::ExtrudeCutDepth(2.0)).expect("blind cut");
    let calls = calls.lock().unwrap().clone();
    let CutCall::Extrude {
        direction,
        distance,
        profile,
        ..
    } = &calls[0]
    else {
        panic!("the first call must be the extrusion");
    };
    assert!((direction.z - 1.0).abs() < 1e-9, "{direction:?}");
    assert!((*distance - 2.0).abs() < 1e-9, "not doubled: {distance}");
    assert!(
        line_heights(profile).iter().all(|z| z.abs() < 1e-9),
        "a blind cut must not center about the profile plane"
    );
    assert!(!controller.session.feature_history[0].symmetric);
}

#[test]
fn invalid_blind_depths_and_wrong_payloads_are_refused_before_writing() {
    let (mut controller, calls) = fixture(0.0);
    select(&mut controller, &[LINE_A, LINE_B, LINE_C, LINE_D, TARGET]);
    let before = revision(&controller);
    for depth in [
        0.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        1_000_000.1,
    ] {
        let text = refusal(
            extrudecut(&mut controller, CommandPayload::ExtrudeCutDepth(depth)).unwrap_err(),
        );
        assert!(
            text.starts_with("extrudecut.depth_invalid:"),
            "depth {depth}: {text}"
        );
    }
    let text = refusal(
        extrudecut(
            &mut controller,
            CommandPayload::Points(vec![p(0.0, 0.0, 0.0)]),
        )
        .unwrap_err(),
    );
    assert!(text.starts_with("extrudecut.payload:"), "{text}");
    assert_eq!(revision(&controller), before, "no revision");
    assert_eq!(undo_depth(&controller), 0, "no undo entry");
    assert!(
        controller.session.feature_history.is_empty(),
        "no applied feature"
    );
    assert!(calls.lock().unwrap().is_empty(), "no kernel call");
}

#[test]
fn blind_cut_keeps_selection_refusals_and_one_undo_restores_the_target() {
    let (mut controller, _calls) = fixture(0.0);
    select(&mut controller, &[LINE_A, LINE_B, LINE_C, LINE_D]);
    let text =
        refusal(extrudecut(&mut controller, CommandPayload::ExtrudeCutDepth(1.0)).unwrap_err());
    assert!(text.starts_with("extrudecut.target_required:"), "{text}");

    select(&mut controller, &[TARGET]);
    let text =
        refusal(extrudecut(&mut controller, CommandPayload::ExtrudeCutDepth(1.0)).unwrap_err());
    assert!(text.starts_with("extrudecut.profile_required:"), "{text}");
    assert_eq!(undo_depth(&controller), 0);

    select(&mut controller, &[LINE_A, LINE_B, LINE_C, LINE_D, TARGET]);
    let before = stored_entity(&controller);
    let before_revision = revision(&controller);
    extrudecut(&mut controller, CommandPayload::ExtrudeCutDepth(2.0)).expect("blind cut");
    assert_eq!(revision(&controller).0, before_revision.0 + 1);
    assert_eq!(undo_depth(&controller), 1);
    dispatch(&mut controller, CommandId::Undo, CommandPayload::None).expect("undo");
    assert_eq!(
        stored_entity(&controller),
        before,
        "one undo restores the target exactly"
    );
    assert_eq!(undo_depth(&controller), 0);
}

#[test]
fn a_blind_cut_and_its_history_round_trip_through_a_snapshot() {
    let (mut controller, _calls) = fixture(0.0);
    select(&mut controller, &[LINE_A, LINE_B, LINE_C, LINE_D, TARGET]);
    extrudecut(&mut controller, CommandPayload::ExtrudeCutDepth(2.0)).expect("blind cut");
    let snapshot = controller.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank document");
    reopened
        .install_snapshot(&snapshot, PersistenceState::untitled(), Some("part".into()))
        .expect("install snapshot");
    assert_eq!(reopened.session.feature_history.len(), 1);
    let row = &reopened.session.feature_history[0];
    assert_eq!(row.operation, cad_db::FeatureOperation::BooleanSubtract);
    assert_eq!(row.target, EntityId(TARGET));
    assert_eq!(row.value, Some(2.0));
    assert!(!row.symmetric);
    let restored = reopened
        .application
        .workspace
        .documents
        .values()
        .find_map(|document| document.drawing.entity(EntityId(TARGET)));
    assert!(
        restored.is_some_and(|entity| matches!(entity.geometry, SemanticGeometry::Body3d(_))),
        "the cut body row must be saved and reopened"
    );
}
