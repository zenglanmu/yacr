#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn operands_must_share_one_layer() {
    let (mut app, mut session, ops) = app_with_modeler();
    let first = create_box(&mut app, &mut session);
    session.active_layer = LayerId(3);
    let second = create_box(&mut app, &mut session);
    session.active_layer = LayerId(0);
    select(&mut session, &[first, second]);
    let before = revision(&app);

    let text = invalid_text(
        execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::Union),
            CommandPayload::None,
        )
        .expect_err("a boolean never merges layers"),
    );
    assert!(text.starts_with("boolean.layer_mismatch:"), "{text}");
    assert!(ops.lock().unwrap().is_empty(), "the modeler never ran");
    assert_eq!(revision(&app), before);
    assert_eq!(entity_count(&app), 2);
}
#[test]
pub(crate) fn a_carrier_without_a_modeler_refuses_every_boolean_before_it_starts() {
    for ext in [
        ExtendedCommandId::Union,
        ExtendedCommandId::Subtract,
        ExtendedCommandId::Intersect,
    ] {
        let (mut app, mut session) = application_with_document();
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ext),
            CommandPayload::None,
        )
        .expect_err("no modeler, no boolean");
        assert_eq!(
            error,
            CadError::Unsupported("unsupported-runtime: solid-modeler".into()),
            "{ext:?}"
        );
        assert!(matches!(
            app.poll_solid_boolean_take(),
            SolidBooleanTake::Idle
        ));
        assert_eq!(revision(&app), Revision(0));
        assert!(!app.can_undo(&DocumentId(1)));
    }
}
#[test]
pub(crate) fn a_multi_shell_or_empty_boolean_result_is_refused_by_name() {
    use crate::app_drawing::solids::{validate_boolean_result, BOOLEAN_RESULT_NOT_SINGLE_SHELL};

    // One closed shell is the representable shape.
    validate_boolean_result(&unit_box()).expect("a unit box is one connected shell");

    // Two shells = a multi-lump body (a disjoint UNION). This build cannot store
    // it faithfully, so the gate refuses before the host can stage anything.
    let mut multi = unit_box();
    let mut second = multi.shells[0].clone();
    second.id = 1;
    multi.shells.push(second);
    let error = validate_boolean_result(&multi).expect_err("two shells are refused");
    match error {
        CadError::Unsupported(reason) => {
            assert!(
                reason.starts_with(BOOLEAN_RESULT_NOT_SINGLE_SHELL),
                "{reason}"
            );
            assert!(reason.contains("2 shell(s)"), "{reason}");
            assert!(reason.contains("nothing was written"), "{reason}");
        }
        other => panic!("a representability refusal is Unsupported, got {other:?}"),
    }

    // A shell with no faces is not a body either.
    let mut empty = unit_box();
    empty.shells[0].faces.clear();
    let error = validate_boolean_result(&empty).expect_err("an empty shell is refused");
    assert!(
        matches!(error, CadError::Unsupported(ref reason) if reason.starts_with(BOOLEAN_RESULT_NOT_SINGLE_SHELL))
    );
}
#[test]
pub(crate) fn a_boolean_takes_no_payload() {
    let (mut app, mut session, ops) = app_with_modeler();
    let first = create_box(&mut app, &mut session);
    let second = create_box(&mut app, &mut session);
    select(&mut session, &[first, second]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Union),
        CommandPayload::Points(vec![p(0.0, 0.0, 0.0), p(1.0, 1.0, 1.0)]),
    )
    .expect_err("UNION takes no payload");
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    assert!(ops.lock().unwrap().is_empty());
}
