
#[test]
fn undo_after_editing_the_shell_row_restores_the_geometry_and_keeps_the_row_value() {
    let (mut controller, body) = base_with_shell();
    let before_brep = helper::stored_brep(&controller, body);
    let before_revision = helper::revision_of(&controller);
    let before_undo = helper::undo_depth(&controller);

    feature_edit(&mut controller, 1, EDITED_WALL);
    let edited_brep = helper::stored_brep(&controller, body);
    helper::assert_volume(
        &mut controller,
        body,
        shell_volume(EDITED_WALL),
        "volume after editing the shell row",
    );

    helper::execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_eq!(
        helper::stored_brep(&controller, body),
        before_brep,
        "one undo restores the pre-edit shell B-rep exactly"
    );
    assert_eq!(
        controller.session.feature_history[0].value,
        Some(helper::EXTRUDE_DISTANCE),
        "undo re-derives the base distance from the restored body"
    );
    assert_shell_row(&controller, body, 1, EDITED_WALL);
    assert_eq!(
        helper::revision_of(&controller),
        Revision(before_revision.0 + 2),
        "FEATUREEDIT and UNDO each bump the revision once"
    );
    assert_eq!(
        helper::undo_depth(&controller),
        before_undo,
        "undo pops the FEATUREEDIT step"
    );
    helper::assert_volume(
        &mut controller,
        body,
        shell_volume(DEFAULT_WALL),
        "volume after undo",
    );

    helper::execute(&mut controller, CommandId::Redo, CommandPayload::None).expect("REDO");
    assert_eq!(
        helper::stored_brep(&controller, body),
        edited_brep,
        "redo restores the edited shell B-rep exactly"
    );
    assert_shell_row(&controller, body, 1, EDITED_WALL);
    assert_eq!(
        helper::revision_of(&controller),
        Revision(before_revision.0 + 3),
        "REDO bumps the revision once"
    );
    assert_eq!(
        helper::undo_depth(&controller),
        before_undo + 1,
        "redo re-pushes the FEATUREEDIT step"
    );
    helper::assert_volume(
        &mut controller,
        body,
        shell_volume(EDITED_WALL),
        "volume after redo",
    );
}

#[test]
fn a_reopened_edited_shell_chain_keeps_the_wall_and_rebuilds_again() {
    let (mut controller, body) = base_with_shell();
    feature_edit(&mut controller, 1, EDITED_WALL);
    helper::assert_volume(
        &mut controller,
        body,
        shell_volume(EDITED_WALL),
        "edited shell before snapshot",
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    assert!(
        snapshot.has_kernel_record(),
        "the archive needs the minor-57 kernel-record tier"
    );
    let mut reopened = helper::reopen_snapshot(&snapshot);

    assert_eq!(
        reopened.session.feature_history.len(),
        2,
        "both applied rows survive the snapshot"
    );
    helper::assert_base_row(&reopened, body, helper::EXTRUDE_DISTANCE);
    assert_shell_row(&reopened, body, 1, EDITED_WALL);
    assert!(
        helper::stored_brep(&reopened, body).kernel_record.is_some(),
        "the edited shell body's kernel record survives reopen"
    );
    helper::assert_volume(
        &mut reopened,
        body,
        shell_volume(EDITED_WALL),
        "reopened edited-shell volume",
    );

    let outcome = feature_edit(&mut reopened, 1, REOPENED_WALL);
    assert_eq!(
        outcome.objects,
        vec![ObjectId(body.0)],
        "the reopened edit replaces the target body"
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "feature.edited"),
        "the reopened edit reports feature.edited: {:?}",
        outcome.diagnostics
    );
    helper::assert_base_row(&reopened, body, helper::EXTRUDE_DISTANCE);
    assert_shell_row(&reopened, body, 1, REOPENED_WALL);
    let brep = helper::stored_brep(&reopened, body);
    assert_shell_brep(&brep, "reopened FEATUREEDIT shell wall 4");
    helper::assert_volume(
        &mut reopened,
        body,
        shell_volume(REOPENED_WALL),
        "reopened rebuild volume at the new shell wall",
    );
}

#[test]
fn feature_edit_of_a_shell_row_replays_a_downstream_cut() {
    let (mut controller, body) = base_with_shell();
    let profile = create_circle_profile(&mut controller, CUT_CENTER_X, CUT_CENTER_Y, CUT_RADIUS);
    select_entities(&mut controller, &[body, profile]);
    let outcome = helper::execute(
        &mut controller,
        CommandId::Extended(ExtendedCommandId::ExtrudeCut),
        CommandPayload::ExtrudeCutDepth(CUT_DEPTH),
    )
    .expect("EXTRUDECUT");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "extrudecut.applied"),
        "the cut applies to the shelled body: {:?}",
        outcome.diagnostics
    );

    assert_eq!(
        controller.session.feature_history.len(),
        3,
        "base + shell + cut rows"
    );
    helper::assert_base_row(&controller, body, helper::EXTRUDE_DISTANCE);
    assert_shell_row(&controller, body, 1, DEFAULT_WALL);
    helper::assert_cut_row(&controller, body, profile, CUT_DEPTH, 2);
    helper::assert_volume(
        &mut controller,
        body,
        shell_cut_volume(DEFAULT_WALL),
        "shelled box with a blind bottom cut",
    );

    let before_brep = helper::stored_brep(&controller, body);
    let before_revision = helper::revision_of(&controller);
    let before_undo = helper::undo_depth(&controller);

    let outcome = feature_edit(&mut controller, 1, EDITED_WALL);
    assert_eq!(
        outcome.objects,
        vec![ObjectId(body.0)],
        "the rebuilt chain replaces the target body"
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "feature.edited"),
        "the edit reports feature.edited: {:?}",
        outcome.diagnostics
    );
    helper::assert_history_step(
        &controller,
        before_revision,
        before_undo,
        1,
        "FEATUREEDIT shell with downstream cut",
    );
    assert_eq!(
        controller.session.feature_history.len(),
        3,
        "the downstream cut row stays in the chain"
    );
    helper::assert_base_row(&controller, body, helper::EXTRUDE_DISTANCE);
    assert_shell_row(&controller, body, 1, EDITED_WALL);
    helper::assert_cut_row(&controller, body, profile, CUT_DEPTH, 2);
    let edited_brep = helper::stored_brep(&controller, body);
    assert_shell_brep(&edited_brep, "FEATUREEDIT shell wall 3 with downstream cut");
    helper::assert_volume(
        &mut controller,
        body,
        shell_cut_volume(EDITED_WALL),
        "thickened shell with the replayed cut",
    );
    assert!(
        (shell_cut_volume(EDITED_WALL) - shell_cut_volume(DEFAULT_WALL)).abs() > 100.0,
        "the wall edit changes the cut body volume: {} vs {}",
        shell_cut_volume(EDITED_WALL),
        shell_cut_volume(DEFAULT_WALL)
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    assert!(
        snapshot.has_kernel_record(),
        "the archive needs the minor-57 kernel-record tier"
    );
    let mut reopened = helper::reopen_snapshot(&snapshot);
    assert_eq!(
        reopened.session.feature_history.len(),
        3,
        "all three applied rows survive the snapshot"
    );
    helper::assert_base_row(&reopened, body, helper::EXTRUDE_DISTANCE);
    assert_shell_row(&reopened, body, 1, EDITED_WALL);
    helper::assert_cut_row(&reopened, body, profile, CUT_DEPTH, 2);
    assert!(
        helper::stored_brep(&reopened, body).kernel_record.is_some(),
        "the edited shell+cut body's kernel record survives reopen"
    );
    helper::assert_volume(
        &mut reopened,
        body,
        shell_cut_volume(EDITED_WALL),
        "reopened thickened-shell cut volume",
    );

    helper::execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_eq!(
        helper::stored_brep(&controller, body),
        before_brep,
        "one undo restores the pre-edit shell+cut B-rep exactly"
    );
    assert_eq!(
        controller.session.feature_history[0].value,
        Some(helper::EXTRUDE_DISTANCE),
        "undo re-derives the base distance from the restored body"
    );
    assert_shell_row(&controller, body, 1, EDITED_WALL);
    helper::assert_cut_row(&controller, body, profile, CUT_DEPTH, 2);
    assert_eq!(
        helper::revision_of(&controller),
        Revision(before_revision.0 + 2),
        "FEATUREEDIT and UNDO each bump the revision once"
    );
    assert_eq!(
        helper::undo_depth(&controller),
        before_undo,
        "undo pops the FEATUREEDIT step"
    );
    helper::assert_volume(
        &mut controller,
        body,
        shell_cut_volume(DEFAULT_WALL),
        "volume after undo",
    );
}

#[test]
fn editing_a_shell_row_leaves_another_target_body_unchanged() {
    let mut controller = two_rectangle_controller();
    let body_a = extrude_profile(&mut controller, &BASE_LINE_IDS, helper::EXTRUDE_DISTANCE);
    let body_b = extrude_profile(&mut controller, &SECOND_LINE_IDS, SECOND_EXTRUDE_DISTANCE);
    helper::assert_volume(
        &mut controller,
        body_a,
        helper::base_volume(),
        "target A base",
    );
    helper::assert_volume(&mut controller, body_b, SECOND_VOLUME, "target B base");

    select_entities(&mut controller, &[body_a]);
    let outcome = shell_selected(&mut controller);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "shell.applied"),
        "the shell applies to target A: {:?}",
        outcome.diagnostics
    );

    assert_eq!(
        controller.session.feature_history.len(),
        3,
        "two base extrudes + one shell row"
    );
    {
        let rows = &controller.session.feature_history;
        assert_eq!(rows[0].order, 0);
        assert_eq!(rows[0].operation, FeatureOperation::Extrude);
        assert_eq!(rows[0].target, body_a);
        assert_eq!(
            rows[0].inputs,
            BASE_LINE_IDS
                .iter()
                .map(|id| EntityId(*id))
                .collect::<Vec<_>>()
        );
        assert_eq!(rows[0].value, Some(helper::EXTRUDE_DISTANCE));
        assert_eq!(rows[1].order, 1);
        assert_eq!(rows[1].operation, FeatureOperation::Extrude);
        assert_eq!(rows[1].target, body_b);
        assert_eq!(
            rows[1].inputs,
            SECOND_LINE_IDS
                .iter()
                .map(|id| EntityId(*id))
                .collect::<Vec<_>>()
        );
        assert_eq!(rows[1].value, Some(SECOND_EXTRUDE_DISTANCE));
        assert_eq!(rows[2].order, 2);
        assert_eq!(rows[2].operation, FeatureOperation::Shell);
        assert_eq!(rows[2].target, body_a);
        assert!(rows[2].inputs.is_empty());
        assert_eq!(rows[2].value, Some(DEFAULT_WALL));
    }
    helper::assert_volume(
        &mut controller,
        body_a,
        shell_volume(DEFAULT_WALL),
        "target A shelled",
    );
    helper::assert_volume(
        &mut controller,
        body_b,
        SECOND_VOLUME,
        "target B unchanged by target A's shell",
    );

    let before_brep_a = helper::stored_brep(&controller, body_a);
    let before_brep_b = helper::stored_brep(&controller, body_b);
    let before_revision = helper::revision_of(&controller);
    let before_undo = helper::undo_depth(&controller);

    let outcome = feature_edit(&mut controller, 2, EDITED_WALL);
    assert_eq!(
        outcome.objects,
        vec![ObjectId(body_a.0)],
        "the edit rebuilds only target A"
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "feature.edited"),
        "the edit reports feature.edited: {:?}",
        outcome.diagnostics
    );
    helper::assert_history_step(
        &controller,
        before_revision,
        before_undo,
        1,
        "FEATUREEDIT target A shell",
    );

    assert_eq!(
        controller.session.feature_history.len(),
        3,
        "the other target's row stays in the history"
    );
    helper::assert_base_row(&controller, body_a, helper::EXTRUDE_DISTANCE);
    assert_shell_row(&controller, body_a, 2, EDITED_WALL);
    {
        let rows = &controller.session.feature_history;
        assert_eq!(rows[1].order, 1);
        assert_eq!(rows[1].operation, FeatureOperation::Extrude);
        assert_eq!(rows[1].target, body_b);
        assert_eq!(
            rows[1].inputs,
            SECOND_LINE_IDS
                .iter()
                .map(|id| EntityId(*id))
                .collect::<Vec<_>>()
        );
        assert_eq!(rows[1].value, Some(SECOND_EXTRUDE_DISTANCE));
    }
    helper::assert_volume(
        &mut controller,
        body_a,
        shell_volume(EDITED_WALL),
        "target A after the shell edit",
    );
    helper::assert_volume(
        &mut controller,
        body_b,
        SECOND_VOLUME,
        "target B volume unchanged by target A's edit",
    );
    assert_eq!(
        helper::stored_brep(&controller, body_b),
        before_brep_b,
        "target B's exact B-rep is untouched"
    );
    assert_ne!(
        helper::stored_brep(&controller, body_a),
        before_brep_a,
        "target A's exact B-rep changed"
    );
    assert!(
        helper::stored_brep(&controller, body_a)
            .kernel_record
            .is_some(),
        "target A keeps its kernel record"
    );
}
