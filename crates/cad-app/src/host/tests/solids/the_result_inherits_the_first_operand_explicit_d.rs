#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn the_result_inherits_the_first_operand_explicit_display_state() {
    let (mut controller, gate, _) = controller(Answer::Body);
    set_color(&mut controller, 5);
    let first = create_box(&mut controller, 0.0);
    set_color(&mut controller, 256);
    let second = create_box(&mut controller, 0.5);
    let rgb = crate::property_value::rgb_for_aci(5).expect("ACI 5 is a real colour");
    let explicit = cad_db::EntityColor::Explicit(rgb);
    select(&mut controller, &[first, second]);
    controller
        .execute(boolean(&controller, ExtendedCommandId::Union))
        .expect("starts");
    gate.release();
    let poll = wait_settled(&mut controller);
    let SolidBooleanPoll::Done { object, .. } = poll else {
        panic!("UNION should commit, got {poll:?}");
    };
    let combined = EntityId(object.0);
    let document = controller.document_id;
    {
        let drawing = &controller.application.workspace.documents[&document].drawing;
        assert_eq!(
            drawing.entity_render_attributes(combined).color,
            explicit,
            "the result keeps the first operand's colour"
        );
    }

    // One undo restores both operands with their own states.
    controller
        .execute(Command {
            schema_version: 1,
            id: CommandId::Undo,
            document: controller.document_id,
            viewport: controller.viewport_id,
            payload: CommandPayload::None,
        })
        .expect("undo");
    {
        let drawing = &controller.application.workspace.documents[&document].drawing;
        assert_eq!(
            drawing.entity_render_attributes(first).color,
            explicit,
            "the first operand is restored with its colour"
        );
        assert_eq!(
            drawing.entity_render_attributes(second).color,
            cad_db::EntityColor::ByLayer,
            "the second operand is restored ByLayer"
        );
    }

    // Redo replays the insert patch: the result comes back with the override.
    controller
        .execute(Command {
            schema_version: 1,
            id: CommandId::Redo,
            document: controller.document_id,
            viewport: controller.viewport_id,
            payload: CommandPayload::None,
        })
        .expect("redo");
    let drawing = &controller.application.workspace.documents[&document].drawing;
    assert_eq!(
        drawing.entity_render_attributes(combined).color,
        explicit,
        "redo restores the result's inherited display state"
    );
}
#[test]
pub(crate) fn a_primitive_while_a_boolean_runs_is_refused_by_name_before_any_write() {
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
    let count_before = entity_count(&controller);
    let undo_before = undo_depth(&controller);

    let error = controller
        .execute(box_command(&controller, 9.0))
        .expect_err("the shared kernel mutex is busy");
    assert_eq!(
        error,
        CadError::Unsupported(
            "solid.boolean_busy: a boolean is running; wait for it to settle before creating another solid"
                .into()
        )
    );
    assert_eq!(
        entity_count(&controller),
        count_before,
        "nothing was written"
    );
    assert_eq!(undo_depth(&controller), undo_before, "no undo step");

    // Settle the job so the test leaves no blocked worker behind.
    controller.cancel_solid_boolean();
    gate.release();
    let _ = wait_settled(&mut controller);
}
