#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn mpedit_ltype_gen_and_heterogeneous_width_keep_the_shared_pedit_refusals() {
    // `LTYPE GEN` delegates to PEDIT, which has no linetype-generation flag:
    // a named refusal that writes nothing, for the whole batch.
    let (mut app, mut session) = build(
        vec![
            ent(
                1,
                open_polyline(vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)]),
                0,
            ),
            ent(2, closed_square(3.0), 1),
        ],
        AppMode::Work,
    );
    select(&mut app, &mut session, &[1, 2]);
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Mpedit,
        mpedit_payload(PeditEditOption::LtypeGen { enabled: true }),
    )
    .unwrap_err();
    assert!(
        error.to_string().contains("pedit.ltype_gen_unsupported"),
        "{error}"
    );
    assert_eq!(revision(&app), before, "nothing was written");
    assert_eq!(undo_depth(&app), 0);

    // A heterogeneous WIDTH batch is PEDIT's named refusal, not a partial
    // write of the polylines that happen to qualify.
    let (mut app, mut session) = build(
        vec![
            ent(
                1,
                open_polyline(vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)]),
                0,
            ),
            ent(2, line(10.0, 0.0, 12.0, 0.0), 1),
        ],
        AppMode::Work,
    );
    select(&mut app, &mut session, &[1, 2]);
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Mpedit,
        mpedit_payload(PeditEditOption::Width(2.0)),
    )
    .unwrap_err();
    assert!(error.to_string().contains("pedit.not_polyline"), "{error}");
    assert_eq!(
        revision(&app),
        before,
        "the polyline was not partially edited"
    );
    assert_eq!(undo_depth(&app), 0);
    let SemanticGeometry::Polyline { width, .. } = geometry(&app, 1) else {
        panic!("the polyline is untouched");
    };
    assert_eq!(width, 0.0);
}
#[test]
pub(crate) fn mocoro_chain_writes_one_undo_step_per_operation_and_undo_restores_it() {
    let (mut app, mut session) = build(vec![ent(1, line(0.0, 0.0, 2.0, 0.0), 0)], AppMode::Work);
    select(&mut app, &mut session, &[1]);
    let before = revision(&app);
    let mut expected = 0u64;

    execute(
        &mut app,
        &mut session,
        CommandId::Mocoro,
        CommandPayload::Mocoro(MocoroCommand::Move {
            delta: p3(3.0, 4.0, 0.0),
        }),
    )
    .expect("MOCORO MOVE");
    expected += 1;
    assert_eq!(undo_depth(&app), expected as usize);
    let SemanticGeometry::Line { start, .. } = geometry(&app, 1) else {
        panic!("MOVE keeps a LINE");
    };
    assert!((start.x - 3.0).abs() < 1e-12 && (start.y - 4.0).abs() < 1e-12);

    execute(
        &mut app,
        &mut session,
        CommandId::Mocoro,
        CommandPayload::Mocoro(MocoroCommand::Rotate {
            base: p3(3.0, 4.0, 0.0),
            degrees: 90.0,
        }),
    )
    .expect("MOCORO ROTATE");
    expected += 1;
    assert_eq!(undo_depth(&app), expected as usize);
    let SemanticGeometry::Line { end, .. } = geometry(&app, 1) else {
        panic!("ROTATE keeps a LINE");
    };
    assert!((end.x - 3.0).abs() < 1e-9 && (end.y - 6.0).abs() < 1e-9);

    execute(
        &mut app,
        &mut session,
        CommandId::Mocoro,
        CommandPayload::Mocoro(MocoroCommand::Scale {
            base: p3(3.0, 4.0, 0.0),
            factor: 2.0,
        }),
    )
    .expect("MOCORO SCALE");
    expected += 1;
    assert_eq!(undo_depth(&app), expected as usize);
    let SemanticGeometry::Line { end, .. } = geometry(&app, 1) else {
        panic!("SCALE keeps a LINE");
    };
    assert!((end.y - 8.0).abs() < 1e-9);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Mocoro,
        CommandPayload::Mocoro(MocoroCommand::Copy {
            delta: p3(10.0, 0.0, 0.0),
        }),
    )
    .expect("MOCORO COPY");
    expected += 1;
    assert_eq!(
        outcome.diagnostics[0].code, "drawing.mocoro",
        "MOCORO attributes its single undo step"
    );
    assert_eq!(undo_depth(&app), expected as usize);
    assert_eq!(
        revision(&app).0,
        before.0 + 4,
        "each of the four operations bumps exactly one revision"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        2,
        "COPY keeps the source"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        1,
        "one undo removes only the copy"
    );
}
#[test]
pub(crate) fn mocoro_refuses_bad_numbers_and_an_empty_selection_before_writing() {
    let (mut app, mut session) = build(vec![ent(1, line(0.0, 0.0, 2.0, 0.0), 0)], AppMode::Work);
    select(&mut app, &mut session, &[1]);
    let before = revision(&app);
    let cases = [
        (
            MocoroCommand::Move {
                delta: p3(f64::NAN, 0.0, 0.0),
            },
            "mocoro.invalid_delta",
        ),
        (
            MocoroCommand::Rotate {
                base: p3(f64::INFINITY, 0.0, 0.0),
                degrees: 90.0,
            },
            "mocoro.invalid_base",
        ),
        (
            MocoroCommand::Rotate {
                base: p3(0.0, 0.0, 0.0),
                degrees: f64::NAN,
            },
            "mocoro.invalid_angle",
        ),
        (
            MocoroCommand::Scale {
                base: p3(0.0, 0.0, 0.0),
                factor: 0.0,
            },
            "mocoro.invalid_factor",
        ),
    ];
    for (operation, code) in cases {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Mocoro,
            CommandPayload::Mocoro(operation),
        )
        .unwrap_err();
        assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
        assert!(error.to_string().contains(code), "{error} must name {code}");
        assert_eq!(revision(&app), before, "a refusal writes nothing");
        assert_eq!(undo_depth(&app), 0, "a refusal records no undo step");
    }

    session.selection.clear();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Mocoro,
        CommandPayload::Mocoro(MocoroCommand::Move {
            delta: p3(1.0, 0.0, 0.0),
        }),
    )
    .unwrap_err();
    assert!(
        error.to_string().contains("mocoro.selection_required"),
        "{error}"
    );
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn chamfer_angle_zero_is_a_named_refusal_and_trim_off_creates_only_the_join() {
    let (mut app, mut session) = build(
        vec![
            ent(1, line(0.0, 0.0, 10.0, 0.0), 0),
            ent(2, line(0.0, 0.0, 0.0, 10.0), 1),
        ],
        AppMode::Work,
    );
    set_number(&mut session, ToolParameter::ChamferDistanceA, 2.0);
    session
        .drafting_extras
        .corner_modes_mut()
        .set_chamfer_method(crate::session_state::ChamferMethod::Angle);
    session
        .drafting_extras
        .corner_modes_mut()
        .set_chamfer_angle_degrees(0.0)
        .unwrap();
    let before = revision(&app);
    let payload = CommandPayload::Chamfer(Box::new(TwoLineCommand {
        first: ref_of(1),
        second: ref_of(2),
        pick_first: p3(8.0, 0.0, 0.0),
        pick_second: p3(0.0, 8.0, 0.0),
    }));
    let error = execute(&mut app, &mut session, CommandId::ChamferLines, payload).unwrap_err();
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    assert!(
        error.to_string().contains("CHAMFER.angle_zero"),
        "{error} must name CHAMFER.angle_zero"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);

    // A real angle with No-Trim moves neither object and creates only the LINE.
    session
        .drafting_extras
        .corner_modes_mut()
        .set_chamfer_angle_degrees(30.0)
        .unwrap();
    session.drafting_extras.corner_modes_mut().set_trim(false);
    let payload = CommandPayload::Chamfer(Box::new(TwoLineCommand {
        first: ref_of(1),
        second: ref_of(2),
        pick_first: p3(8.0, 0.0, 0.0),
        pick_second: p3(0.0, 8.0, 0.0),
    }));
    let outcome = execute(&mut app, &mut session, CommandId::ChamferLines, payload)
        .expect("the angle method with No-Trim is supported");
    assert_eq!(outcome.objects.len(), 1, "only the joining LINE");
    assert_eq!(revision(&app).0, before.0 + 1);
    assert_eq!(undo_depth(&app), 1);
    let SemanticGeometry::Line { start, end } = geometry(&app, 1) else {
        panic!("entity 1 is untouched");
    };
    assert!((start.x).abs() < 1e-12 && (end.x - 10.0).abs() < 1e-12);
    let SemanticGeometry::Line { start, end } = geometry(&app, 2) else {
        panic!("entity 2 is untouched");
    };
    assert!((start.y).abs() < 1e-12 && (end.y - 10.0).abs() < 1e-12);
}
