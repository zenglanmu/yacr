
/// A real applied chain built by the commands themselves: EXTRUDE 20 then
/// EXTRUDECUT 5 on the new body.
fn applied_blind_chain() -> (HostController, Arc<Mutex<Vec<CutCall>>>, u128) {
    let (mut controller, calls) = fixture(0.0);
    controller
        .session
        .set_tool_parameter(ToolParameter::ExtrudeDistance, ToolValue::Number(20.0))
        .expect("the distance is a legal stored value");
    let profile: Vec<SelectionRef> = [LINE_A, LINE_B, LINE_C, LINE_D]
        .iter()
        .map(|&id| ref_of(&controller, id))
        .collect();
    let outcome = extrude(&mut controller, profile).expect("the base extrude runs");
    let target = outcome.objects[0].0;
    select(&mut controller, &[LINE_A, LINE_B, LINE_C, LINE_D, target]);
    extrudecut(&mut controller, CommandPayload::ExtrudeCutDepth(5.0)).expect("the blind cut runs");
    (controller, calls, target)
}

#[test]
fn editing_the_base_replays_a_downstream_blind_cut_at_its_depth() {
    let (mut controller, calls) = history_chain(0.0, Some(5.0));
    feature_edit(&mut controller, 0, 30.0).expect("the base rebuilds");
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 3, "base + cutter + subtract: {calls:?}");
    assert_eq!(calls[2], CutCall::Subtract);
    let (base_distance, _, _) = extract_cutter(&calls, 0);
    assert!((base_distance - 30.0).abs() < 1e-9, "base {base_distance}");
    let (distance, direction, profile) = extract_cutter(&calls, 1);
    assert!(
        (distance - 5.0).abs() < 1e-9,
        "the blind cut must keep its recorded depth 5, got {distance}"
    );
    assert!(
        (direction.z - 1.0).abs() < 1e-9,
        "the rebuilt body spans z in [0, 30], above the z=0 profile: {direction:?}"
    );
    assert!(
        profile.iter().all(|curve| matches!(
            curve,
            BrepCurve::Line { start, .. } if start.z.abs() < 1e-9
        )),
        "a blind cutter starts on the profile plane and must not be centered"
    );
    let row = &controller.session.feature_history[1];
    assert_eq!(
        row.value,
        Some(5.0),
        "the history row keeps the blind depth"
    );
    assert!(!row.symmetric, "a blind cut stays one-sided");
}

#[test]
fn editing_the_base_recomputes_a_downstream_through_all_cut() {
    let (mut controller, calls) = history_chain(0.0, None);
    feature_edit(&mut controller, 0, 30.0).expect("the base rebuilds");
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 3, "base + cutter + subtract: {calls:?}");
    assert_eq!(calls[2], CutCall::Subtract);
    let (base_distance, _, _) = extract_cutter(&calls, 0);
    assert!((base_distance - 30.0).abs() < 1e-9, "base {base_distance}");
    let (distance, direction, _) = extract_cutter(&calls, 1);
    // The fake base body spans z in [0, 30]; the profile sits at z = 0, so the
    // margin is max(30 * 0.25, 1) = 7.5 and the through-all reach is 30 + 7.5.
    assert!(
        (distance - 37.5).abs() < 1e-9,
        "the through-all reach must be recomputed from the current body, got {distance}"
    );
    assert!(
        (direction.z - 1.0).abs() < 1e-9,
        "the profile is below the target centroid: {direction:?}"
    );
    assert_eq!(
        controller.session.feature_history[1].value, None,
        "a through-all row must stay through-all for the next rebuild"
    );
}

#[test]
fn a_blind_cut_chooses_its_direction_from_the_rebuilt_body_centroid() {
    // The profile plane sits at z = 12; the fake base body spans z in
    // [0, new_base], so the centroid is 15 for a 30-thick base (above the
    // plane, +Z) and 7.5 for a 15-thick base (below the plane, -Z).
    for (new_base, expected_z) in [(30.0, 1.0), (15.0, -1.0)] {
        let (mut controller, calls) = history_chain(12.0, Some(5.0));
        feature_edit(&mut controller, 0, new_base).expect("the base rebuilds");
        let calls = calls.lock().unwrap().clone();
        assert_eq!(calls.len(), 3, "base + cutter + subtract: {calls:?}");
        let (distance, direction, profile) = extract_cutter(&calls, 1);
        assert!(
            (distance - 5.0).abs() < 1e-9,
            "base {new_base}: blind depth {distance}"
        );
        assert!(
            (direction.z - expected_z).abs() < 1e-9,
            "base {new_base}: centroid side must pick {expected_z}, got {direction:?}"
        );
        assert!(
            profile.iter().all(|curve| matches!(
                curve,
                BrepCurve::Line { start, .. } if (start.z - 12.0).abs() < 1e-9
            )),
            "base {new_base}: the blind cutter starts on the z=12 profile plane"
        );
    }
}

#[test]
fn invalid_recorded_blind_depths_are_refused_without_writing() {
    for bad in [-1.0, 0.0, f64::NAN, f64::INFINITY, 1_000_000.1] {
        let (mut controller, calls) = history_chain(0.0, Some(bad));
        let before_geometry = stored_entity(&controller).geometry;
        let before_revision = revision(&controller);
        let before_undo = undo_depth(&controller);
        let error = feature_edit(&mut controller, 0, 30.0)
            .expect_err("an invalid recorded blind depth is refused");
        let text = refusal(error);
        assert!(
            text.starts_with("extrudecut.depth_invalid:"),
            "{bad}: {text}"
        );
        assert_eq!(
            revision(&controller),
            before_revision,
            "{bad} must not write a revision"
        );
        assert_eq!(
            undo_depth(&controller),
            before_undo,
            "{bad} must not push undo"
        );
        assert_eq!(
            stored_entity(&controller).geometry,
            before_geometry,
            "{bad} must not change the body"
        );
        assert_eq!(
            controller.session.feature_history[1]
                .value
                .map(f64::to_bits),
            Some(bad.to_bits()),
            "{bad} keeps the recorded row"
        );
        let calls = calls.lock().unwrap().clone();
        assert_eq!(
            calls.len(),
            1,
            "{bad}: only the base extrusion ran before refusing"
        );
    }
}

#[test]
fn editing_a_cut_row_validates_the_depth_before_the_kernel() {
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, 1_000_000.1] {
        let (mut controller, calls) = history_chain(0.0, Some(5.0));
        let before_geometry = stored_entity(&controller).geometry;
        let before_revision = revision(&controller);
        let before_undo = undo_depth(&controller);
        let before_history = controller.session.feature_history.clone();
        let error =
            feature_edit(&mut controller, 1, bad).expect_err("an invalid cut edit is refused");
        let text = refusal(error);
        assert!(text.starts_with("feature.edit_value:"), "{bad}: {text}");
        assert_eq!(
            revision(&controller),
            before_revision,
            "{bad} must not write a revision"
        );
        assert_eq!(
            undo_depth(&controller),
            before_undo,
            "{bad} must not push undo"
        );
        assert_eq!(
            stored_entity(&controller).geometry,
            before_geometry,
            "{bad} must not change the body"
        );
        assert_eq!(
            controller.session.feature_history, before_history,
            "{bad} must not change the history"
        );
        assert!(
            calls.lock().unwrap().is_empty(),
            "{bad}: the edit value is refused before the kernel runs"
        );
    }

    let (mut controller, calls) = history_chain(0.0, Some(5.0));
    feature_edit(&mut controller, 1, 1_000_000.0).expect("the upper bound is inclusive");
    assert_eq!(
        controller.session.feature_history[1].value,
        Some(1_000_000.0),
        "the edited cut row keeps the accepted bound"
    );
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 3, "base + cutter + subtract: {calls:?}");
    let (distance, direction, _) = extract_cutter(&calls, 1);
    assert!(
        (distance - 1_000_000.0).abs() < 1e-9,
        "cutter depth {distance}"
    );
    assert!((direction.z - 1.0).abs() < 1e-9, "{direction:?}");
    assert_eq!(calls[2], CutCall::Subtract);
}

#[test]
fn editing_a_shell_row_validates_the_wall_before_the_kernel() {
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, 1_000_000.1] {
        let (mut controller, calls) = shell_chain(0.0, Some(2.0));
        let before_geometry = stored_entity(&controller).geometry;
        let before_revision = revision(&controller);
        let before_undo = undo_depth(&controller);
        let before_history = controller.session.feature_history.clone();
        let error =
            feature_edit(&mut controller, 1, bad).expect_err("an invalid shell edit is refused");
        let text = refusal(error);
        assert!(text.starts_with("feature.edit_value:"), "{bad}: {text}");
        assert!(
            text.contains("the shell wall must be finite, positive and at most 1000000"),
            "{bad}: {text}"
        );
        assert_eq!(
            revision(&controller),
            before_revision,
            "{bad} must not write a revision"
        );
        assert_eq!(
            undo_depth(&controller),
            before_undo,
            "{bad} must not push undo"
        );
        assert_eq!(
            stored_entity(&controller).geometry,
            before_geometry,
            "{bad} must not change the body"
        );
        assert_eq!(
            controller.session.feature_history, before_history,
            "{bad} must not change the history"
        );
        assert!(
            calls.lock().unwrap().is_empty(),
            "{bad}: the edit value is refused before the kernel runs"
        );
    }

    // The upper bound itself passes validation: the rebuild starts (the base
    // extrusion runs) and only the fake box's geometry refuses a 1e6 wall.
    let (mut controller, calls) = shell_chain(0.0, Some(2.0));
    let before_revision = revision(&controller);
    let before_undo = undo_depth(&controller);
    let before_history = controller.session.feature_history.clone();
    let error = feature_edit(&mut controller, 1, 1_000_000.0)
        .expect_err("a 1e6 wall does not fit the fake box");
    let text = refusal(error);
    assert!(text.starts_with("shell.wall_too_large:"), "{text}");
    assert!(!text.starts_with("feature.edit_value:"), "{text}");
    assert_eq!(
        revision(&controller),
        before_revision,
        "the failed rebuild must not write a revision"
    );
    assert_eq!(
        undo_depth(&controller),
        before_undo,
        "the failed rebuild must not push undo"
    );
    assert_eq!(
        controller.session.feature_history, before_history,
        "the failed rebuild must not change the history"
    );
    let calls = calls.lock().unwrap().clone();
    assert_eq!(
        calls.len(),
        1,
        "validation accepts 1e6 and only the base extrusion runs: {calls:?}"
    );
}

#[test]
fn an_applied_blind_cut_replays_after_feature_editing_its_base() {
    let (mut controller, calls, target) = applied_blind_chain();
    assert_eq!(controller.session.feature_history.len(), 2);
    let row = &controller.session.feature_history[1];
    assert_eq!(row.operation, cad_db::FeatureOperation::BooleanSubtract);
    assert_eq!(row.value, Some(5.0), "EXTRUDECUT 5 records its blind depth");
    assert!(!row.symmetric);
    calls.lock().unwrap().clear();
    let outcome = feature_edit(&mut controller, 0, 30.0).expect("the base rebuilds");
    assert_eq!(outcome.objects, vec![ObjectId(target)]);
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 3, "base + cutter + subtract: {calls:?}");
    let (base_distance, _, _) = extract_cutter(&calls, 0);
    assert!((base_distance - 30.0).abs() < 1e-9, "base {base_distance}");
    let (distance, direction, _) = extract_cutter(&calls, 1);
    assert!(
        (distance - 5.0).abs() < 1e-9,
        "the applied blind cut keeps depth 5, got {distance}"
    );
    assert!((direction.z - 1.0).abs() < 1e-9, "{direction:?}");
    assert_eq!(calls[2], CutCall::Subtract);
    assert_eq!(controller.session.feature_history[0].value, Some(30.0));
    assert_eq!(controller.session.feature_history[1].value, Some(5.0));
}

#[test]
fn a_saved_blind_cut_still_rebuilds_blind_after_reopen() {
    let (controller, setup_calls, _target) = applied_blind_chain();
    let snapshot = controller.snapshot_document().expect("snapshot");
    assert_eq!(setup_calls.lock().unwrap().len(), 3, "setup chain ran");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank document");
    reopened
        .install_snapshot(&snapshot, PersistenceState::untitled(), Some("part".into()))
        .expect("install snapshot");
    assert_eq!(reopened.session.feature_history.len(), 2);
    assert_eq!(
        reopened.session.feature_history[1].operation,
        cad_db::FeatureOperation::BooleanSubtract
    );
    assert_eq!(reopened.session.feature_history[1].value, Some(5.0));
    let calls = Arc::new(Mutex::new(Vec::new()));
    reopened
        .application
        .set_solid_modeler(Some(Arc::new(FakeCutModeler {
            calls: calls.clone(),
        })));
    feature_edit(&mut reopened, 0, 30.0).expect("the reopened base rebuilds");
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 3, "base + cutter + subtract: {calls:?}");
    let (base_distance, _, _) = extract_cutter(&calls, 0);
    assert!((base_distance - 30.0).abs() < 1e-9, "base {base_distance}");
    let (distance, direction, _) = extract_cutter(&calls, 1);
    assert!(
        (distance - 5.0).abs() < 1e-9,
        "the reopened blind cut keeps depth 5, got {distance}"
    );
    assert!((direction.z - 1.0).abs() < 1e-9, "{direction:?}");
    assert_eq!(calls[2], CutCall::Subtract);
    assert_eq!(reopened.session.feature_history[1].value, Some(5.0));
}
