
/// `FEATURESUPPRESS` on the cut row hides the target body by transparency and
/// rebuilds the stored B-rep through the rows before the suppressed cut (base
/// `EXTRUDE` only): the real blind-cut volume becomes the base 24000. Undo
/// restores the pre-suppression B-rep and display state (and the flag).
#[test]
fn suppressing_the_cut_row_hides_the_target_and_undo_restores_the_display_state() {
    let (mut controller, body, profile) = base_with_blind_cut();
    let before_brep = stored_brep(&controller, body);
    let before_revision = revision_of(&controller);
    let before_undo = undo_depth(&controller);

    let outcome = feature_suppress(&mut controller, 1);
    assert_eq!(
        outcome.objects,
        vec![ObjectId(body.0)],
        "the suppressed cut reports its target body"
    );
    assert_history_step(
        &controller,
        before_revision,
        before_undo,
        1,
        "FEATURESUPPRESS",
    );
    assert_eq!(
        controller.session.feature_history.len(),
        2,
        "the suppressed cut row stays in the history"
    );
    assert_base_row(&controller, body, EXTRUDE_DISTANCE);
    assert_cut_row(&controller, body, profile, FIRST_DEPTH, 1);
    assert!(
        controller.session.feature_history[1].suppressed,
        "the cut row is marked suppressed"
    );
    assert!(
        !controller.session.feature_history[0].suppressed,
        "the base row stays active"
    );
    assert!(
        body_is_hidden(&controller, body),
        "suppression hides the target body by explicit zero transparency"
    );
    // Suppression is a real chain edit (`feature_suppress` module doc): the
    // target body is rebuilt through the rows strictly before the first
    // suppressed row, so the suppressed cut and its dependents are skipped.
    assert_ne!(
        stored_brep(&controller, body),
        before_brep,
        "suppression rebuilds the body through the prefix before the cut"
    );
    assert_volume(
        &mut controller,
        body,
        base_volume(),
        "the suppressed cut leaves the base extrusion",
    );
    {
        let drawing = &controller.application.workspace.documents[&controller.document_id].drawing;
        let live = live_feature_history(&controller.session, drawing);
        assert_eq!(
            live.len(),
            2,
            "the live history keeps the base and the suppressed cut"
        );
        assert!(
            live[1].suppressed,
            "the live history keeps the suppressed flag"
        );
    }

    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert!(
        !controller.session.feature_history[1].suppressed,
        "undo clears the suppressed flag from the restored display state"
    );
    assert!(
        body_is_by_layer(&controller, body),
        "undo restores the target body display to ByLayer"
    );
    assert_eq!(
        stored_brep(&controller, body),
        before_brep,
        "undo restores the pre-suppression blind-cut B-rep exactly"
    );
    assert_volume(
        &mut controller,
        body,
        blind_cut_volume(),
        "volume after undoing the suppression",
    );
    assert_eq!(
        revision_of(&controller),
        Revision(before_revision.0 + 2),
        "FEATURESUPPRESS and UNDO each bump the revision once"
    );
    assert_eq!(
        undo_depth(&controller),
        before_undo,
        "undo pops the FEATURESUPPRESS step"
    );
}

/// `FEATUREUNSUPPRESS` makes the target body visible again and rebuilds the
/// full chain (the real cut returns); unsuppressing an already active row is a
/// named no-op.
#[test]
fn unsuppressing_the_cut_row_revives_the_display_and_keeps_the_real_cut() {
    let (mut controller, body, profile) = base_with_blind_cut();
    feature_suppress(&mut controller, 1);
    assert_volume(
        &mut controller,
        body,
        base_volume(),
        "suppression rebuilt the base before unsuppressing",
    );
    let before_revision = revision_of(&controller);
    let before_undo = undo_depth(&controller);

    let outcome = feature_unsuppress(&mut controller, 1);
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert_history_step(
        &controller,
        before_revision,
        before_undo,
        1,
        "FEATUREUNSUPPRESS",
    );
    assert!(
        !controller.session.feature_history[1].suppressed,
        "the suppressed flag clears"
    );
    assert_cut_row(&controller, body, profile, FIRST_DEPTH, 1);
    assert!(
        body_is_by_layer(&controller, body),
        "the target body becomes visible again"
    );
    assert_volume(
        &mut controller,
        body,
        blind_cut_volume(),
        "the revived body still carries the real blind cut",
    );

    let unchanged = execute(
        &mut controller,
        CommandId::FeatureUnsuppress,
        CommandPayload::FeatureToggle {
            order: 1,
            suppressed: false,
        },
    )
    .expect("unsuppressing an active row is a named no-op");
    assert!(
        unchanged
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "feature.suppress_unchanged"),
        "{:?}",
        unchanged.diagnostics
    );
    assert_eq!(
        revision_of(&controller),
        Revision(before_revision.0 + 1),
        "the unchanged no-op writes no revision"
    );
    assert_eq!(
        undo_depth(&controller),
        before_undo + 1,
        "the unchanged no-op pushes no undo step"
    );
    assert!(body_is_by_layer(&controller, body));
}

/// `ROLLBACK 0` rebuilds the base extrusion only (volume 24000), keeps both
/// history rows and stores the marker; the marker cannot be the cut (order 1)
/// itself (`feature.rollback_tail`). `ROLLFORWARD` clears the marker and
/// rebuilds the full chain back to 24000 − 200π.
#[test]
fn rollback_zero_rebuilds_the_base_and_rollforward_restores_the_real_cut() {
    let (mut controller, body, profile) = base_with_blind_cut();
    let before_revision = revision_of(&controller);
    let before_undo = undo_depth(&controller);

    let tail = execute(
        &mut controller,
        CommandId::Rollback,
        CommandPayload::Rollback(1),
    )
    .expect_err("the marker must be strictly before the last applied row");
    let text = refusal(tail);
    assert!(
        text.starts_with("feature.rollback_tail:"),
        "ROLLBACK 1 on a base+cut chain is the tail case: {text}"
    );
    assert_eq!(
        revision_of(&controller),
        before_revision,
        "the refused ROLLBACK writes no revision"
    );
    assert_eq!(
        undo_depth(&controller),
        before_undo,
        "the refused ROLLBACK pushes no undo step"
    );
    assert!(
        controller.session.feature_rollback.is_empty(),
        "the refused ROLLBACK stores no marker"
    );

    let outcome = rollback(&mut controller, 0);
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert_history_step(&controller, before_revision, before_undo, 1, "ROLLBACK");
    assert_eq!(
        controller.session.feature_rollback,
        vec![FeatureRollbackMark {
            target: body,
            order: 0
        }],
        "the rollback marker names the body and order 0"
    );
    assert_eq!(
        controller.session.feature_history.len(),
        2,
        "both history rows stay after the rollback"
    );
    assert_base_row(&controller, body, EXTRUDE_DISTANCE);
    assert_cut_row(&controller, body, profile, FIRST_DEPTH, 1);
    assert_volume(
        &mut controller,
        body,
        base_volume(),
        "rolled back to the base extrusion",
    );

    let forward = rollforward(&mut controller);
    assert_eq!(forward.objects, vec![ObjectId(body.0)]);
    assert!(
        controller.session.feature_rollback.is_empty(),
        "ROLLFORWARD clears the marker"
    );
    assert_eq!(
        controller.session.feature_history.len(),
        2,
        "both history rows stay after the rollforward"
    );
    assert_base_row(&controller, body, EXTRUDE_DISTANCE);
    assert_cut_row(&controller, body, profile, FIRST_DEPTH, 1);
    assert_volume(
        &mut controller,
        body,
        blind_cut_volume(),
        "ROLLFORWARD re-applies the real blind cut",
    );
    assert_eq!(
        revision_of(&controller),
        Revision(before_revision.0 + 2),
        "ROLLBACK and ROLLFORWARD each bump the revision once"
    );
    assert_eq!(
        undo_depth(&controller),
        before_undo + 2,
        "ROLLBACK and ROLLFORWARD each push one undo step"
    );
}

/// `FEATUREDELETE 1` removes the cut row and rebuilds the base (volume 24000);
/// undo restores the pre-delete blind-cut body exactly, while the removed row
/// stays removed because the history is session metadata.
#[test]
fn deleting_the_cut_row_rebuilds_the_base_and_undo_restores_only_the_geometry() {
    let (mut controller, body, _profile) = base_with_blind_cut();
    let before_brep = stored_brep(&controller, body);
    let before_revision = revision_of(&controller);
    let before_undo = undo_depth(&controller);

    let outcome = feature_delete(&mut controller, 1);
    assert_eq!(
        outcome.objects,
        vec![ObjectId(body.0)],
        "the delete replaces the target body in place"
    );
    assert_history_step(
        &controller,
        before_revision,
        before_undo,
        1,
        "FEATUREDELETE",
    );
    assert_eq!(
        controller.session.feature_history.len(),
        1,
        "the cut row is removed"
    );
    assert_eq!(
        controller.session.feature_history[0].operation,
        FeatureOperation::Extrude,
        "only the base row remains"
    );
    assert_base_row(&controller, body, EXTRUDE_DISTANCE);
    assert_volume(
        &mut controller,
        body,
        base_volume(),
        "deleting the cut leaves the base extrusion",
    );

    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_eq!(
        stored_brep(&controller, body),
        before_brep,
        "undo restores the pre-delete blind-cut body exactly"
    );
    assert_eq!(
        controller.session.feature_history.len(),
        1,
        "the removed row stays removed after undo"
    );
    assert_eq!(
        controller.session.feature_history[0].operation,
        FeatureOperation::Extrude
    );
    assert_volume(
        &mut controller,
        body,
        blind_cut_volume(),
        "undo restores the real blind-cut volume",
    );
    assert_eq!(
        revision_of(&controller),
        Revision(before_revision.0 + 2),
        "FEATUREDELETE and UNDO each bump the revision once"
    );
    assert_eq!(
        undo_depth(&controller),
        before_undo,
        "undo pops the FEATUREDELETE step"
    );
}

/// `FEATUREREORDER 2 1` swaps the two disjoint blind cuts and replays the
/// chain: the volume is unchanged (24000 − 280π), the rows' orders/inputs swap,
/// undo restores the pre-swap B-rep while the swap stays, and
/// `FEATUREREORDER 1 2` swaps back.
#[test]
fn reordering_two_independent_cut_rows_swaps_the_history_and_keeps_the_volume() {
    let (mut controller, body, first, second) = base_with_two_blind_cuts();
    let before_brep = stored_brep(&controller, body);
    let before_revision = revision_of(&controller);
    let before_undo = undo_depth(&controller);

    let outcome = feature_reorder(&mut controller, 2, 1);
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert_history_step(
        &controller,
        before_revision,
        before_undo,
        1,
        "FEATUREREORDER",
    );
    assert_eq!(
        controller.session.feature_history.len(),
        3,
        "both cut rows stay after the swap"
    );
    assert_base_row(&controller, body, EXTRUDE_DISTANCE);
    assert_eq!(
        controller.session.feature_history[1].order, 2,
        "the old order 1 row moved to order 2"
    );
    assert_eq!(
        controller.session.feature_history[2].order, 1,
        "the old order 2 row moved to order 1"
    );
    assert_eq!(
        controller.session.feature_history[1].inputs,
        vec![first],
        "the old first cut now sits at order 2"
    );
    assert_eq!(
        controller.session.feature_history[1].value,
        Some(FIRST_DEPTH)
    );
    assert_eq!(
        controller.session.feature_history[1].operation,
        FeatureOperation::BooleanSubtract
    );
    assert_eq!(
        controller.session.feature_history[2].inputs,
        vec![second],
        "the old second cut now sits at order 1"
    );
    assert_eq!(
        controller.session.feature_history[2].value,
        Some(SECOND_DEPTH)
    );
    assert_eq!(
        controller.session.feature_history[2].operation,
        FeatureOperation::BooleanSubtract
    );
    let brep = stored_brep(&controller, body);
    assert_eq!(
        brep.shells.len(),
        1,
        "two disjoint blind cuts stay one shell after reorder"
    );
    assert!(
        brep.kernel_record.is_some(),
        "the reordered rebuild keeps its kernel record"
    );
    assert_volume(
        &mut controller,
        body,
        two_cut_volume(),
        "two independent cuts commute in volume",
    );

    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_eq!(
        stored_brep(&controller, body),
        before_brep,
        "undo restores the pre-reorder B-rep exactly"
    );
    assert_eq!(
        controller.session.feature_history[1].order, 2,
        "the swapped row order stays after undo"
    );
    assert_eq!(
        controller.session.feature_history[2].order, 1,
        "the swapped row order stays after undo"
    );
    assert_volume(
        &mut controller,
        body,
        two_cut_volume(),
        "volume after undoing the reorder",
    );

    let restored = feature_reorder(&mut controller, 1, 2);
    assert_eq!(restored.objects, vec![ObjectId(body.0)]);
    assert_eq!(
        controller.session.feature_history[1].order, 1,
        "order 1 is back on the first cut"
    );
    assert_eq!(
        controller.session.feature_history[2].order, 2,
        "order 2 is back on the second cut"
    );
    assert_eq!(controller.session.feature_history[1].inputs, vec![first]);
    assert_eq!(controller.session.feature_history[2].inputs, vec![second]);
    assert_volume(
        &mut controller,
        body,
        two_cut_volume(),
        "volume after swapping the rows back",
    );
}
