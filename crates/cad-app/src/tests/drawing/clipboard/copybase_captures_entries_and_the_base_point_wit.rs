#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn copybase_captures_entries_and_the_base_point_without_writing() {
    let (mut app, mut session) = drawing_app();
    let rev = revision(&app);
    let depth = app
        .history
        .get(&DocumentId(1))
        .map(|h| h.undo_depth())
        .unwrap_or(0);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CopyToClipboardBase,
        CommandPayload::CopyBase {
            refs: vec![ref_of(1)],
            base: p3(2.0, 3.0, 0.0),
        },
    )
    .unwrap();
    assert_eq!(session.clipboard_len(), 1, "COPYBASE captures the refs");
    assert_eq!(
        session.clipboard_base,
        Some(p3(2.0, 3.0, 0.0)),
        "COPYBASE records the picked base point"
    );
    assert!(
        outcome.changes.is_none(),
        "COPYBASE must not write the database"
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|d| d.code == "drawing.clipboard.copybase"));
    assert_eq!(revision(&app), rev);
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map(|h| h.undo_depth())
            .unwrap_or(0),
        depth,
        "COPYBASE is read-only: no undo step"
    );
}
#[test]
pub(crate) fn copybase_is_allowed_in_viewer() {
    let (mut app, _) = drawing_app();
    let mut viewer = SessionState::new(DocumentId(1), AppMode::Viewer);
    execute(
        &mut app,
        &mut viewer,
        CommandId::CopyToClipboardBase,
        CommandPayload::CopyBase {
            refs: vec![ref_of(2)],
            base: p3(0.0, 0.0, 0.0),
        },
    )
    .unwrap();
    assert_eq!(viewer.clipboard_len(), 1, "COPYBASE is a read-only capture");
    assert_eq!(viewer.clipboard_base, Some(p3(0.0, 0.0, 0.0)));
}
#[test]
pub(crate) fn copybase_refuses_an_empty_selection_a_wrong_payload_and_a_non_finite_base() {
    let (mut app, mut session) = drawing_app();
    let rev = revision(&app);
    // No refs: an explicit refusal, never an empty clipboard success.
    let err = execute(
        &mut app,
        &mut session,
        CommandId::CopyToClipboardBase,
        CommandPayload::CopyBase {
            refs: Vec::new(),
            base: p3(0.0, 0.0, 0.0),
        },
    )
    .unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)), "{err:?}");
    // The bare selector's payload (`None`) is not this command's input.
    let err = execute(
        &mut app,
        &mut session,
        CommandId::CopyToClipboardBase,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)), "{err:?}");
    // A non-finite base is refused before anything is captured.
    let err = execute(
        &mut app,
        &mut session,
        CommandId::CopyToClipboardBase,
        CommandPayload::CopyBase {
            refs: vec![ref_of(1)],
            base: Point3 {
                x: f64::NAN,
                y: 0.0,
                z: 0.0,
            },
        },
    )
    .unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)), "{err:?}");
    assert_eq!(session.clipboard_len(), 0);
    assert_eq!(session.clipboard_base, None);
    assert_eq!(revision(&app), rev);
}
#[test]
pub(crate) fn cutbase_deletes_the_payload_refs_in_one_undo_and_commits_entries_and_base() {
    let attributes = non_default_attributes();
    let mut app = single_line_app(Some(attributes.clone()));
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CutToClipboardBase,
        CommandPayload::CutBase {
            refs: vec![ref_of(1)],
            base: p3(1.0, 2.0, 0.0),
        },
    )
    .unwrap();
    assert_eq!(outcome.diagnostics[0].code, "drawing.clipboard.cutbase");
    assert_eq!(session.clipboard_len(), 1);
    assert_eq!(
        session.clipboard_base,
        Some(p3(1.0, 2.0, 0.0)),
        "CUTBASE commits the base with the entries"
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(
        drawing.entity(EntityId(1)).is_none(),
        "CUTBASE deletes the payload refs"
    );
    assert_eq!(
        drawing.entity_render_attributes(EntityId(1)),
        cad_db::EntityRenderAttributes::default(),
        "the delete pruned the display state"
    );
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map(|h| h.undo_depth())
            .unwrap_or(0),
        1,
        "the capture + delete is exactly one undo step"
    );
    // One undo restores the entity, its geometry and its display state.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let restored = drawing.entity(EntityId(1)).expect("restored");
    match &restored.geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(start.x.abs() < 1e-9 && start.y.abs() < 1e-9, "{start:?}");
            assert!((end.x - 10.0).abs() < 1e-9 && end.y.abs() < 1e-9, "{end:?}");
        }
        other => panic!("expected a line, got {other:?}"),
    }
    assert_eq!(drawing.entity_render_attributes(EntityId(1)), attributes);
}
#[test]
pub(crate) fn cutbase_deletes_the_payload_refs_not_the_session_selection() {
    // The payload is the authority: a session selection that no longer matches the
    // snapshot the capture started with can neither add nor retarget a delete.
    let (mut app, mut session) = drawing_app();
    execute(
        &mut app,
        &mut session,
        CommandId::Select,
        CommandPayload::Selection(vec![ref_of(2)]),
    )
    .unwrap();
    execute(
        &mut app,
        &mut session,
        CommandId::CutToClipboardBase,
        CommandPayload::CutBase {
            refs: vec![ref_of(1)],
            base: p3(0.0, 0.0, 0.0),
        },
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.entity(EntityId(1)).is_none(), "payload ref deleted");
    assert!(
        drawing.entity(EntityId(2)).is_some(),
        "the unrelated selection survives"
    );
    assert_eq!(session.clipboard_len(), 1);
    assert!(session.selection.contains(&ref_of(2)));
}
#[test]
pub(crate) fn cutbase_is_refused_in_viewer_and_with_an_empty_selection() {
    let (mut app, _) = drawing_app();
    let mut viewer = SessionState::new(DocumentId(1), AppMode::Viewer);
    let err = execute(
        &mut app,
        &mut viewer,
        CommandId::CutToClipboardBase,
        CommandPayload::CutBase {
            refs: vec![ref_of(1)],
            base: p3(0.0, 0.0, 0.0),
        },
    )
    .unwrap_err();
    assert_eq!(err, CadError::PermissionDenied);
    assert_eq!(viewer.clipboard_len(), 0);

    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    let rev = revision(&app);
    let err = execute(
        &mut app,
        &mut session,
        CommandId::CutToClipboardBase,
        CommandPayload::CutBase {
            refs: Vec::new(),
            base: p3(0.0, 0.0, 0.0),
        },
    )
    .unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)), "{err:?}");
    assert_eq!(session.clipboard_len(), 0);
    assert_eq!(session.clipboard_base, None);
    assert_eq!(revision(&app), rev);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn cutbase_keeps_the_previous_clipboard_when_a_ref_is_unaddressable() {
    // "Commit only after the delete succeeded": a batch containing a ref that does
    // not resolve refuses the whole cut before any write, and the previous
    // clipboard (entries **and** base) survives untouched.
    let (mut app, mut session) = drawing_app();
    execute(
        &mut app,
        &mut session,
        CommandId::CopyToClipboardBase,
        CommandPayload::CopyBase {
            refs: vec![ref_of(2)],
            base: p3(9.0, 9.0, 0.0),
        },
    )
    .unwrap();
    let rev = revision(&app);
    let err = execute(
        &mut app,
        &mut session,
        CommandId::CutToClipboardBase,
        CommandPayload::CutBase {
            refs: vec![ref_of(1), ref_of(999)],
            base: p3(0.0, 0.0, 0.0),
        },
    )
    .unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)), "{err:?}");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(
        drawing.entity(EntityId(1)).is_some(),
        "nothing is deleted when the batch refuses"
    );
    assert_eq!(revision(&app), rev);
    assert_eq!(session.clipboard_len(), 1);
    assert_eq!(
        session.clipboard_base,
        Some(p3(9.0, 9.0, 0.0)),
        "a refused cut cannot replace the clipboard"
    );
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map(|h| h.undo_depth())
            .unwrap_or(0),
        0,
        "no undo entry for a refused cut"
    );
}
#[test]
pub(crate) fn pasteclip_after_copybase_translates_by_insertion_minus_base() {
    // The one translation rule of PASTECLIP: `insertion − clipboard base`.
    let attributes = non_default_attributes();
    let mut app = single_line_app(Some(attributes.clone()));
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    execute(
        &mut app,
        &mut session,
        CommandId::CopyToClipboardBase,
        CommandPayload::CopyBase {
            refs: vec![ref_of(1)],
            base: p3(2.0, 3.0, 0.0),
        },
    )
    .unwrap();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::PasteFromClipboard,
        CommandPayload::PasteClip {
            insertion: p3(7.0, 11.0, 0.0),
        },
    )
    .unwrap();
    assert_eq!(outcome.objects.len(), 1);
    let pasted_id = EntityId(outcome.objects[0].0);
    assert_ne!(pasted_id, EntityId(1), "paste must use a fresh id");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let pasted = drawing.entity(pasted_id).expect("pasted entity");
    // delta = (7 − 2, 11 − 3) = (5, 8); the source line is (0,0)→(10,0).
    match &pasted.geometry {
        SemanticGeometry::Line { start, end } => {
            assert!((start.x - 5.0).abs() < 1e-9, "{start:?}");
            assert!((start.y - 8.0).abs() < 1e-9, "{start:?}");
            assert!((end.x - 15.0).abs() < 1e-9, "{end:?}");
            assert!((end.y - 8.0).abs() < 1e-9, "{end:?}");
        }
        other => panic!("expected a line, got {other:?}"),
    }
    assert_eq!(pasted.layer, LayerId(0), "source layer preserved");
    assert_eq!(pasted.space, SpaceId::Model, "source space preserved");
    assert_eq!(
        drawing.entity_render_attributes(pasted_id),
        attributes,
        "the captured display state travels with the translated copy"
    );
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map(|h| h.undo_depth())
            .unwrap_or(0),
        1,
        "the whole paste is one undo step"
    );
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(pasted_id)
        .is_none());
    assert_eq!(session.clipboard_len(), 1, "the clipboard survives a paste");
    assert_eq!(session.clipboard_base, Some(p3(2.0, 3.0, 0.0)));
}
#[test]
pub(crate) fn pasteclip_after_copyclip_translates_by_the_insertion_point_itself() {
    // COPYCLIP records no base, so the base is the world origin.
    let (mut app, mut session) = drawing_app();
    execute(
        &mut app,
        &mut session,
        CommandId::Select,
        CommandPayload::Selection(vec![ref_of(1)]),
    )
    .unwrap();
    execute(
        &mut app,
        &mut session,
        CommandId::CopyToClipboard,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(
        session.clipboard_base, None,
        "COPYCLIP must not fabricate a base"
    );
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::PasteFromClipboard,
        CommandPayload::PasteClip {
            insertion: p3(3.0, 4.0, 0.0),
        },
    )
    .unwrap();
    let pasted_id = EntityId(outcome.objects[0].0);
    let pasted = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(pasted_id)
        .expect("pasted entity");
    match &pasted.geometry {
        SemanticGeometry::Line { start, end } => {
            assert!((start.x - 3.0).abs() < 1e-9, "{start:?}");
            assert!((start.y - 4.0).abs() < 1e-9, "{start:?}");
            assert!((end.x - 13.0).abs() < 1e-9, "{end:?}");
            assert!((end.y - 4.0).abs() < 1e-9, "{end:?}");
        }
        other => panic!("expected a line, got {other:?}"),
    }
}
