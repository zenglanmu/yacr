
#[test]
fn the_bare_symmetric_through_all_form_keeps_its_doubled_reach() {
    let (mut controller, calls) = fixture(0.0);
    controller
        .session
        .set_tool_parameter(ToolParameter::ExtrudeSymmetric, ToolValue::Number(1.0))
        .expect("the flag is a legal stored value");
    select(&mut controller, &[LINE_A, LINE_B, LINE_C, LINE_D, TARGET]);
    let outcome = extrudecut(&mut controller, CommandPayload::None).expect("symmetric through-all");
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
    assert!((direction.z - 1.0).abs() < 1e-9);
    // Target z in [0,10]: centred through-all is 2 × (10 + 2.5) = 25.
    assert!((*distance - 25.0).abs() < 1e-9, "{distance}");
    assert!(
        line_heights(profile)
            .iter()
            .all(|z| (*z + 12.5).abs() < 1e-9),
        "the through-all cutter is shifted by -distance/2: {:?}",
        line_heights(profile)
    );
    let row = &controller.session.feature_history[0];
    assert_eq!(row.value, Some(25.0));
    assert!(row.symmetric);
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "extrudecut.applied"
            && diagnostic.message.contains("symmetrically")
            && diagnostic.message.contains("25 total")
    }));
}

#[test]
fn invalid_symmetric_totals_and_wrong_payloads_are_refused_before_writing() {
    let (mut controller, calls) = fixture(0.0);
    select(&mut controller, &[LINE_A, LINE_B, LINE_C, LINE_D, TARGET]);
    let before = revision(&controller);
    for total in [
        0.0,
        -1.0,
        -0.001,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        1_000_000.1,
    ] {
        let text = refusal(
            extrudecut(&mut controller, CommandPayload::ExtrudeCutSymmetric(total)).unwrap_err(),
        );
        assert!(
            text.starts_with("extrudecut.depth_invalid:"),
            "total {total}: {text}"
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
fn symmetric_cut_keeps_selection_refusals_and_one_undo_restores_the_target() {
    let (mut controller, _calls) = fixture(0.0);
    select(&mut controller, &[LINE_A, LINE_B, LINE_C, LINE_D]);
    let text =
        refusal(extrudecut(&mut controller, CommandPayload::ExtrudeCutSymmetric(4.0)).unwrap_err());
    assert!(text.starts_with("extrudecut.target_required:"), "{text}");

    select(&mut controller, &[TARGET]);
    let text =
        refusal(extrudecut(&mut controller, CommandPayload::ExtrudeCutSymmetric(4.0)).unwrap_err());
    assert!(text.starts_with("extrudecut.profile_required:"), "{text}");
    assert_eq!(undo_depth(&controller), 0);

    select(&mut controller, &[LINE_A, LINE_B, LINE_C, LINE_D, TARGET]);
    let before = stored_entity(&controller);
    let before_revision = revision(&controller);
    extrudecut(&mut controller, CommandPayload::ExtrudeCutSymmetric(4.0)).expect("symmetric cut");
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
fn a_symmetric_cut_and_its_history_round_trip_through_a_snapshot() {
    let (mut controller, _calls) = fixture(0.0);
    select(&mut controller, &[LINE_A, LINE_B, LINE_C, LINE_D, TARGET]);
    extrudecut(&mut controller, CommandPayload::ExtrudeCutSymmetric(6.0)).expect("symmetric cut");
    let snapshot = controller.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank document");
    reopened
        .install_snapshot(&snapshot, PersistenceState::untitled(), Some("part".into()))
        .expect("install snapshot");
    assert_eq!(reopened.session.feature_history.len(), 1);
    let row = &reopened.session.feature_history[0];
    assert_eq!(row.operation, cad_db::FeatureOperation::BooleanSubtract);
    assert_eq!(row.target, EntityId(TARGET));
    assert_eq!(row.value, Some(6.0));
    assert!(row.symmetric);
    let restored = reopened
        .application
        .workspace
        .documents
        .values()
        .find_map(|document| document.drawing.entity(EntityId(TARGET)));
    assert!(
        restored.is_some_and(|entity| matches!(entity.geometry, SemanticGeometry::Body3d(_))),
        "the symmetric-cut body row must be saved and reopened"
    );
}
