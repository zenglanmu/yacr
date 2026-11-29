#![allow(unused_imports, unused_macros)]
use super::*;

/// A world point on the demo document's circle rim.
///
/// A circle is pickable on its circumference only (ADR-0012 §8), so the rim is
/// the only honest target for a click on it.
pub(crate) fn demo_circle_rim(core: &HostCore) -> Point3 {
    let drawing = core
        .controller
        .borrow()
        .drawing()
        .expect("the demo document");
    let (center, radius) = drawing
        .model_space()
        .iter()
        .find_map(|entity| match &entity.geometry {
            cad_domain::SemanticGeometry::Circle { center, radius, .. } => Some((*center, *radius)),
            _ => None,
        })
        .expect("the demo document has a circle");
    Point3 {
        x: center.x + radius,
        y: center.y,
        z: center.z,
    }
}
/// The layer of the demo document's circle, for a temporary-hide test.
pub(crate) fn demo_circle_layer(core: &HostCore) -> cad_domain::LayerId {
    let drawing = core
        .controller
        .borrow()
        .drawing()
        .expect("the demo document");
    drawing
        .model_space()
        .iter()
        .find(|entity| {
            matches!(
                &entity.geometry,
                cad_domain::SemanticGeometry::Circle { .. }
            )
        })
        .map(|entity| entity.layer)
        .expect("the demo document has a circle")
}
/// The reference `pick_at_screen` reports at a pixel, computed exactly the way
/// `select_at_mode` computes it: with the host's configured tolerance policy.
pub(crate) fn picked_ref_at(core: &HostCore, pixel: [f64; 2]) -> cad_domain::SelectionRef {
    let policy = core.tolerance_policy();
    let c = core.controller.borrow();
    let drawing = c.drawing().expect("the demo document");
    let viewport = &c.application.workspace.viewports[&c.viewport_id];
    cad_app::picking::pick_at_screen(
        &drawing,
        c.document_id,
        &viewport.camera,
        pixel,
        viewport.logical_size,
        &policy,
        cad_app::BackFacePolicy::Cull,
    )
    .expect("the pixel produces a pick")
    .hit
    .expect("the demo circle rim is pickable")
    .source
}
/// The active viewport's camera, for "a click must not navigate" assertions.
pub(crate) fn active_camera(core: &HostCore) -> cad_app::Camera {
    let c = core.controller.borrow();
    c.application.workspace.viewports[&c.viewport_id].camera
}
/// Whether `pick_at_screen` reports no hit at a pixel, using the host's
/// configured tolerance policy (the same one `select_at_mode` uses).
pub(crate) fn picks_nothing(core: &HostCore, pixel: [f64; 2]) -> bool {
    let policy = core.tolerance_policy();
    let c = core.controller.borrow();
    let drawing = c.drawing().expect("the demo document");
    let viewport = &c.application.workspace.viewports[&c.viewport_id];
    cad_app::picking::pick_at_screen(
        &drawing,
        c.document_id,
        &viewport.camera,
        pixel,
        viewport.logical_size,
        &policy,
        cad_app::BackFacePolicy::Cull,
    )
    .expect("the pixel produces a pick")
    .hit
    .is_none()
}
/// A pointer request with an explicit button.
pub(crate) fn pointer_with_button(
    id: u64,
    phase: cad_app::interaction::PointerPhase,
    position: [f64; 2],
    metrics_revision: u64,
    button: PointerButton,
) -> InteractionRequest {
    InteractionRequest::Pointer {
        id: PointerId(id),
        kind: cad_app::interaction::PointerKind::Mouse,
        phase,
        button: Some(button),
        position: PointInput::CanvasLocal {
            logical_position: position,
            metrics_revision,
        },
        modifiers: cad_app::interaction::Modifiers::default(),
    }
}
/// The click sequence the session emits: the press and release of a click, then
/// the typed `SelectAt` replace-selection for the release position.
pub(crate) fn click_select_at(core: &HostCore, pixel: [f64; 2]) -> cad_domain::SelectionRef {
    let revision = core.request_context().metrics_revision.unwrap();
    dispatch_pointer(
        core,
        mouse(1, cad_app::interaction::PointerPhase::Down, pixel, revision),
    );
    dispatch_pointer(
        core,
        mouse(1, cad_app::interaction::PointerPhase::Up, pixel, revision),
    );
    dispatch_pointer(
        core,
        InteractionRequest::SelectAt {
            point: PointInput::CanvasLocal {
                logical_position: pixel,
                metrics_revision: revision,
            },
            mode: SelectionMode::Replace,
        },
    );
    let selected = core.controller.borrow().session.selection.refs().to_vec();
    assert_eq!(selected.len(), 1, "a click selects exactly one object");
    selected[0].clone()
}
/// The typed `MoveCursor` the session emits for an idle pointer move: the
/// canvas-local hover probe, tagged with the host's current metrics revision.
pub(crate) fn hover_cursor(core: &HostCore, pixel: [f64; 2]) -> InteractionRequest {
    InteractionRequest::MoveCursor(PointInput::CanvasLocal {
        logical_position: pixel,
        metrics_revision: core.request_context().metrics_revision.unwrap(),
    })
}
/// The hovered refs that reached the producer contract (`OverlayInputs`).
pub(crate) fn hovered_refs(core: &HostCore) -> Vec<cad_domain::SelectionRef> {
    core.render.overlays().hovered.refs().to_vec()
}
/// The real database identity of the current document: pointer, revision and
/// entity count. Hover must leave it bit-for-bit untouched.
pub(crate) fn document_identity(core: &HostCore) -> (usize, cad_domain::Revision, usize) {
    let c = core.controller.borrow();
    let drawing = c.drawing().expect("the demo document");
    (
        Arc::as_ptr(&drawing) as usize,
        drawing.revision(),
        drawing.entity_count(),
    )
}
