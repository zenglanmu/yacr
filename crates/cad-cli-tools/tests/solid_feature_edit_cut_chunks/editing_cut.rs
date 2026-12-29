
/// Invalid edited cut values are refused by `FEATUREEDIT`'s own validation
/// (`feature.edit_value`, before any kernel work), not by the downstream
/// rebuild (`extrudecut.depth_invalid`), and leave body/history/revision/undo
/// untouched.
#[test]
fn editing_the_cut_row_refuses_invalid_depths_without_writing() {
    for bad in INVALID_CUT_DEPTHS {
        let (mut controller, body, profile) = base_with_blind_cut();
        let before_brep = stored_brep(&controller, body);
        let before_revision = revision_of(&controller);
        let before_undo = undo_depth(&controller);
        let before_history = controller.session.feature_history.clone();

        let error = try_feature_edit(&mut controller, 1, bad)
            .expect_err("an invalid edited cut depth is refused");
        let text = refusal(error);
        assert!(
            text.starts_with("feature.edit_value:"),
            "{bad}: the FEATUREEDIT cut-value rule must refuse before the rebuild: {text}"
        );
        assert!(
            !text.starts_with("extrudecut.depth_invalid:"),
            "{bad}: the refusal must not come from the downstream rebuild: {text}"
        );

        assert_eq!(
            revision_of(&controller),
            before_revision,
            "{bad} must not write a revision"
        );
        assert_eq!(
            undo_depth(&controller),
            before_undo,
            "{bad} must not push undo"
        );
        assert_eq!(
            stored_brep(&controller, body),
            before_brep,
            "{bad} must not change the body"
        );
        assert_eq!(
            controller.session.feature_history, before_history,
            "{bad} must not change the history"
        );
        assert_eq!(
            controller.session.feature_history[1].inputs,
            vec![profile],
            "{bad} keeps the cut row inputs"
        );
    }
}

/// One undo restores the pre-edit blind-cut B-rep exactly and the volume
/// 24000 − 200π. The base row is re-derived from the restored body; the cut row
/// is non-extrude, so undo leaves its session-side value at the last requested
/// edit (12) instead of rolling it back to 8. The geometry is still the 8-deep
/// cut; the requested value is not a volume input until the next rebuild.
#[test]
fn undo_after_editing_the_cut_row_restores_the_geometry_and_keeps_the_row_value() {
    let (mut controller, body, profile) = base_with_blind_cut();
    let before_brep = stored_brep(&controller, body);
    let before_revision = revision_of(&controller);
    let before_undo = undo_depth(&controller);

    feature_edit(&mut controller, 1, EDITED_CUT_DEPTH);
    assert_near(
        massprop_volume(&mut controller, body),
        base_volume() - cylinder_volume(EDITED_CUT_DEPTH),
        "volume after editing the cut row",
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
        Some(EDITED_CUT_DEPTH),
        "undo does not roll back a non-extrude row's session-side requested value"
    );
    assert_cut_row(&controller, body, profile, Some(EDITED_CUT_DEPTH), false);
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
    assert_near(
        massprop_volume(&mut controller, body),
        base_volume() - cylinder_volume(BLIND_DEPTH),
        "volume after undo",
    );
}

/// A snapshot reopen keeps the edited cut row (12), measures the same volume,
/// and a further real-kernel edit of the cut row to 5 rebuilds at the new depth.
#[test]
fn a_reopened_edited_cut_chain_keeps_the_depth_and_rebuilds_again() {
    let (mut controller, body, profile) = base_with_blind_cut();
    feature_edit(&mut controller, 1, EDITED_CUT_DEPTH);
    let edited_expected = base_volume() - cylinder_volume(EDITED_CUT_DEPTH);
    assert_near(
        massprop_volume(&mut controller, body),
        edited_expected,
        "edited cut before snapshot",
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
    assert_base_row(&reopened, body, EXTRUDE_DISTANCE);
    assert_cut_row(&reopened, body, profile, Some(EDITED_CUT_DEPTH), false);
    assert!(
        stored_brep(&reopened, body).kernel_record.is_some(),
        "the edited body's kernel record survives reopen"
    );
    assert_near(
        massprop_volume(&mut reopened, body),
        edited_expected,
        "reopened edited-cut volume",
    );

    let outcome = feature_edit(&mut reopened, 1, REOPENED_CUT_DEPTH);
    assert_eq!(
        outcome.objects,
        vec![ObjectId(body.0)],
        "the reopened edit replaces the target body"
    );
    assert_base_row(&reopened, body, EXTRUDE_DISTANCE);
    assert_cut_row(&reopened, body, profile, Some(REOPENED_CUT_DEPTH), false);
    assert!(
        stored_brep(&reopened, body).kernel_record.is_some(),
        "the reopened rebuild keeps its kernel record"
    );
    let reopened_expected = base_volume() - cylinder_volume(REOPENED_CUT_DEPTH);
    assert_near(
        massprop_volume(&mut reopened, body),
        reopened_expected,
        "reopened rebuild volume at the new cut depth",
    );
}

/// `EXTRUDECUT`'s mid-plane form is the bare through-all cut with the
/// `ExtrudeSymmetric` tool flag. For the 20-thick box it records the computed
/// total 50 (`Some(50)`, `symmetric = true`). Editing that cut row to width 10
/// places a centered cutter spanning z ∈ [-5, +5] against the box z ∈ [0, 20],
/// so only 5 of the box's height is removed: 24000 − 125π.
#[test]
fn editing_a_symmetric_cut_row_sets_a_centered_mid_plane_width() {
    let mut controller = base_controller();
    let body = extrude_base(&mut controller, EXTRUDE_DISTANCE);
    let profile = create_circle_profile(&mut controller);
    select_for_cut(&mut controller, body, profile);
    controller
        .session
        .set_tool_parameter(ToolParameter::ExtrudeSymmetric, ToolValue::Number(1.0))
        .expect("the symmetric flag is a legal stored value");
    extrude_cut(&mut controller, CommandPayload::None);
    assert_cut_row(
        &controller,
        body,
        profile,
        Some(SYMMETRIC_THROUGH_TOTAL),
        true,
    );
    assert_near(
        massprop_volume(&mut controller, body),
        base_volume() - cylinder_volume(EXTRUDE_DISTANCE),
        "symmetric through-all cut volume",
    );
    controller
        .session
        .set_tool_parameter(ToolParameter::ExtrudeSymmetric, ToolValue::Number(0.0))
        .expect("the flag can be reset");

    let before_revision = revision_of(&controller);
    let before_undo = undo_depth(&controller);
    feature_edit(&mut controller, 1, SYMMETRIC_EDITED_WIDTH);
    assert_eq!(
        revision_of(&controller),
        Revision(before_revision.0 + 1),
        "one FEATUREEDIT revision"
    );
    assert_eq!(
        undo_depth(&controller),
        before_undo + 1,
        "one FEATUREEDIT undo step"
    );
    assert_base_row(&controller, body, EXTRUDE_DISTANCE);
    assert_cut_row(
        &controller,
        body,
        profile,
        Some(SYMMETRIC_EDITED_WIDTH),
        true,
    );
    let removed_height = SYMMETRIC_EDITED_WIDTH * 0.5;
    assert_near(
        massprop_volume(&mut controller, body),
        base_volume() - cylinder_volume(removed_height),
        "symmetric mid-plane edited width volume",
    );
    let one_sided = base_volume() - cylinder_volume(SYMMETRIC_EDITED_WIDTH);
    assert!(
        (base_volume() - cylinder_volume(removed_height) - one_sided).abs() > 100.0,
        "the centered width halves the removed height versus a one-sided depth: \
         {} vs {one_sided}",
        base_volume() - cylinder_volume(removed_height)
    );
}
