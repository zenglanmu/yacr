#![allow(unused_imports, unused_macros)]
//! 3DALIGN's named refusals and the "a refusal writes nothing" contract, plus
//! the block-member / paper-space rules it inherits from the ALIGN transform
//! funnel.

use super::*;

fn exec_align3d(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::ThreeDAlign),
        payload,
    )
}

/// Assert one refused call wrote nothing and left entity 1's LINE untouched.
fn assert_refused_without_write(
    label: &str,
    session_selection: &[u128],
    payload: CommandPayload,
    expected: &str,
) -> CadError {
    let (mut app, mut session) = align3d_app();
    select_ids(&mut session, session_selection);
    let before_revision = revision(&app);
    let before_count = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let before_line = line_of(&app, 1);
    let error = exec_align3d(&mut app, &mut session, payload).expect_err(label);
    assert_eq!(revision(&app), before_revision, "{label}: no revision bump");
    assert_eq!(undo_depth(&app), 0, "{label}: no history entry");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_count,
        "{label}: no rows added or removed"
    );
    assert_eq!(line_of(&app, 1), before_line, "{label}: geometry untouched");
    match &error {
        CadError::InvalidInput(message) => assert!(
            message.starts_with(expected),
            "{label}: expected refusal starting with {expected}, got {message}"
        ),
        other => panic!("{label}: expected InvalidInput {expected}, got {other:?}"),
    }
    error
}

#[test]
pub(crate) fn align3d_refuses_wrong_point_shapes_and_empty_selection_by_name() {
    let (mut app, mut session) = align3d_app();
    let valid = align3d_payload(sources(), dests());
    select_ids(&mut session, &[1]);
    let error = exec_align3d(&mut app, &mut session, CommandPayload::None).unwrap_err();
    assert_invalid_code(error, "3dalign.points");

    let (mut app, mut session) = align3d_app();
    select_ids(&mut session, &[1]);
    let error = exec_align3d(
        &mut app,
        &mut session,
        CommandPayload::Points(vec![sources()[0], sources()[1], sources()[2]]),
    )
    .unwrap_err();
    assert_invalid_code(error, "3dalign.points");

    // The 2D ALIGN dedicated payload is not accepted by 3DALIGN.
    let (mut app, mut session) = align3d_app();
    select_ids(&mut session, &[1]);
    let error = exec_align3d(
        &mut app,
        &mut session,
        CommandPayload::Align {
            refs: vec![ref_of(1)],
            source1: sources()[0],
            dest1: dests()[0],
            source2: sources()[1],
            dest2: dests()[1],
        },
    )
    .unwrap_err();
    assert_invalid_code(error, "3dalign.points");

    // Empty selection with a perfectly valid six-point payload.
    let error = assert_refused_without_write("empty selection", &[], valid, "3dalign.selection");
    assert!(matches!(error, CadError::InvalidInput(_)));
}

#[test]
pub(crate) fn align3d_refuses_non_finite_and_degenerate_triangles_without_write() {
    let mut nan = dests();
    nan[0].x = f64::NAN;
    assert_refused_without_write(
        "non-finite point",
        &[1],
        align3d_payload(sources(), nan),
        "3dalign.non_finite",
    );

    let coincident_sources = [p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 0.0), p3(0.0, 1.0, 0.0)];
    assert_refused_without_write(
        "coincident first source pair",
        &[1],
        align3d_payload(coincident_sources, dests()),
        "3dalign.source_degenerate",
    );

    let collinear_sources = [p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0), p3(2.0, 0.0, 0.0)];
    assert_refused_without_write(
        "collinear source triple",
        &[1],
        align3d_payload(collinear_sources, dests()),
        "3dalign.source_degenerate",
    );

    let coincident_dests = [
        p3(10.0, 20.0, 30.0),
        p3(10.0, 20.0, 30.0),
        p3(9.0, 20.0, 30.0),
    ];
    assert_refused_without_write(
        "coincident first destination pair",
        &[1],
        align3d_payload(sources(), coincident_dests),
        "3dalign.dest_degenerate",
    );

    let collinear_dests = [
        p3(10.0, 20.0, 30.0),
        p3(10.0, 20.0, 31.0),
        p3(10.0, 20.0, 32.0),
    ];
    assert_refused_without_write(
        "collinear destination triple",
        &[1],
        align3d_payload(sources(), collinear_dests),
        "3dalign.dest_degenerate",
    );
}

#[test]
pub(crate) fn align3d_refuses_a_non_congruent_pair_without_write() {
    // Same shape, different size: three pair points never scale.
    let scaled = [
        p3(10.0, 20.0, 30.0),
        p3(10.0, 20.0, 32.0),
        p3(8.0, 20.0, 30.0),
    ];
    assert_refused_without_write(
        "non-congruent triangle pair",
        &[1],
        align3d_payload(sources(), scaled),
        "3dalign.non_congruent",
    );
}

#[test]
pub(crate) fn align3d_refuses_a_foreign_reference_without_write() {
    let (mut app, mut session) = align3d_app();
    let foreign = SelectionRef {
        document: DocumentId(2),
        ..ref_of(1)
    };
    session.selection.replace(vec![foreign]);
    let before = revision(&app);
    let error = exec_align3d(&mut app, &mut session, align3d_payload(sources(), dests()))
        .expect_err("a reference from another document is refused");
    assert_invalid_code(error, "3dalign.selection");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    let (start, end) = line_of(&app, 1);
    assert!(near(start, p3(0.0, 0.0, 0.0)) && near(end, p3(1.0, 0.0, 0.0)));
}

#[test]
pub(crate) fn align3d_refuses_untransformable_geometry_and_writes_nothing() {
    // A supported LINE plus an Opaque entity: the whole command refuses rather
    // than dropping the untransformable source from the transform.
    let mut app = line_and_opaque_app();
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    select_ids(&mut session, &[1, 2]);
    let before = revision(&app);
    let error = exec_align3d(&mut app, &mut session, align3d_payload(sources(), dests()))
        .expect_err("an untransformable selection refuses the whole command");
    match error {
        CadError::Unsupported(reason) => assert!(
            reason.starts_with("3dalign.unsupported_geometry"),
            "expected 3dalign.unsupported_geometry, got {reason}"
        ),
        other => panic!("expected Unsupported, got {other:?}"),
    }
    assert_eq!(revision(&app), before, "a refusal changes nothing");
    assert_eq!(undo_depth(&app), 0, "a refusal records no history");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(drawing.entity_count(), 2, "both entities are retained");
    match &drawing.entity(EntityId(1)).unwrap().geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(near(*start, p3(0.0, 0.0, 0.0)));
            assert!(near(*end, p3(10.0, 0.0, 0.0)));
        }
        other => panic!("expected the untouched LINE, got {other:?}"),
    }
}

#[test]
pub(crate) fn viewer_mode_refuses_3dalign_without_writing() {
    let (mut app, mut session) = align3d_app();
    select_ids(&mut session, &[1]);
    session
        .switch_mode(AppMode::Viewer)
        .expect("Viewer mode is available");
    let before = revision(&app);
    let error = exec_align3d(&mut app, &mut session, align3d_payload(sources(), dests()))
        .expect_err("3DALIGN is Work-only");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    let (start, end) = line_of(&app, 1);
    assert!(near(start, p3(0.0, 0.0, 0.0)) && near(end, p3(1.0, 0.0, 0.0)));
}

#[test]
pub(crate) fn align3d_block_member_edits_the_block_definition_with_the_align_diagnostic() {
    // The rules follow the shared ALIGN transform funnel: a block-member ref
    // transforms the block definition's member entity as a whole and emits the
    // instance diagnostic (`drawing.align3d.instance`); the INSERT row itself
    // keeps its placement. This is not a silent whole-instance edit.
    let (mut app, mut session) = align3d_app();
    let insert_before = stored(&app, 5);
    let member = SelectionRef {
        document: DocumentId(1),
        entity: EntityId(99),
        instance: InstancePath(vec![EntityId(5)]),
        sub_element: None,
    };
    session.selection.replace(vec![member]);
    let before = revision(&app);
    let outcome = exec_align3d(&mut app, &mut session, align3d_payload(sources(), dests()))
        .expect("a block-member ref transforms the block definition like ALIGN");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "drawing.align3d.instance"),
        "expected the instance diagnostic, got {:?}",
        outcome.diagnostics
    );
    let (start, end) = line_of(&app, 99);
    assert!(near(start, expected(p3(0.0, 0.0, 0.0))), "{start:?}");
    assert!(near(end, expected(p3(1.0, 0.0, 0.0))), "{end:?}");
    assert_eq!(
        stored(&app, 5).geometry,
        insert_before.geometry,
        "the INSERT placement is untouched"
    );
    assert_eq!(revision(&app).0, before.0 + 1);
    assert_eq!(undo_depth(&app), 1);
}

#[test]
pub(crate) fn align3d_paper_space_row_transforms_in_place_like_align() {
    // Like ALIGN/ROTATE3D's shared transform funnel, 3DALIGN has no additional
    // model-space-only filter: a selected paper-space entity transforms in
    // place and keeps its Paper(layout) space. The model-space rows are
    // untouched because they are not selected.
    let (mut app, mut session) = align3d_app();
    select_ids(&mut session, &[7]);
    let before = revision(&app);
    let outcome = exec_align3d(&mut app, &mut session, align3d_payload(sources(), dests()))
        .expect("the shared ALIGN transform funnel transforms a paper-space row");
    assert!(outcome.changes.is_some());
    let (start, end) = line_of(&app, 7);
    assert!(near(start, expected(p3(0.0, 0.0, 0.0))), "{start:?}");
    assert!(near(end, expected(p3(1.0, 0.0, 0.0))), "{end:?}");
    assert_eq!(stored(&app, 7).space, SpaceId::Paper(LayoutId(1)));
    let (model_start, model_end) = line_of(&app, 1);
    assert!(near(model_start, p3(0.0, 0.0, 0.0)) && near(model_end, p3(1.0, 0.0, 0.0)));
    assert_eq!(revision(&app).0, before.0 + 1);
    assert_eq!(undo_depth(&app), 1);
}
