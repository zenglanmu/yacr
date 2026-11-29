#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn pasteorig_ignores_the_base_and_keeps_the_original_coordinates() {
    // PASTEORIG is the pre-existing PASTECLIP behaviour under its own name: the
    // base is retained on the clipboard but deliberately not applied.
    let mut app = single_line_app(None);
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
        CommandId::PasteOriginalCoordinates,
        CommandPayload::None,
    )
    .unwrap();
    let pasted_id = EntityId(outcome.objects[0].0);
    assert_ne!(pasted_id, EntityId(1));
    let pasted = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(pasted_id)
        .expect("pasted entity");
    match &pasted.geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(start.x.abs() < 1e-9 && start.y.abs() < 1e-9, "{start:?}");
            assert!((end.x - 10.0).abs() < 1e-9 && end.y.abs() < 1e-9, "{end:?}");
        }
        other => panic!("expected a line, got {other:?}"),
    }
    assert_eq!(
        session.clipboard_base,
        Some(p3(2.0, 3.0, 0.0)),
        "PASTEORIG ignores the base without clearing it"
    );
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map(|h| h.undo_depth())
            .unwrap_or(0),
        1
    );
}
#[test]
pub(crate) fn the_paste_pair_refuses_an_empty_clipboard_and_a_wrong_payload() {
    let (mut app, mut session) = drawing_app();
    let rev = revision(&app);
    // Empty clipboard: both pastes refuse explicitly (never an empty success).
    let err = execute(
        &mut app,
        &mut session,
        CommandId::PasteFromClipboard,
        CommandPayload::PasteClip {
            insertion: p3(1.0, 1.0, 0.0),
        },
    )
    .unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)), "{err:?}");
    let err = execute(
        &mut app,
        &mut session,
        CommandId::PasteOriginalCoordinates,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)), "{err:?}");
    assert_eq!(revision(&app), rev);

    // Wrong payloads, also refused before any document read.
    let err = execute(
        &mut app,
        &mut session,
        CommandId::PasteFromClipboard,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)), "{err:?}");
    let err = execute(
        &mut app,
        &mut session,
        CommandId::PasteOriginalCoordinates,
        CommandPayload::PasteClip {
            insertion: p3(0.0, 0.0, 0.0),
        },
    )
    .unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)), "{err:?}");
}
#[test]
pub(crate) fn pasteclip_refuses_a_non_finite_insertion_point() {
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
    let rev = revision(&app);
    let err = execute(
        &mut app,
        &mut session,
        CommandId::PasteFromClipboard,
        CommandPayload::PasteClip {
            insertion: Point3 {
                x: 0.0,
                y: f64::INFINITY,
                z: 0.0,
            },
        },
    )
    .unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)), "{err:?}");
    assert_eq!(revision(&app), rev);
    assert_eq!(session.clipboard_len(), 1);
}
