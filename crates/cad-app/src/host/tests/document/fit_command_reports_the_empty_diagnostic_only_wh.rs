#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn fit_command_reports_the_empty_diagnostic_only_when_nothing_is_framed() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let fit = |controller: &mut HostController| {
        controller
            .execute(Command {
                schema_version: 1,
                id: crate::CommandId::FitDrawing,
                document: controller.document_id,
                viewport: controller.viewport_id,
                payload: crate::CommandPayload::None,
            })
            .unwrap()
    };
    // Populated demo: a real fit, no empty diagnostic.
    assert!(fit(&mut controller).diagnostics.is_empty());

    controller.new_blank_document().unwrap();
    let outcome = fit(&mut controller);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "fit.empty");
    // The host status mirrors the code for the presentation layer.
    assert_eq!(controller.status(), "fit.empty");
}
#[test]
pub(crate) fn new_blank_document_resets_the_viewport_camera_to_the_default() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    // Frame the demo, then move the camera so the reset is observable.
    controller.fit().unwrap();
    controller
        .application
        .workspace
        .viewports
        .get_mut(&controller.viewport_id)
        .unwrap()
        .camera
        .projection = crate::Projection::Orthographic { scale: 250.0 };

    controller.new_blank_document().unwrap();

    let camera = controller
        .application
        .workspace
        .viewports
        .get(&controller.viewport_id)
        .unwrap()
        .camera;
    assert_eq!(
        camera.target,
        p(0.0, 0.0),
        "New anchors the camera at origin"
    );
    assert_eq!(
        camera.projection,
        crate::Projection::Orthographic {
            scale: crate::camera::DEFAULT_ORTHO_SCALE
        },
        "New uses the readable fresh-document default scale, not the old framing \
         or the near-degenerate minimum"
    );
}
#[test]
pub(crate) fn new_blank_document_supersedes_a_pending_open() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let garbage: Arc<[u8]> = Arc::from(vec![0u8, 1, 2, 3].into_boxed_slice());
    controller.begin_async_open(garbage, "pending.dwg");
    assert!(controller.pending_open_label.is_some());
    assert!(controller.async_open.is_some());
    assert!(controller.import_manager.is_running());

    controller.new_blank_document().unwrap();

    assert!(controller.pending_open_label.is_none());
    assert!(controller.pending_open_guard.is_none());
    assert!(controller.async_open.is_none());
    assert!(
        !controller.import_manager.is_running(),
        "New must release the superseded open job"
    );
}
#[test]
pub(crate) fn application_refuses_new_drawing_as_host_owned() {
    let mut app = Application::new();
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    let result = app.execute(
        &mut session,
        Command {
            schema_version: 1,
            id: crate::CommandId::NewDrawing,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: crate::CommandPayload::None,
        },
    );
    assert!(matches!(result, Err(CadError::Unsupported(_))));
}
#[test]
pub(crate) fn application_refuses_close_drawing_as_host_owned() {
    let mut app = Application::new();
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    let result = app.execute(
        &mut session,
        Command {
            schema_version: 1,
            id: crate::CommandId::CloseDrawing,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: crate::CommandPayload::None,
        },
    );
    match result {
        Err(CadError::Unsupported(reason)) => assert!(reason.contains("close drawing"), "{reason}"),
        other => panic!("CLOSE must be host-owned, got {other:?}"),
    }
}
#[test]
pub(crate) fn close_document_removes_the_document_and_derived_state() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.create_line(p(0.0, 0.0), p(100.0, 0.0)).unwrap();
    let entity = controller.drawing().unwrap().model_space()[0].to_owned();
    let document = controller.document_id;
    controller
        .session
        .selection
        .replace([crate::selection::model_ref(document, entity.id)]);
    assert!(!controller.session.selection.is_empty());
    assert!(controller.application.can_undo(&controller.document_id));

    controller.close_document().unwrap();

    // The authoritative document is gone; the status label is `None` because
    // `drawing()` is `None`.
    assert!(controller.drawing().is_none());
    assert_eq!(controller.document_name_hint, "untitled");
    // Selection, history, query and the active tool are rebuilt for the
    // no-document state.
    assert!(controller.session.selection.is_empty());
    assert!(!controller.application.can_undo(&controller.document_id));
    assert!(controller.application.query.last_revision().is_none());
    assert!(matches!(controller.session.tool, crate::ToolState::Idle));
    assert!(controller.last_import_report.is_none());
    // The viewport slot survives so the next New/Open reuses it.
    assert!(controller
        .application
        .workspace
        .viewports
        .contains_key(&controller.viewport_id));

    // A second close refuses explicitly: never an empty success.
    let error = controller.close_document().unwrap_err();
    match error {
        CadError::InvalidInput(reason) => assert_eq!(reason, "document not open"),
        other => panic!("expected an explicit InvalidInput, got {other:?}"),
    }
}
