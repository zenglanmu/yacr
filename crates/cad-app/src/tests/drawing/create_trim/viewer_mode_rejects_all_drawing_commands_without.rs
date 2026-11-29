#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn viewer_mode_rejects_all_drawing_commands_without_change() {
    let (mut app, mut session) = drawing_app();
    let mut viewer = SessionState::new(DocumentId(1), AppMode::Viewer);
    let rev = revision(&app);
    let cases = [
        (
            CommandId::CreateLine,
            CommandPayload::Points(vec![point(0.0, 0.0), point(1.0, 0.0)]),
        ),
        (
            CommandId::CreateCircle,
            CommandPayload::Points(vec![point(0.0, 0.0), point(1.0, 0.0)]),
        ),
        (
            CommandId::CreateArc,
            CommandPayload::Points(vec![point(0.0, 0.0), point(1.0, 1.0), point(2.0, 0.0)]),
        ),
        (
            CommandId::MoveEntities,
            CommandPayload::Move {
                refs: vec![ref_of(1)],
                delta: p3(1.0, 0.0, 0.0),
            },
        ),
        (
            CommandId::TrimEntity,
            CommandPayload::Trim {
                target: ref_of(1),
                boundary: vec![ref_of(2)],
                pick_point: point(1.0, 0.0),
            },
        ),
        (
            CommandId::ExtendEntity,
            CommandPayload::Extend {
                target: ref_of(1),
                boundary: vec![ref_of(2)],
                pick_point: point(9.0, 0.0),
            },
        ),
        (CommandId::EraseEntities, CommandPayload::None),
        (
            CommandId::CopyEntities,
            CommandPayload::Copy {
                refs: vec![ref_of(1)],
                delta: p3(1.0, 0.0, 0.0),
            },
        ),
        (
            CommandId::RotateEntities,
            CommandPayload::Rotate {
                refs: vec![ref_of(1)],
                base: point(0.0, 0.0),
                angle: std::f64::consts::FRAC_PI_2,
            },
        ),
        (
            CommandId::ScaleEntities,
            CommandPayload::Scale {
                refs: vec![ref_of(1)],
                base: point(0.0, 0.0),
                factor: 2.0,
            },
        ),
        (
            CommandId::MirrorEntities,
            CommandPayload::Mirror {
                refs: vec![ref_of(1)],
                axis_start: point(0.0, 0.0),
                axis_end: point(1.0, 1.0),
            },
        ),
        (CommandId::CutToClipboard, CommandPayload::None),
        (
            CommandId::PasteFromClipboard,
            CommandPayload::PasteClip {
                insertion: point(0.0, 0.0),
            },
        ),
        (CommandId::PasteOriginalCoordinates, CommandPayload::None),
        (
            CommandId::CutToClipboardBase,
            CommandPayload::CutBase {
                refs: vec![ref_of(1)],
                base: point(0.0, 0.0),
            },
        ),
        (
            CommandId::OffsetEntity,
            CommandPayload::Offset {
                refs: vec![ref_of(1)],
                side_point: point(0.0, 1.0),
            },
        ),
    ];
    for (id, payload) in cases {
        let err = execute(&mut app, &mut viewer, id, payload).unwrap_err();
        assert_eq!(err, CadError::PermissionDenied, "{id:?}");
    }
    assert_eq!(revision(&app), rev);
    assert!(!app.can_undo(&DocumentId(1)));
    // Silence the unused-mut warning on the shared session.
    let _ = &mut session;
}
#[test]
pub(crate) fn drawing_commands_are_work_only_in_the_catalogue() {
    for id in [
        CommandId::CreateLine,
        CommandId::CreateCircle,
        CommandId::CreateArc,
        CommandId::MoveEntities,
        CommandId::TrimEntity,
        CommandId::ExtendEntity,
        CommandId::EraseEntities,
        CommandId::Join,
        CommandId::CopyEntities,
        CommandId::RotateEntities,
        CommandId::ScaleEntities,
        CommandId::MirrorEntities,
        CommandId::CutToClipboard,
        CommandId::PasteFromClipboard,
        CommandId::CutToClipboardBase,
        CommandId::PasteOriginalCoordinates,
        CommandId::OffsetEntity,
        CommandId::SetActiveLayer,
        CommandId::ScaleText,
        CommandId::Reverse,
        CommandId::Pedit,
        CommandId::Oops,
        CommandId::Overkill,
        CommandId::BreakAtPoint,
        CommandId::Torient,
        CommandId::TCase,
        CommandId::Txt2MText,
        CommandId::Boundary,
        CommandId::TextToFront,
    ] {
        assert!(id.requires_work_mode(), "{id:?} must be Work-only");
    }
}
#[test]
pub(crate) fn empty_move_selection_is_refused_without_change() {
    let (mut app, mut session) = drawing_app();
    let rev = revision(&app);
    let err = execute(
        &mut app,
        &mut session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: Vec::new(),
            delta: p3(1.0, 0.0, 0.0),
        },
    )
    .unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)));
    assert_eq!(revision(&app), rev);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn erase_empty_selection_is_refused_without_change() {
    let (mut app, mut session) = drawing_app();
    let rev = revision(&app);
    let err = execute(
        &mut app,
        &mut session,
        CommandId::EraseEntities,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)));
    assert_eq!(revision(&app), rev);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn copy_empty_selection_is_refused_without_change() {
    let (mut app, mut session) = drawing_app();
    let rev = revision(&app);
    let err = execute(
        &mut app,
        &mut session,
        CommandId::CopyEntities,
        CommandPayload::Copy {
            refs: Vec::new(),
            delta: p3(1.0, 0.0, 0.0),
        },
    )
    .unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)));
    assert_eq!(revision(&app), rev);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn copy_in_viewer_mode_is_refused() {
    let (mut app, _work) = drawing_app();
    let mut session = SessionState::new(DocumentId(1), AppMode::Viewer);
    execute(
        &mut app,
        &mut session,
        CommandId::Select,
        CommandPayload::Selection(vec![ref_of(1)]),
    )
    .unwrap();
    let rev = revision(&app);
    let err = execute(
        &mut app,
        &mut session,
        CommandId::CopyEntities,
        CommandPayload::Copy {
            refs: vec![ref_of(1)],
            delta: p3(1.0, 0.0, 0.0),
        },
    )
    .unwrap_err();
    assert!(matches!(err, CadError::PermissionDenied));
    assert_eq!(revision(&app), rev);
}
#[test]
pub(crate) fn copy_untransformable_entity_is_refused_without_change() {
    // An Opaque entity cannot be translated; the whole copy must refuse
    // rather than silently dropping it.
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(ent(
        1,
        SemanticGeometry::Opaque {
            type_key: "ACAD_PROXY_ENTITY".into(),
            version: 1,
            payload: Vec::new(),
        },
        0,
    ))
    .unwrap();
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([2u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    let rev = revision(&app);
    let err = execute(
        &mut app,
        &mut session,
        CommandId::CopyEntities,
        CommandPayload::Copy {
            refs: vec![ref_of(1)],
            delta: p3(1.0, 0.0, 0.0),
        },
    )
    .unwrap_err();
    assert!(matches!(err, CadError::Unsupported(_)));
    assert_eq!(revision(&app), rev);
    assert!(!app.can_undo(&DocumentId(1)));
}
