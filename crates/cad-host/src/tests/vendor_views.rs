//! The plan and world-space spatial vendor snapshots selected by the host's
//! current projection mode (2D = plan, 3D = spatial with plan fallback).
use super::*;

use cad_app::vendor::VendorRepresentationStore;
use std::sync::Arc;

fn store(revision: u64) -> Arc<VendorRepresentationStore> {
    Arc::new(VendorRepresentationStore::empty(revision))
}

fn selected(core: &HostCore) -> Option<Arc<VendorRepresentationStore>> {
    core.controller
        .borrow()
        .application
        .vendor_representations
        .clone()
}

/// The active viewport's camera and projection mode.
fn active_view(core: &HostCore) -> (cad_app::Camera, cad_app::ProjectionKind) {
    let controller = core.controller.borrow();
    let viewport = controller
        .application
        .workspace
        .viewports
        .get(&controller.viewport_id)
        .expect("active viewport");
    (viewport.camera, viewport.view_mode.kind())
}

#[test]
fn vendor_snapshot_switches_between_plan_and_spatial_with_view_mode() {
    let core = core();
    let plan = store(7);
    let spatial = store(7 | (1u64 << 63));

    core.set_vendor_view_representations(Some(plan.clone()), Some(spatial.clone()));
    assert!(
        Arc::ptr_eq(&selected(&core).unwrap(), &plan),
        "2D starts on plan"
    );

    core.command(
        CommandId::PositionCamera,
        CommandPayload::PositionCamera {
            eye: Point3 {
                x: 10.0,
                y: -10.0,
                z: 10.0,
            },
            target: p(0.0, 0.0),
        },
    )
    .expect("CAMERA enters the 3D view");
    core.sync_render_with_edit(None).expect("render sync");
    assert!(
        Arc::ptr_eq(&selected(&core).unwrap(), &spatial),
        "3D uses the world-space spatial snapshot"
    );

    // A pass without a spatial snapshot keeps the plan geometry in 3D instead of
    // blanking the vendor entities.
    core.set_vendor_representations(Some(plan.clone()));
    assert!(
        Arc::ptr_eq(&selected(&core).unwrap(), &plan),
        "plan fallback"
    );

    core.set_vendor_view_representations(Some(plan.clone()), Some(spatial.clone()));
    assert!(Arc::ptr_eq(&selected(&core).unwrap(), &spatial));

    core.set_vendor_representations(None);
    assert!(selected(&core).is_none(), "clear removes both snapshots");
}

/// The user-visible 2D/3D toggle (`SWITCH2D3D`) must both (a) tilt the camera
/// to an oblique 3D observation (a straight-down 3D view makes every vertical
/// edge project to zero length, so a real 3D model and the vendor `spatial`
/// snapshot look exactly like the flat plan) and (b) swap the published vendor
/// snapshot from plan to spatial on the application **and** the render session,
/// advancing the render input. Switching back restores the saved 2D camera
/// bit-for-bit and the plan snapshot.
#[test]
fn switch_2d3d_tilts_the_observation_and_publishes_spatial_to_the_render_session() {
    let core = core();
    let plan = store(7);
    let spatial = store(7 | (1u64 << 63));
    core.set_vendor_view_representations(Some(plan.clone()), Some(spatial.clone()));
    let (camera_2d, mode_2d) = active_view(&core);
    assert_eq!(mode_2d, cad_app::ProjectionKind::TwoD);
    assert!(
        Arc::ptr_eq(&selected(&core).unwrap(), &plan),
        "2D uses plan"
    );
    assert_eq!(core.render.vendor_revision(), Some(plan.revision()));

    core.command(CommandId::Switch2d3d, CommandPayload::None)
        .expect("SWITCH2D3D enters the 3D observation");
    let (camera_3d, mode_3d) = active_view(&core);
    assert_eq!(mode_3d, cad_app::ProjectionKind::ThreeD);
    assert!(
        !camera_3d.projection.is_orthographic(),
        "the 3D observation is perspective"
    );
    let (dx, dy, dz) = (
        camera_3d.eye.x - camera_3d.target.x,
        camera_3d.eye.y - camera_3d.target.y,
        camera_3d.eye.z - camera_3d.target.z,
    );
    assert!(
        dx.abs() > 1e-9 && dy.abs() > 1e-9 && dz.abs() > 1e-9,
        "the 3D observation is oblique, not the plan's straight-down direction: \
         offset=({dx}, {dy}, {dz})"
    );
    assert!(
        Arc::ptr_eq(&selected(&core).unwrap(), &spatial),
        "3D uses the world-space spatial snapshot"
    );
    assert_eq!(
        core.render.vendor_revision(),
        Some(spatial.revision()),
        "the render session receives the selected spatial snapshot (not only the application copy)"
    );

    core.sync_render_with_edit(None).expect("render sync");
    assert_eq!(
        core.render.vendor_revision(),
        Some(spatial.revision()),
        "the post-command render sync keeps the spatial snapshot"
    );

    core.command(CommandId::Switch2d3d, CommandPayload::None)
        .expect("SWITCH2D3D returns to 2D");
    let (camera_back, mode_back) = active_view(&core);
    assert_eq!(mode_back, cad_app::ProjectionKind::TwoD);
    assert_eq!(
        camera_back, camera_2d,
        "saved 2D camera restored bit-for-bit"
    );
    assert!(
        Arc::ptr_eq(&selected(&core).unwrap(), &plan),
        "2D uses plan again"
    );
    assert_eq!(core.render.vendor_revision(), Some(plan.revision()));
}
