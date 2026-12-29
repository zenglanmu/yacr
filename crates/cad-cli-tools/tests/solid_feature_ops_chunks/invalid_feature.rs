
/// Invalid feature orders refuse by name before any write; a self-reorder is
/// the named `feature.reorder_unchanged` no-op. Body, history, revision, undo
/// depth and rollback markers are all untouched.
#[test]
fn invalid_feature_operations_refuse_without_writing() {
    let (mut controller, body, profile) = base_with_blind_cut();
    let before_brep = stored_brep(&controller, body);
    let before_revision = revision_of(&controller);
    let before_undo = undo_depth(&controller);
    let before_history = controller.session.feature_history.clone();

    let cases: Vec<(CommandId, CommandPayload, &str)> = vec![
        (
            CommandId::FeatureSuppress,
            CommandPayload::FeatureToggle {
                order: 99,
                suppressed: true,
            },
            "feature.suppress_missing",
        ),
        (
            CommandId::FeatureUnsuppress,
            CommandPayload::FeatureToggle {
                order: 99,
                suppressed: false,
            },
            "feature.suppress_missing",
        ),
        (
            CommandId::FeatureDelete,
            CommandPayload::FeatureDelete(FeatureOrderInput { order: 99 }),
            "feature.delete_missing",
        ),
        (
            CommandId::FeatureReorder,
            CommandPayload::FeatureReorder(FeatureReorderInput {
                order: 0,
                new_order: 1,
            }),
            "feature.reorder_base",
        ),
        (
            CommandId::FeatureReorder,
            CommandPayload::FeatureReorder(FeatureReorderInput {
                order: 1,
                new_order: 9,
            }),
            "feature.reorder_missing",
        ),
        (
            CommandId::Rollback,
            CommandPayload::Rollback(9),
            "feature.rollback_missing",
        ),
        (
            CommandId::Rollback,
            CommandPayload::Rollback(1),
            "feature.rollback_tail",
        ),
        (
            CommandId::RollForward,
            CommandPayload::None,
            "feature.rollback_not_rolled",
        ),
    ];
    for (id, payload, code) in cases {
        let error = execute(&mut controller, id, payload)
            .expect_err("the invalid feature operation is refused");
        let text = refusal(error);
        assert!(text.starts_with(code), "{code}: unexpected refusal {text}");
        assert_eq!(
            revision_of(&controller),
            before_revision,
            "{code} must not write a revision"
        );
        assert_eq!(
            undo_depth(&controller),
            before_undo,
            "{code} must not push undo"
        );
        assert_eq!(
            controller.session.feature_history, before_history,
            "{code} must not change the history"
        );
        assert_eq!(
            stored_brep(&controller, body),
            before_brep,
            "{code} must not change the body"
        );
        assert!(
            controller.session.feature_rollback.is_empty(),
            "{code} must not write a rollback marker"
        );
    }

    let unchanged = execute(
        &mut controller,
        CommandId::FeatureReorder,
        CommandPayload::FeatureReorder(FeatureReorderInput {
            order: 1,
            new_order: 1,
        }),
    )
    .expect("a self-reorder is a named no-op");
    assert!(
        unchanged
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "feature.reorder_unchanged"),
        "{:?}",
        unchanged.diagnostics
    );
    assert_eq!(
        revision_of(&controller),
        before_revision,
        "the self-reorder writes no revision"
    );
    assert_eq!(
        undo_depth(&controller),
        before_undo,
        "the self-reorder pushes no undo step"
    );
    assert_eq!(controller.session.feature_history, before_history);
    assert_eq!(stored_brep(&controller, body), before_brep);
    assert_eq!(controller.session.feature_history[1].inputs, vec![profile]);
}

/// A suppressed cut chain survives a snapshot reopen: both rows, the
/// `suppressed` flag, the hidden display state and the rebuilt base volume
/// (24000) come back, and `FEATUREUNSUPPRESS` rebuilds the full chain to the
/// real blind-cut volume again.
#[test]
fn a_suppressed_cut_chain_roundtrips_through_a_snapshot_reopen() {
    let (mut controller, body, profile) = base_with_blind_cut();
    feature_suppress(&mut controller, 1);

    let snapshot = controller.snapshot_document().expect("snapshot");
    assert!(
        snapshot.has_kernel_record(),
        "the archive needs the minor-57 kernel-record tier"
    );
    let mut reopened = reopen_snapshot(&snapshot);

    assert_eq!(
        reopened.session.feature_history.len(),
        2,
        "both applied rows survive the snapshot"
    );
    assert_base_row(&reopened, body, EXTRUDE_DISTANCE);
    assert_cut_row(&reopened, body, profile, FIRST_DEPTH, 1);
    assert!(
        reopened.session.feature_history[1].suppressed,
        "the suppressed flag survives the snapshot"
    );
    assert!(
        body_is_hidden(&reopened, body),
        "the suppressed target body stays hidden after reopen"
    );
    assert_volume(
        &mut reopened,
        body,
        base_volume(),
        "the reopened suppressed body is the rebuilt base extrusion",
    );

    let before_revision = revision_of(&reopened);
    let before_undo = undo_depth(&reopened);
    let outcome = feature_unsuppress(&mut reopened, 1);
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert_history_step(
        &reopened,
        before_revision,
        before_undo,
        1,
        "FEATUREUNSUPPRESS after reopen",
    );
    assert!(
        !reopened.session.feature_history[1].suppressed,
        "the reopened row can be unsuppressed"
    );
    assert!(
        body_is_by_layer(&reopened, body),
        "the reopened target body becomes visible again"
    );
    assert_volume(
        &mut reopened,
        body,
        blind_cut_volume(),
        "the unsuppressed reopened body still has the real cut",
    );
}

/// A rolled-back chain survives a snapshot reopen: the rollback marker
/// (`tables/feature-rollback.json`) and the rolled-back base extrusion come
/// back, and `ROLLFORWARD` after reopen rebuilds the real cut.
#[test]
fn a_rolled_back_chain_roundtrips_through_a_snapshot_and_rolls_forward() {
    let (mut controller, body, profile) = base_with_blind_cut();
    rollback(&mut controller, 0);
    assert_eq!(
        controller.session.feature_rollback,
        vec![FeatureRollbackMark {
            target: body,
            order: 0
        }]
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    assert!(
        snapshot.has_kernel_record(),
        "the archive needs the minor-57 kernel-record tier"
    );
    let mut reopened = reopen_snapshot(&snapshot);

    assert_eq!(
        reopened.session.feature_history.len(),
        2,
        "both applied rows survive the snapshot"
    );
    assert_base_row(&reopened, body, EXTRUDE_DISTANCE);
    assert_cut_row(&reopened, body, profile, FIRST_DEPTH, 1);
    assert_eq!(
        reopened.session.feature_rollback,
        vec![FeatureRollbackMark {
            target: body,
            order: 0
        }],
        "the rollback marker survives the snapshot"
    );
    assert_volume(
        &mut reopened,
        body,
        base_volume(),
        "the reopened rolled-back body is the base extrusion",
    );

    let before_revision = revision_of(&reopened);
    let before_undo = undo_depth(&reopened);
    let outcome = rollforward(&mut reopened);
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert_history_step(
        &reopened,
        before_revision,
        before_undo,
        1,
        "ROLLFORWARD after reopen",
    );
    assert!(
        reopened.session.feature_rollback.is_empty(),
        "ROLLFORWARD clears the reopened marker"
    );
    assert_eq!(
        reopened.session.feature_history.len(),
        2,
        "both history rows stay after the rollforward"
    );
    assert_volume(
        &mut reopened,
        body,
        blind_cut_volume(),
        "ROLLFORWARD after reopen re-applies the real blind cut",
    );
}
