
#[test]
fn symmetric_total_width_differs_from_a_one_sided_blind_depth() {
    let (mut symmetric_controller, symmetric_body, symmetric_profile) = cut_fixture(EDGE_PROFILE_Z);
    select_for_cut(&mut symmetric_controller, symmetric_body, symmetric_profile);
    extrude_cut(
        &mut symmetric_controller,
        CommandPayload::ExtrudeCutSymmetric(SYMMETRIC_TOTAL),
    );
    let (symmetric_volume, symmetric_centroid) = measure(&symmetric_controller, symmetric_body);
    let symmetric_removed = cylinder_volume(25.0);
    let symmetric_expected = BOX_VOLUME - symmetric_removed;
    assert_near(symmetric_volume, symmetric_expected, "symmetric volume");
    let symmetric_centroid_z = (BOX_VOLUME * 20.0 - symmetric_removed * 12.5) / symmetric_expected;
    assert!(
        (symmetric_centroid.z - symmetric_centroid_z).abs() < 1e-3,
        "symmetric centroid z {} vs {symmetric_centroid_z}",
        symmetric_centroid.z
    );

    // The same total as a one-sided blind depth from z=10 toward +Z spans
    // z=10..40 and removes the full 30 heights (open at the top face).
    let (mut blind_controller, blind_body, blind_profile) = cut_fixture(EDGE_PROFILE_Z);
    select_for_cut(&mut blind_controller, blind_body, blind_profile);
    extrude_cut(
        &mut blind_controller,
        CommandPayload::ExtrudeCutDepth(SYMMETRIC_TOTAL),
    );
    let (blind_volume, blind_centroid) = measure(&blind_controller, blind_body);
    let blind_expected = BOX_VOLUME - cylinder_volume(30.0);
    assert_near(blind_volume, blind_expected, "one-sided blind volume");
    let removed = cylinder_volume(30.0);
    let expected_centroid_z = (BOX_VOLUME * 20.0 - removed * 25.0) / blind_expected;
    assert!(
        (blind_centroid.z - expected_centroid_z).abs() < 1e-3,
        "one-sided blind centroid z {} vs {expected_centroid_z}",
        blind_centroid.z
    );
    assert!(
        blind_centroid.z < 20.0,
        "removing only the upper overlap lowers the centroid"
    );
    assert!(
        (symmetric_volume - blind_volume).abs() > 100.0,
        "symmetric 30 and one-sided 30 must remove different volumes: \
         {symmetric_volume} vs {blind_volume}"
    );
    assert_symmetric_history(
        &symmetric_controller,
        symmetric_body,
        symmetric_profile,
        SYMMETRIC_TOTAL,
    );
    let blind_row = blind_controller
        .session
        .feature_history
        .last()
        .expect("blind cut row");
    assert_eq!(blind_row.value, Some(SYMMETRIC_TOTAL));
    assert!(!blind_row.symmetric, "the blind depth stays one-sided");
}

#[test]
fn a_symmetric_total_passing_the_box_thickness_cuts_through() {
    let (mut controller, body, profile) = cut_fixture(PROFILE_Z);
    select_for_cut(&mut controller, body, profile);
    extrude_cut(&mut controller, CommandPayload::ExtrudeCutSymmetric(50.0));

    let expected = BOX_VOLUME - cylinder_volume(40.0);
    let (volume, centroid) = measure(&controller, body);
    assert_near(volume, expected, "symmetric 50 cuts the full 40-thick box");
    assert!(
        (centroid.z - 20.0).abs() < 1e-3,
        "a centred full-height cut keeps the centroid at z=20, got {}",
        centroid.z
    );
    assert_box_bounds(&controller, body, "symmetric total 50");
    assert_symmetric_history(&controller, body, profile, 50.0);
}

#[test]
fn feature_edit_of_a_symmetric_cut_row_sets_a_centered_total_width() {
    let (mut controller, body, profile) = symmetric_fixture();
    let baseline = BOX_VOLUME - cylinder_volume(25.0);
    assert_near(
        massprop_volume(&mut controller, body),
        baseline,
        "symmetric cut before FEATUREEDIT",
    );
    let before_revision = revision_of(&controller);
    let before_undo = undo_depth(&controller);

    let outcome = feature_edit(&mut controller, 1, EDITED_WIDTH);
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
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
    assert_symmetric_history(&controller, body, profile, EDITED_WIDTH);
    assert!(
        stored_brep(&controller, body).kernel_record.is_some(),
        "the rebuilt symmetric-cut body keeps its kernel record"
    );

    // z=-10..10 intersects the box in z=0..20: 20 heights open at the bottom.
    let removed = cylinder_volume(EDITED_WIDTH);
    let expected = BOX_VOLUME - removed;
    let expected_centroid_z = (BOX_VOLUME * 20.0 - removed * 10.0) / expected;
    let (volume, centroid) = measure(&controller, body);
    assert_near(volume, expected, "edited symmetric total-width volume");
    assert!(
        (centroid.z - expected_centroid_z).abs() < 1e-3,
        "the edited total width 20 gives centroid z {} vs {expected_centroid_z}",
        centroid.z
    );
    assert_box_bounds(&controller, body, "edited symmetric total 10");
}

#[test]
fn a_reopened_symmetric_cut_keeps_its_total_width_and_volume() {
    let (mut controller, body, profile) = symmetric_fixture();
    let removed = cylinder_volume(25.0);
    let expected = BOX_VOLUME - removed;
    let expected_centroid_z = (BOX_VOLUME * 20.0 - removed * 12.5) / expected;
    assert_near(
        massprop_volume(&mut controller, body),
        expected,
        "symmetric cut before snapshot",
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
    reopened
        .application
        .set_solid_modeler(Some(Arc::new(SolidCoreModeler::new())));
    reopened
        .application
        .set_solid_tessellator(Some(Arc::new(SolidCoreTessellator::new())));

    assert_eq!(reopened.session.feature_history.len(), 2);
    let row = reopened
        .session
        .feature_history
        .last()
        .expect("the cut row");
    assert_eq!(row.order, 1);
    assert_eq!(row.operation, FeatureOperation::BooleanSubtract);
    assert_eq!(row.target, body);
    assert_eq!(row.inputs, vec![profile]);
    assert_eq!(row.value, Some(SYMMETRIC_TOTAL), "the total width survives");
    assert!(row.symmetric, "the symmetric flag survives");
    assert!(
        stored_brep(&reopened, body).kernel_record.is_some(),
        "the kernel record survives reopen"
    );
    let (reopened_volume, centroid) = measure(&reopened, body);
    assert_near(reopened_volume, expected, "reopened symmetric-cut volume");
    assert!(
        (centroid.z - expected_centroid_z).abs() < 1e-3,
        "reopened symmetric cut centroid z {} vs {expected_centroid_z}",
        centroid.z
    );
    assert_box_bounds(&reopened, body, "reopened symmetric cut");
}

#[test]
fn invalid_symmetric_totals_are_refused_before_any_kernel_write() {
    let (mut controller, body, profile) = cut_fixture(PROFILE_Z);
    select_for_cut(&mut controller, body, profile);
    let before_brep = stored_brep(&controller, body);
    let before_revision = revision_of(&controller);
    let before_undo = undo_depth(&controller);
    let before_history = controller.session.feature_history.len();

    for total in [0.0, -1.0, f64::NAN, f64::INFINITY, 1_000_000.1] {
        let error = try_extrude_cut(&mut controller, CommandPayload::ExtrudeCutSymmetric(total))
            .expect_err("an invalid symmetric total is refused");
        let text = refusal(error);
        assert!(
            text.starts_with("extrudecut.depth_invalid:"),
            "total {total}: {text}"
        );
        assert_eq!(
            revision_of(&controller),
            before_revision,
            "no revision for total {total}"
        );
        assert_eq!(
            undo_depth(&controller),
            before_undo,
            "no undo entry for total {total}"
        );
        assert_eq!(
            controller.session.feature_history.len(),
            before_history,
            "no applied feature for total {total}"
        );
        assert_eq!(
            stored_brep(&controller, body),
            before_brep,
            "the body is untouched for total {total}"
        );
    }
}
