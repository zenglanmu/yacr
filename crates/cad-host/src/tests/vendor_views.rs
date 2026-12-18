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
