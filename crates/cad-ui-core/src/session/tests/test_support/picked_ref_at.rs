#![allow(unused_imports, unused_macros)]
use super::*;

/// The ref the click-selection pick path reports at a pixel in this session.
pub(crate) fn picked_ref_at(session: &CadSession, pixel: [f64; 2]) -> cad_domain::SelectionRef {
    let c = session.core.controller.borrow();
    let drawing = c.drawing().expect("the demo document");
    let viewport = &c.application.workspace.viewports[&c.viewport_id];
    cad_app::picking::pick_at_screen(
        &drawing,
        c.document_id,
        &viewport.camera,
        pixel,
        viewport.logical_size,
        &cad_domain::TolerancePolicy::default(),
        cad_app::BackFacePolicy::Cull,
    )
    .expect("the pixel produces a pick")
    .hit
    .expect("the pixel is pickable")
    .source
}
/// Whether the pick path reports no hit at a pixel in this session.
pub(crate) fn picks_nothing(session: &CadSession, pixel: [f64; 2]) -> bool {
    let c = session.core.controller.borrow();
    let drawing = c.drawing().expect("the demo document");
    let viewport = &c.application.workspace.viewports[&c.viewport_id];
    cad_app::picking::pick_at_screen(
        &drawing,
        c.document_id,
        &viewport.camera,
        pixel,
        viewport.logical_size,
        &cad_domain::TolerancePolicy::default(),
        cad_app::BackFacePolicy::Cull,
    )
    .expect("the pixel produces a pick")
    .hit
    .is_none()
}
/// The hovered refs that reached the producer contract (`OverlayInputs`).
pub(crate) fn hovered_refs(session: &CadSession) -> Vec<cad_domain::SelectionRef> {
    session.core.render.overlays().hovered.refs().to_vec()
}
