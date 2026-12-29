
#[test]
fn editing_reordering_and_deleting_downstream_cuts_replay_the_revolve_base() {
    let mut controller = controller();
    let body = revolve_base(&mut controller);
    cut_profile(&mut controller, body, &CUT_ONE_IDS);
    cut_profile(&mut controller, body, &CUT_TWO_IDS);
    helper::assert_volume(
        &mut controller,
        body,
        TWO_CUT_VOLUME,
        "revolve base plus two through cuts",
    );
    assert_eq!(controller.session.feature_history.len(), 3);
    assert_eq!(
        controller.session.feature_history[1].value, None,
        "cut 1 is through-all"
    );
    assert_eq!(
        controller.session.feature_history[2].value, None,
        "cut 2 is through-all"
    );

    // Editing cut 1 to a blind depth 12 still spans the tube height (z −4..4
    // from the profile plane z = −5) and rebuilds through the revolve base.
    edit(&mut controller, 1, 12.0).expect("edit cut 1 to a blind depth");
    assert_eq!(
        controller.session.feature_history[1].value,
        Some(12.0),
        "the edited blind depth lands on the cut row"
    );
    helper::assert_volume(
        &mut controller,
        body,
        TWO_CUT_VOLUME,
        "blind 12 removes the same ring slice",
    );

    // Swap the two downstream cuts: the chain replays through the revolve base.
    helper::feature_reorder(&mut controller, 1, 2);
    let order_one = controller
        .session
        .feature_history
        .iter()
        .find(|row| row.order == 1)
        .expect("order 1 row");
    let order_two = controller
        .session
        .feature_history
        .iter()
        .find(|row| row.order == 2)
        .expect("order 2 row");
    assert_eq!(
        order_one.operation,
        FeatureOperation::BooleanSubtract,
        "the swapped rows are both cuts"
    );
    assert_eq!(
        order_two.operation,
        FeatureOperation::BooleanSubtract,
        "the swapped rows are both cuts"
    );
    assert_eq!(
        order_one.value, None,
        "the through-all cut moved to order 1"
    );
    assert_eq!(
        order_two.value,
        Some(12.0),
        "the blind cut moved to order 2 with its depth"
    );
    helper::assert_volume(
        &mut controller,
        body,
        TWO_CUT_VOLUME,
        "reordering the cuts keeps both ring slices removed",
    );

    // Deleting order 1 (the through-all cut) leaves the blind cut: 150π − 15π.
    helper::feature_delete(&mut controller, 1);
    assert_eq!(
        controller.session.feature_history.len(),
        2,
        "the deleted cut row is gone"
    );
    helper::assert_volume(
        &mut controller,
        body,
        CUT_VOLUME,
        "deleting a downstream cut replays the revolve base and the remaining cut",
    );
}

#[test]
fn a_reopened_revolve_chain_keeps_its_row_and_rebuilds_again() {
    let mut controller = controller();
    let body = revolve_base(&mut controller);
    helper::assert_volume(
        &mut controller,
        body,
        FULL_VOLUME,
        "full-turn revolve before the snapshot",
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let mut reopened = helper::reopen_snapshot(&snapshot);
    assert_eq!(
        reopened.session.feature_history.len(),
        1,
        "the revolve row survives the snapshot"
    );
    let row = reopened.session.feature_history[0].clone();
    assert_eq!(row.order, 0);
    assert_eq!(row.operation, FeatureOperation::Revolve);
    assert_eq!(row.target, body);
    assert_eq!(
        row.inputs,
        PROFILE_IDS
            .iter()
            .map(|id| EntityId(*id))
            .collect::<Vec<_>>()
    );
    assert_eq!(row.value, Some(360.0));

    // The reopened chain still refuses a partial-angle rebuild explicitly and
    // keeps its geometry; a full-turn rebuild succeeds through the row.
    let revision = helper::revision_of(&reopened);
    let error = edit(&mut reopened, 0, 90.0).expect_err("the reopened partial angle is refused");
    let text = helper::refusal(error);
    assert!(text.contains("solid.lift_unsupported"), "{text}");
    assert_eq!(helper::revision_of(&reopened), revision);
    assert_eq!(reopened.session.feature_history[0].value, Some(360.0));
    helper::assert_volume(
        &mut reopened,
        body,
        FULL_VOLUME,
        "the reopened chain keeps its full-turn body",
    );
    edit(&mut reopened, 0, 360.0).expect("the reopened full-turn chain rebuilds");
    assert_eq!(reopened.session.feature_history[0].value, Some(360.0));
    helper::assert_volume(
        &mut reopened,
        body,
        FULL_VOLUME,
        "the reopened revolve base rebuilds through its row",
    );
}

#[test]
fn deleting_the_revolve_base_removes_the_body_and_undo_restores_it() {
    let mut controller = controller();
    let body = revolve_base(&mut controller);
    helper::assert_volume(&mut controller, body, FULL_VOLUME, "revolve base");

    helper::feature_delete(&mut controller, 0);
    assert!(
        controller.drawing().unwrap().entity(body).is_none(),
        "deleting the revolve base removes the body"
    );
    assert!(
        controller.session.feature_history.is_empty(),
        "every row for the target is gone"
    );

    undo(&mut controller);
    assert!(
        controller.drawing().unwrap().entity(body).is_some(),
        "undo restores the body"
    );
    assert!(
        controller.session.feature_history.is_empty(),
        "the removed rows stay removed"
    );
    helper::assert_volume(
        &mut controller,
        body,
        FULL_VOLUME,
        "undo restores the revolve body",
    );
}

#[test]
fn revolve_about_a_recorded_construction_axis_rebuilds_the_same_tube() {
    let mut controller = axis_controller();
    let mut ids: Vec<u128> = AXIS_PROFILE_IDS.to_vec();
    ids.push(AXIS_ID);
    let refs = refs(&controller, &ids);
    controller.session.selection.replace(refs.clone());
    let outcome = helper::execute(
        &mut controller,
        CommandId::Extended(ExtendedCommandId::Revolve),
        CommandPayload::ProfileRefs(refs),
    )
    .expect("REVOLVE about the construction axis");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "revolve.applied"),
        "{:?}",
        outcome.diagnostics
    );
    let body = EntityId(outcome.objects[0].0);
    helper::assert_volume(
        &mut controller,
        body,
        AXIS_FULL_VOLUME,
        "tube about the construction line",
    );
    let row = controller.session.feature_history[0].clone();
    assert_eq!(row.operation, FeatureOperation::Revolve);
    assert_eq!(row.target, body);
    assert_eq!(
        row.inputs,
        ids.iter().map(|id| EntityId(*id)).collect::<Vec<_>>(),
        "the construction axis is one of the recorded inputs"
    );
    assert_eq!(row.value, Some(360.0));

    let revision = helper::revision_of(&controller);
    let error = edit(&mut controller, 0, 180.0)
        .expect_err("the construction-axis partial angle is refused by the lift");
    let text = helper::refusal(error);
    assert!(text.contains("solid.lift_unsupported"), "{text}");
    assert_eq!(helper::revision_of(&controller), revision);
    assert_eq!(controller.session.feature_history[0].value, Some(360.0));
    helper::assert_volume(
        &mut controller,
        body,
        AXIS_FULL_VOLUME,
        "the construction-axis tube keeps its full-turn body",
    );
}
