
#[test]
fn suppressing_two_cut_rows_rebuilds_the_prefix_before_each_first_suppressed_row() {
    let (mut controller, body, first, second) = helper::base_with_two_blind_cuts();

    helper::feature_suppress(&mut controller, 1);
    helper::assert_volume(
        &mut controller,
        body,
        helper::base_volume(),
        "the first suppressed cut skips the second one as well",
    );
    assert!(helper::body_is_hidden(&controller, body));
    assert!(controller.session.feature_history[1].suppressed);
    assert!(!controller.session.feature_history[2].suppressed);

    helper::feature_suppress(&mut controller, 2);
    helper::assert_volume(
        &mut controller,
        body,
        helper::base_volume(),
        "suppressing the second row keeps the first suppressed prefix",
    );
    assert!(controller.session.feature_history[1].suppressed);
    assert!(controller.session.feature_history[2].suppressed);
    assert!(helper::body_is_hidden(&controller, body));

    helper::feature_unsuppress(&mut controller, 1);
    helper::assert_volume(
        &mut controller,
        body,
        helper::blind_cut_volume(),
        "releasing the first cut leaves the second suppressed",
    );
    assert!(!controller.session.feature_history[1].suppressed);
    assert!(controller.session.feature_history[2].suppressed);
    assert!(
        helper::body_is_hidden(&controller, body),
        "a remaining suppressed row still hides the target"
    );

    helper::feature_unsuppress(&mut controller, 2);
    helper::assert_volume(
        &mut controller,
        body,
        helper::two_cut_volume(),
        "releasing the last suppressed row restores the full chain",
    );
    assert!(helper::body_is_by_layer(&controller, body));
    assert!(!controller.session.feature_history[1].suppressed);
    assert!(!controller.session.feature_history[2].suppressed);
    assert_eq!(controller.session.feature_history.len(), 3);
    helper::assert_base_row(&controller, body, helper::EXTRUDE_DISTANCE);
    helper::assert_cut_row(&controller, body, first, helper::FIRST_DEPTH, 1);
    helper::assert_cut_row(&controller, body, second, helper::SECOND_DEPTH, 2);
}

#[test]
fn suppressing_the_base_row_stays_display_only_and_releasing_it_replays_the_chain() {
    let (mut controller, body, profile) = helper::base_with_blind_cut();
    let before_brep = helper::stored_brep(&controller, body);
    let before_revision = helper::revision_of(&controller);
    let before_undo = helper::undo_depth(&controller);

    let outcome = helper::feature_suppress(&mut controller, 0);
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    helper::assert_history_step(
        &controller,
        before_revision,
        before_undo,
        1,
        "FEATURESUPPRESS base",
    );
    assert!(controller.session.feature_history[0].suppressed);
    assert!(!controller.session.feature_history[1].suppressed);
    assert!(helper::body_is_hidden(&controller, body));
    assert_eq!(
        helper::stored_brep(&controller, body),
        before_brep,
        "suppressing the base row does not rebuild the body"
    );
    helper::assert_volume(
        &mut controller,
        body,
        helper::blind_cut_volume(),
        "the base suppression keeps the blind-cut geometry",
    );

    let before_revision = helper::revision_of(&controller);
    let before_undo = helper::undo_depth(&controller);
    helper::feature_unsuppress(&mut controller, 0);
    helper::assert_history_step(
        &controller,
        before_revision,
        before_undo,
        1,
        "FEATUREUNSUPPRESS base",
    );
    assert!(!controller.session.feature_history[0].suppressed);
    assert!(helper::body_is_by_layer(&controller, body));
    helper::assert_volume(
        &mut controller,
        body,
        helper::blind_cut_volume(),
        "releasing the base row rebuilds the full chain",
    );
    helper::assert_cut_row(&controller, body, profile, helper::FIRST_DEPTH, 1);
}

#[test]
fn suppressing_a_downstream_row_without_a_modeler_refuses_without_writing() {
    let (mut controller, body, profile) = helper::base_with_blind_cut();
    let before_brep = helper::stored_brep(&controller, body);
    let before_revision = helper::revision_of(&controller);
    let before_undo = helper::undo_depth(&controller);
    let before_history = controller.session.feature_history.clone();
    controller.application.set_solid_modeler(None);

    let error = helper::execute(
        &mut controller,
        CommandId::FeatureSuppress,
        CommandPayload::FeatureToggle {
            order: 1,
            suppressed: true,
        },
    )
    .expect_err("a downstream rebuild needs the modeler");
    let text = helper::refusal(error);
    assert!(text.contains("solid-modeler"), "{text}");
    assert_eq!(
        helper::revision_of(&controller),
        before_revision,
        "the refused suppression writes no revision"
    );
    assert_eq!(
        helper::undo_depth(&controller),
        before_undo,
        "the refused suppression pushes no undo step"
    );
    assert_eq!(
        controller.session.feature_history, before_history,
        "the refused suppression leaves the rows untouched"
    );
    assert_eq!(
        helper::stored_brep(&controller, body),
        before_brep,
        "the refused suppression leaves the body untouched"
    );
    assert!(
        helper::body_is_by_layer(&controller, body),
        "the refused suppression leaves the display state untouched"
    );

    // The base row still takes the display-only fallback without the modeler.
    let outcome = helper::feature_suppress(&mut controller, 0);
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert!(controller.session.feature_history[0].suppressed);
    assert!(!controller.session.feature_history[1].suppressed);
    assert!(helper::body_is_hidden(&controller, body));
    assert_eq!(
        helper::stored_brep(&controller, body),
        before_brep,
        "base suppression is display-only"
    );
    helper::assert_cut_row(&controller, body, profile, helper::FIRST_DEPTH, 1);
}
