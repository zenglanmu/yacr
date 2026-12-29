
/// The same base edit must keep a blind cut blind and a through-all cut
/// through-all, so the two rebuilt volumes differ by the uncut depth.
#[test]
fn a_blind_cut_and_a_through_all_cut_differ_after_the_same_base_edit() {
    let mut blind = base_controller();
    let blind_body = extrude_base(&mut blind, EXTRUDE_DISTANCE);
    let blind_profile = create_circle_profile(&mut blind);
    select_for_cut(&mut blind, blind_body, blind_profile);
    extrude_cut(&mut blind, CommandPayload::ExtrudeCutDepth(BLIND_DEPTH));
    feature_edit(&mut blind, 0, EDITED_EXTRUDE_DISTANCE);
    let blind_volume = massprop_volume(&mut blind, blind_body);
    let blind_expected =
        RECT_WIDTH * RECT_HEIGHT * EDITED_EXTRUDE_DISTANCE - cylinder_volume(BLIND_DEPTH);
    assert_near(
        blind_volume,
        blind_expected,
        "rebuilt blind cut closed form",
    );
    assert_base_row(&blind, blind_body, EDITED_EXTRUDE_DISTANCE);
    assert_blind_cut_row(&blind, blind_body, blind_profile, BLIND_DEPTH);

    let mut through = base_controller();
    let through_body = extrude_base(&mut through, EXTRUDE_DISTANCE);
    let through_profile = create_circle_profile(&mut through);
    select_for_cut(&mut through, through_body, through_profile);
    extrude_cut(&mut through, CommandPayload::None);
    let cut_row = through
        .session
        .feature_history
        .get(1)
        .expect("the through-all cut row");
    assert_eq!(cut_row.value, None, "through-all records no request depth");
    assert!(!cut_row.symmetric, "a bare through-all cut is one-sided");
    feature_edit(&mut through, 0, EDITED_EXTRUDE_DISTANCE);
    let through_volume = massprop_volume(&mut through, through_body);
    let through_expected = RECT_WIDTH * RECT_HEIGHT * EDITED_EXTRUDE_DISTANCE
        - cylinder_volume(EDITED_EXTRUDE_DISTANCE);
    assert_near(
        through_volume,
        through_expected,
        "rebuilt through-all cut closed form",
    );
    assert_base_row(&through, through_body, EDITED_EXTRUDE_DISTANCE);
    assert_eq!(
        through.session.feature_history[1].value, None,
        "a through-all row stays through-all"
    );
    assert_ne!(
        blind_volume, through_volume,
        "blind and through-all rebuilds differ"
    );
    assert!(
        (through_expected - blind_expected).abs() > 100.0,
        "the closed forms differ by the uncut depth: {through_expected} vs {blind_expected}"
    );
}

/// One undo restores the pre-edit blind-cut body exactly; the base row's
/// distance is re-derived from the restored geometry and the cut keeps its
/// recorded blind depth.
#[test]
fn undo_after_feature_edit_restores_the_blind_cut_geometry_and_history() {
    let mut controller = base_controller();
    let body = extrude_base(&mut controller, EXTRUDE_DISTANCE);
    let profile = create_circle_profile(&mut controller);
    select_for_cut(&mut controller, body, profile);
    extrude_cut(
        &mut controller,
        CommandPayload::ExtrudeCutDepth(BLIND_DEPTH),
    );
    let before_brep = stored_brep(&controller, body);
    let before_revision = revision_of(&controller);
    let before_undo = undo_depth(&controller);

    feature_edit(&mut controller, 0, EDITED_EXTRUDE_DISTANCE);
    let edited_expected =
        RECT_WIDTH * RECT_HEIGHT * EDITED_EXTRUDE_DISTANCE - cylinder_volume(BLIND_DEPTH);
    assert_near(
        massprop_volume(&mut controller, body),
        edited_expected,
        "volume after FEATUREEDIT",
    );

    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_eq!(
        stored_brep(&controller, body),
        before_brep,
        "one undo restores the pre-edit blind-cut B-rep exactly"
    );
    assert_eq!(
        controller.session.feature_history[0].value,
        Some(EXTRUDE_DISTANCE),
        "undo re-derives the base distance from the restored body"
    );
    assert_eq!(
        controller.session.feature_history[1].value,
        Some(BLIND_DEPTH),
        "the blind depth stays recorded after undo"
    );
    assert_eq!(
        revision_of(&controller),
        Revision(before_revision.0 + 2),
        "FEATUREEDIT and UNDO each bump the revision once"
    );
    assert_eq!(
        undo_depth(&controller),
        before_undo,
        "undo pops the FEATUREEDIT step"
    );
    let restored_expected =
        RECT_WIDTH * RECT_HEIGHT * EXTRUDE_DISTANCE - cylinder_volume(BLIND_DEPTH);
    assert_near(
        massprop_volume(&mut controller, body),
        restored_expected,
        "volume after undo",
    );
}

/// A snapshot reopen keeps the edited base row and the blind depth, measures
/// the same volume, and a further real-kernel `FEATUREEDIT` still replays the
/// cut blind at 8.
#[test]
fn a_reopened_extrude_blind_cut_chain_rebuilds_blind() {
    let mut controller = base_controller();
    let body = extrude_base(&mut controller, EXTRUDE_DISTANCE);
    let profile = create_circle_profile(&mut controller);
    select_for_cut(&mut controller, body, profile);
    extrude_cut(
        &mut controller,
        CommandPayload::ExtrudeCutDepth(BLIND_DEPTH),
    );
    feature_edit(&mut controller, 0, EDITED_EXTRUDE_DISTANCE);
    let edited_expected =
        RECT_WIDTH * RECT_HEIGHT * EDITED_EXTRUDE_DISTANCE - cylinder_volume(BLIND_DEPTH);
    assert_near(
        massprop_volume(&mut controller, body),
        edited_expected,
        "blind rebuild before snapshot",
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    assert!(
        snapshot.has_kernel_record(),
        "the archive needs the minor-57 kernel-record tier"
    );
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank document");
    reopened
        .install_snapshot(&snapshot, PersistenceState::untitled(), Some("part".into()))
        .expect("install snapshot");
    let modeler: Arc<dyn SolidModeler> = Arc::new(SolidCoreModeler::new());
    reopened.application.set_solid_modeler(Some(modeler));
    reopened
        .application
        .set_solid_tessellator(Some(Arc::new(SolidCoreTessellator::new())));

    assert_eq!(
        reopened.session.feature_history.len(),
        2,
        "both applied rows survive the snapshot"
    );
    {
        let base_row = reopened
            .session
            .feature_history
            .first()
            .expect("the base row");
        assert_eq!(base_row.order, 0);
        assert_eq!(base_row.operation, FeatureOperation::Extrude);
        assert_eq!(base_row.target, body);
        assert_eq!(base_row.value, Some(EDITED_EXTRUDE_DISTANCE));
        assert!(!base_row.symmetric);
        let cut_row = reopened
            .session
            .feature_history
            .get(1)
            .expect("the cut row");
        assert_eq!(cut_row.order, 1);
        assert_eq!(cut_row.operation, FeatureOperation::BooleanSubtract);
        assert_eq!(cut_row.target, body);
        assert_eq!(cut_row.inputs, vec![profile]);
        assert_eq!(cut_row.value, Some(BLIND_DEPTH));
        assert!(!cut_row.symmetric);
    }
    let reopened_brep = stored_brep(&reopened, body);
    assert!(
        reopened_brep.kernel_record.is_some(),
        "the rebuilt body's kernel record survives reopen"
    );
    assert_near(
        massprop_volume(&mut reopened, body),
        edited_expected,
        "reopened blind-cut volume",
    );

    let outcome = feature_edit(&mut reopened, 0, REOPENED_EDIT_DISTANCE);
    assert_eq!(
        outcome.objects,
        vec![ObjectId(body.0)],
        "the reopened rebuild replaces the target body"
    );
    assert_eq!(
        reopened.session.feature_history[0].value,
        Some(REOPENED_EDIT_DISTANCE)
    );
    assert_eq!(
        reopened.session.feature_history[1].value,
        Some(BLIND_DEPTH),
        "the reopened rebuild keeps the blind depth"
    );
    let reopened_expected =
        RECT_WIDTH * RECT_HEIGHT * REOPENED_EDIT_DISTANCE - cylinder_volume(BLIND_DEPTH);
    assert_near(
        massprop_volume(&mut reopened, body),
        reopened_expected,
        "reopened rebuild volume",
    );
}
