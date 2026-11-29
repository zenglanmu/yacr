#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn union_commits_one_body_deletes_the_operands_and_one_undo_restores_them() {
    let (mut controller, gate, ops) = controller(Answer::Body);
    let first = create_box(&mut controller, 0.0);
    let second = create_box(&mut controller, 0.5);
    select(&mut controller, &[first, second]);
    let revision_before = revision(&controller);
    let undo_before = undo_depth(&controller);

    controller
        .execute(boolean(&controller, ExtendedCommandId::Union))
        .expect("UNION starts a job");
    // The command wrote nothing yet.
    assert_eq!(entity_count(&controller), 2);
    assert_eq!(revision(&controller), revision_before);
    assert_eq!(undo_depth(&controller), undo_before);
    assert!(
        matches!(controller.poll_solid_boolean(), SolidBooleanPoll::Running),
        "the gated worker is still running"
    );

    gate.release();
    let poll = wait_settled(&mut controller);
    let SolidBooleanPoll::Done {
        object,
        diagnostics,
    } = poll
    else {
        panic!("UNION should commit, got {poll:?}");
    };
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "solid.test_note"),
        "the kernel notes are carried through: {diagnostics:?}"
    );
    assert_eq!(entity_count(&controller), 1, "the operands are gone");
    assert!(is_solid(&controller, EntityId(object.0)));
    assert!(
        !is_solid(&controller, first),
        "the first operand was deleted"
    );
    assert!(!is_solid(&controller, second));
    assert_eq!(revision(&controller), Revision(revision_before.0 + 1));
    assert_eq!(undo_depth(&controller), undo_before + 1, "one undo step");
    assert_eq!(*ops.lock().unwrap(), vec![BooleanOp::Union]);

    controller
        .execute(Command {
            schema_version: 1,
            id: CommandId::Undo,
            document: controller.document_id,
            viewport: controller.viewport_id,
            payload: CommandPayload::None,
        })
        .expect("undo");
    assert_eq!(entity_count(&controller), 2, "one undo restores the group");
    assert!(is_solid(&controller, first));
    assert!(is_solid(&controller, second));
    assert!(
        !is_solid(&controller, EntityId(object.0)),
        "the combined body is gone"
    );

    // Redo replays the same one-step record: one body again, operands gone.
    controller
        .execute(Command {
            schema_version: 1,
            id: CommandId::Redo,
            document: controller.document_id,
            viewport: controller.viewport_id,
            payload: CommandPayload::None,
        })
        .expect("redo");
    assert_eq!(entity_count(&controller), 1, "redo restores the result");
    assert!(is_solid(&controller, EntityId(object.0)));
    assert!(!is_solid(&controller, first));
    assert!(!is_solid(&controller, second));
}
#[test]
pub(crate) fn subtract_and_intersect_commit_one_body_each() {
    for (ext, expected) in [
        (ExtendedCommandId::Subtract, BooleanOp::Subtract),
        (ExtendedCommandId::Intersect, BooleanOp::Intersect),
    ] {
        let (mut controller, gate, ops) = controller(Answer::Body);
        let first = create_box(&mut controller, 0.0);
        let second = create_box(&mut controller, 0.5);
        select(&mut controller, &[first, second]);
        controller
            .execute(boolean(&controller, ext))
            .unwrap_or_else(|error| panic!("{ext:?} starts: {error:?}"));
        assert!(
            matches!(controller.poll_solid_boolean(), SolidBooleanPoll::Running),
            "{ext:?} runs on a worker, not on the command thread"
        );
        gate.release();
        let poll = wait_settled(&mut controller);
        assert!(
            matches!(poll, SolidBooleanPoll::Done { .. }),
            "{ext:?}: {poll:?}"
        );
        assert_eq!(entity_count(&controller), 1, "{ext:?}");
        assert_eq!(*ops.lock().unwrap(), vec![expected], "{ext:?}");
    }
}
#[test]
pub(crate) fn an_unsupported_kernel_answer_is_reported_and_writes_nothing() {
    let (mut controller, gate, _) = controller(Answer::Unsupported);
    let first = create_box(&mut controller, 0.0);
    let second = create_box(&mut controller, 0.5);
    select(&mut controller, &[first, second]);
    let revision_before = revision(&controller);
    let undo_before = undo_depth(&controller);
    controller
        .execute(boolean(&controller, ExtendedCommandId::Union))
        .expect("starts");

    gate.release();
    match wait_settled(&mut controller) {
        SolidBooleanPoll::Failed { error } => assert_eq!(
            error,
            CadError::Unsupported(
                "solid.lift_requires_planar: the fake kernel only folds planar bodies".into()
            )
        ),
        poll => panic!("an unsupported operand must fail, got {poll:?}"),
    }
    assert_eq!(entity_count(&controller), 2);
    assert_eq!(revision(&controller), revision_before);
    assert_eq!(undo_depth(&controller), undo_before);
}
#[test]
pub(crate) fn a_multi_shell_boolean_result_is_refused_by_name_and_writes_nothing() {
    let (mut controller, gate, _) = controller(Answer::MultiShell);
    let first = create_box(&mut controller, 0.0);
    let second = create_box(&mut controller, 0.5);
    select(&mut controller, &[first, second]);
    let revision_before = revision(&controller);
    let undo_before = undo_depth(&controller);

    controller
        .execute(boolean(&controller, ExtendedCommandId::Union))
        .expect("UNION starts");
    assert!(
        matches!(controller.poll_solid_boolean(), SolidBooleanPoll::Running),
        "the worker folds before the host can reject the shape"
    );
    gate.release();
    match wait_settled(&mut controller) {
        SolidBooleanPoll::Failed { error } => match error {
            CadError::Unsupported(reason) => assert!(
                reason.starts_with(crate::app_drawing::solids::BOOLEAN_RESULT_NOT_SINGLE_SHELL),
                "{reason}"
            ),
            other => panic!("a multi-shell result must be Unsupported, got {other:?}"),
        },
        poll => panic!("a multi-shell result must be refused, got {poll:?}"),
    }

    // Nothing was written: both operands survive, no revision and no undo step.
    assert_eq!(entity_count(&controller), 2, "the operands survive");
    assert_eq!(revision(&controller), revision_before);
    assert_eq!(undo_depth(&controller), undo_before);
    assert!(is_solid(&controller, first));
    assert!(is_solid(&controller, second));
    assert!(
        matches!(controller.poll_solid_boolean(), SolidBooleanPoll::Idle),
        "the job slot is released after the refusal"
    );
}
#[test]
pub(crate) fn an_operand_edited_while_the_job_ran_discards_the_result_as_stale() {
    let (mut controller, gate, _) = controller(Answer::Body);
    let first = create_box(&mut controller, 0.0);
    let second = create_box(&mut controller, 0.5);
    select(&mut controller, &[first, second]);
    controller
        .execute(boolean(&controller, ExtendedCommandId::Union))
        .expect("starts");
    assert!(matches!(
        controller.poll_solid_boolean(),
        SolidBooleanPoll::Running
    ));

    // Edit one operand *after* the snapshot: the worker's result is now based on
    // geometry the drawing no longer has.
    controller
        .execute(Command {
            schema_version: 1,
            id: CommandId::MoveEntities,
            document: controller.document_id,
            viewport: controller.viewport_id,
            payload: CommandPayload::Move {
                refs: vec![SelectionRef {
                    document: controller.document_id,
                    entity: second,
                    instance: InstancePath::default(),
                    sub_element: None,
                }],
                delta: p3(5.0, 0.0, 0.0),
            },
        })
        .expect("MOVE");
    let revision_after_move = revision(&controller);
    let undo_after_move = undo_depth(&controller);

    gate.release();
    let poll = wait_settled(&mut controller);
    assert!(
        matches!(poll, SolidBooleanPoll::Stale),
        "a changed operand discards the result, got {poll:?}"
    );
    assert_eq!(entity_count(&controller), 2, "the edit survives");
    assert_eq!(revision(&controller), revision_after_move);
    assert_eq!(undo_depth(&controller), undo_after_move);
    assert!(is_solid(&controller, first));
    assert!(is_solid(&controller, second));
}
#[test]
pub(crate) fn cancelling_the_job_never_publishes() {
    let (mut controller, gate, _) = controller(Answer::Body);
    let first = create_box(&mut controller, 0.0);
    let second = create_box(&mut controller, 0.5);
    select(&mut controller, &[first, second]);
    let revision_before = revision(&controller);
    let undo_before = undo_depth(&controller);
    controller
        .execute(boolean(&controller, ExtendedCommandId::Subtract))
        .expect("starts");
    assert!(matches!(
        controller.poll_solid_boolean(),
        SolidBooleanPoll::Running
    ));
    controller.cancel_solid_boolean();
    gate.release();
    let poll = wait_settled(&mut controller);
    assert!(
        matches!(poll, SolidBooleanPoll::Cancelled),
        "a cancelled job reports Cancelled, got {poll:?}"
    );
    assert_eq!(entity_count(&controller), 2);
    assert_eq!(revision(&controller), revision_before);
    assert_eq!(undo_depth(&controller), undo_before);
    // The slot is released; a further poll is genuinely idle.
    assert!(matches!(
        controller.poll_solid_boolean(),
        SolidBooleanPoll::Idle
    ));
}
#[test]
pub(crate) fn replacing_the_document_cancels_the_job_before_it_can_publish() {
    let (mut controller, gate, _) = controller(Answer::Body);
    let first = create_box(&mut controller, 0.0);
    let second = create_box(&mut controller, 0.5);
    select(&mut controller, &[first, second]);
    controller
        .execute(boolean(&controller, ExtendedCommandId::Union))
        .expect("starts");
    assert!(matches!(
        controller.poll_solid_boolean(),
        SolidBooleanPoll::Running
    ));
    controller
        .new_blank_document()
        .expect("New supersedes the job");
    gate.release();
    assert!(matches!(
        controller.poll_solid_boolean(),
        SolidBooleanPoll::Idle | SolidBooleanPoll::Cancelled
    ));
    assert_eq!(entity_count(&controller), 0, "the fresh document is empty");
}
#[test]
pub(crate) fn a_second_boolean_supersedes_the_first_and_the_old_result_never_publishes() {
    let (mut controller, gate, _) = controller(Answer::Body);
    let first = create_box(&mut controller, 0.0);
    let second = create_box(&mut controller, 0.5);
    select(&mut controller, &[first, second]);

    controller
        .execute(boolean(&controller, ExtendedCommandId::Union))
        .expect("the first boolean starts");
    assert!(matches!(
        controller.poll_solid_boolean(),
        SolidBooleanPoll::Running
    ));
    // Supersede while the first worker is still inside the kernel call.
    controller
        .execute(boolean(&controller, ExtendedCommandId::Intersect))
        .expect("the second boolean supersedes the first");
    gate.release();

    let poll = wait_settled(&mut controller);
    assert!(
        matches!(poll, SolidBooleanPoll::Done { .. }),
        "only the current job publishes, got {poll:?}"
    );
    assert_eq!(entity_count(&controller), 1, "exactly one combined body");
    assert_eq!(
        undo_depth(&controller),
        3,
        "two BOX creates + exactly one boolean record"
    );
    assert!(!is_solid(&controller, first));
    assert!(!is_solid(&controller, second));
    assert!(matches!(
        controller.poll_solid_boolean(),
        SolidBooleanPoll::Idle
    ));
}
#[test]
pub(crate) fn a_panicking_worker_is_failed_never_cancelled() {
    let mut controller = controller_with(Arc::new(PanicModeler));
    let first = create_box(&mut controller, 0.0);
    let second = create_box(&mut controller, 0.5);
    select(&mut controller, &[first, second]);
    let undo_before = undo_depth(&controller);
    controller
        .execute(boolean(&controller, ExtendedCommandId::Union))
        .expect("starts");

    match wait_settled(&mut controller) {
        SolidBooleanPoll::Failed { error } => match error {
            CadError::Invariant(reason) => assert!(
                reason.starts_with(crate::tasks::SOLID_BOOLEAN_WORKER_PANICKED),
                "{reason}"
            ),
            other => panic!("a panic must be Invariant, got {other:?}"),
        },
        SolidBooleanPoll::Cancelled => panic!("a panic must never be reported as a cancel"),
        poll => panic!("a panic must fail, got {poll:?}"),
    }
    assert_eq!(entity_count(&controller), 2, "nothing published");
    assert_eq!(undo_depth(&controller), undo_before, "no undo step");
    assert!(is_solid(&controller, first));
    assert!(is_solid(&controller, second));
}
#[test]
pub(crate) fn the_result_inherits_the_first_operand_layer_space_and_draw_order() {
    let (mut controller, gate, _) = controller(Answer::Body);
    controller
        .execute(Command {
            schema_version: 1,
            id: CommandId::CreateLayer,
            document: controller.document_id,
            viewport: controller.viewport_id,
            payload: CommandPayload::CreateLayer("WALLS".into()),
        })
        .expect("layer create");
    let document = controller.document_id;
    let layer = controller.application.workspace.documents[&document]
        .drawing
        .layers()
        .find(|layer| layer.name == "WALLS")
        .expect("WALLS exists")
        .id;
    controller.session.active_layer = layer;
    let first = create_box(&mut controller, 0.0);
    let second = create_box(&mut controller, 0.5);
    let (first_order, second_order) = {
        let drawing = &controller.application.workspace.documents[&document].drawing;
        (
            drawing.entity(first).expect("first").draw_order,
            drawing.entity(second).expect("second").draw_order,
        )
    };
    assert!(second_order > first_order, "the second body is later");

    select(&mut controller, &[first, second]);
    controller
        .execute(boolean(&controller, ExtendedCommandId::Union))
        .expect("starts");
    gate.release();
    let poll = wait_settled(&mut controller);
    let SolidBooleanPoll::Done { object, .. } = poll else {
        panic!("UNION should commit, got {poll:?}");
    };
    let drawing = &controller.application.workspace.documents[&document].drawing;
    let entity = drawing
        .entity(EntityId(object.0))
        .expect("the combined row exists");
    assert_eq!(entity.layer, layer, "first operand's layer");
    assert_eq!(entity.space, SpaceId::Model, "first operand's space");
    assert_eq!(entity.draw_order, first_order, "first operand's draw order");
}
