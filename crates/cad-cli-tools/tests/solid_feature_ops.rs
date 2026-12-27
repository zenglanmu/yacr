//! Feature-history operations on a real `solidcore` feature chain:
//! `FEATURESUPPRESS`/`FEATUREUNSUPPRESS`, `ROLLBACK`/`ROLLFORWARD`,
//! `FEATUREDELETE` and `FEATUREREORDER`, with exact volumes from `MASSPROP`,
//! history rows, revision/undo bookkeeping and snapshot reopen.
//!
//! Fixture (copied from `solid_feature_edit_cut.rs`, r177):
//! - base: real `EXTRUDE` of a 40 × 30 rectangle 20 thick (volume 24000);
//! - blind cut: real `EXTRUDECUT 8` of a r = 5 circle at (20, 15, 0)
//!   (volume 24000 − 200π ≈ 23371.681);
//! - second blind cut: real `EXTRUDECUT 5` of a r = 4 circle at (10, 10, 0);
//!   the two circles are disjoint (centre distance √125 ≈ 11.18 > 5 + 4), so
//!   the pair removes 280π (volume 24000 − 280π ≈ 23120.354).
//!
//! Semantics pinned against the module docs and the fake-modeler tests in
//! `crates/cad-app/src/tests/drawing/extrude_profile/`:
//! - `FEATURESUPPRESS`/`FEATUREUNSUPPRESS` hide the target body (explicit 0.0
//!   transparency) until no suppressed row remains (`ByLayer`), and suppress
//!   is a real chain edit: the target body is rebuilt from its base `EXTRUDE`
//!   through the rows strictly before the first suppressed row. Suppressing the
//!   cut row therefore rebuilds the base extrusion only, so its `MASSPROP`
//!   volume becomes 24000 instead of 24000 − 200π; `live_feature_history` keeps
//!   the row marked `suppressed` and filters later rows on the same target.
//!   Undo restores the pre-suppression B-rep and display state in one step (and
//!   `reconcile_suppression` clears the flag), so the blind-cut volume returns.
//! - `ROLLBACK <order>` must name an applied row strictly before the last row
//!   (`ROLLBACK 1` on a base+cut chain is refused `feature.rollback_tail`);
//!   `ROLLBACK 0` rebuilds the base only (volume 24000), keeps both history
//!   rows, and stores the per-target marker; `ROLLFORWARD` clears the marker
//!   and rebuilds the full chain (volume 24000 − 200π).
//! - `FEATUREDELETE 1` removes the cut row and rebuilds the base (volume 24000);
//!   undo restores the pre-delete B-rep (volume 24000 − 200π) but the removed
//!   row stays removed (history is session metadata).
//! - `FEATUREREORDER 2 1` swaps the two cut rows and replays the chain; because
//!   the two cuts are disjoint the volume is unchanged, the rows' orders and
//!   inputs swap, undo restores the pre-swap B-rep while the swap stays, and
//!   `FEATUREREORDER 1 2` swaps back.
//! - invalid orders refuse by name before any write; a self-reorder is the
//!   named `feature.reorder_unchanged` no-op.
//!
//! **Evidence boundary**: Linux x86-64 contract only (real `solidcore`, no GPU,
//! no window, no carrier). It is not visual/pixel/performance evidence and says
//! nothing about non-Linux modeler wiring.

mod common;

use cad_app::{
    live_feature_history, CommandId, CommandPayload, FeatureOrderInput, FeatureReorderInput,
    FeatureRollbackMark,
};
use cad_db::FeatureOperation;
use cad_domain::{ObjectId, Revision};
use common::solid_feature_ops_helpers::*;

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
