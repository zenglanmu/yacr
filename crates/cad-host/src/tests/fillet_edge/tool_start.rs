#![allow(unused_imports, unused_macros)]
use super::*;

/// No selected body: the shared target resolver refuses at tool start with a
/// `filletedge.*` code, before the session owns the pointer. A modeler exists so
/// the selection rule is the one being exercised.
#[test]
pub(crate) fn fillet_edge_start_without_a_selection_refuses_by_name_and_arms_no_capture() {
    let core = core();
    install_bodies(&core, vec![box_body(BODY_A, 0.0)]);
    inject_fake_modeler(&core);
    assert!(
        core.controller.borrow().session.selection.refs().is_empty(),
        "the fixture starts with nothing selected"
    );

    let error = EngineClient::dispatch(
        &core,
        EngineRequest::Interaction(InteractionRequest::BeginDraw(DrawToolKind::FilletEdge)),
    )
    .expect_err("FILLETEDGE needs exactly one selected body");
    match error {
        RequestError::Execution(CadError::InvalidInput(text)) => {
            assert!(text.starts_with("filletedge.selection_required:"), "{text}");
        }
        other => panic!("expected the named selection refusal, got {other:?}"),
    }
    assert_eq!(
        core.controller.borrow().session.draw_kind(),
        None,
        "a refused start arms no capture"
    );
    assert!(
        matches!(
            core.controller.borrow().session.tool,
            cad_app::ToolState::Idle
        ),
        "a refused start leaves the session idle"
    );
}

/// `FILLETEDGE` is Work-only, so a Viewer session is refused with the same
/// `PermissionDenied` a typed command gets — before the selection is inspected.
#[test]
pub(crate) fn a_viewer_fillet_edge_tool_start_is_refused_with_permission_denied() {
    let core = core();
    install_bodies(&core, vec![box_body(BODY_A, 0.0)]);
    // A modeler exists and the selection **is** a valid exact solid, so the only
    // possible refusal is the Work-only authorization.
    inject_fake_modeler(&core);
    select_body(&core, BODY_A, None);
    core.controller
        .borrow_mut()
        .session
        .switch_mode(AppMode::Viewer)
        .expect("Viewer is legal");

    let error = EngineClient::dispatch(
        &core,
        EngineRequest::Interaction(InteractionRequest::BeginDraw(DrawToolKind::FilletEdge)),
    )
    .expect_err("a Viewer cannot round an edge");
    match error {
        RequestError::Execution(CadError::PermissionDenied) => {}
        other => panic!("expected PermissionDenied, got {other:?}"),
    }
    assert_eq!(core.controller.borrow().session.draw_kind(), None);

    // The authorization comes **first**: a changed (here nonexistent) selection
    // cannot turn the refusal into a `filletedge.*` selection code.
    select_body(&core, BODY_B, None);
    let error = EngineClient::dispatch(
        &core,
        EngineRequest::Interaction(InteractionRequest::BeginDraw(DrawToolKind::FilletEdge)),
    )
    .expect_err("still permission, not the selection code");
    match error {
        RequestError::Execution(CadError::PermissionDenied) => {}
        other => panic!("expected PermissionDenied before the selection check, got {other:?}"),
    }
    assert_eq!(core.controller.borrow().session.draw_kind(), None);
}

/// A carrier with no solid modeler refuses by name at tool start, even with a
/// valid selected exact body, and arms nothing.
#[test]
pub(crate) fn a_carrier_without_a_modeler_refuses_with_unsupported_runtime_solid_modeler() {
    let core = core();
    install_bodies(&core, vec![box_body(BODY_A, 0.0)]);
    select_body(&core, BODY_A, None);

    let error = EngineClient::dispatch(
        &core,
        EngineRequest::Interaction(InteractionRequest::BeginDraw(DrawToolKind::FilletEdge)),
    )
    .expect_err("no modeler on this carrier");
    match error {
        RequestError::Execution(CadError::Unsupported(reason)) => {
            assert_eq!(reason, "unsupported-runtime: solid-modeler");
        }
        other => panic!("expected the named modeler refusal, got {other:?}"),
    }
    assert_eq!(
        core.controller.borrow().session.draw_kind(),
        None,
        "a refused start arms no capture"
    );
}
