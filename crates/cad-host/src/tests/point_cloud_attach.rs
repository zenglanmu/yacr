//! `POINTCLOUDATTACH` host contracts: the poll's **status** arms.
//!
//! The end-to-end poll (worker, resource embed, create funnel, staleness,
//! cancel) is covered by `cad-app`'s host contracts; this file pins the
//! `cad-host` half — what `HostCore` publishes for each terminal answer — via
//! `HostCore::apply_point_cloud_attach_poll`, the same function the tick calls.

use super::*;
use cad_app::host::PointCloudAttachPoll;
use cad_app::tasks::POINT_CLOUD_ATTACH_WORKER_PANICKED;

fn revision(core: &HostCore) -> cad_domain::Revision {
    core.controller
        .borrow()
        .drawing()
        .expect("a document is open")
        .revision()
}

fn catalog_key(core: &HostCore) -> Option<String> {
    match core.last_status() {
        Some(StatusMessage::Catalog { key, .. }) => Some(key),
        _ => None,
    }
}

fn error_argument(core: &HostCore) -> Option<String> {
    match core.last_status() {
        Some(StatusMessage::Catalog { key, args }) if key == "pointcloudattach.failed" => args
            .iter()
            .find(|argument| argument.key == "error")
            .map(|argument| argument.value.clone()),
        _ => None,
    }
}

#[test]
fn pointcloudattach_idle_and_running_publish_no_status() {
    let core = core();
    let status_before = core.last_status();
    core.apply_point_cloud_attach_poll(PointCloudAttachPoll::Idle)
        .expect("idle is not an error");
    core.apply_point_cloud_attach_poll(PointCloudAttachPoll::Running)
        .expect("running is not an error");
    assert_eq!(core.last_status(), status_before);
    assert!(core.point_cloud_attach_progress().is_none());
}

#[test]
fn pointcloudattach_stale_and_cancelled_are_explicit_statuses() {
    let core = core();
    let revision_before = revision(&core);
    core.apply_point_cloud_attach_poll(PointCloudAttachPoll::Stale)
        .expect("stale grades a status");
    assert_eq!(
        catalog_key(&core).as_deref(),
        Some("pointcloudattach.stale")
    );
    assert_eq!(revision(&core), revision_before);

    core.apply_point_cloud_attach_poll(PointCloudAttachPoll::Cancelled)
        .expect("cancelled grades a status");
    assert_eq!(
        catalog_key(&core).as_deref(),
        Some("pointcloudattach.cancelled")
    );
    assert_eq!(revision(&core), revision_before, "nothing was written");
}

#[test]
fn pointcloudattach_failure_keeps_its_stable_marker_and_hides_panic_payloads() {
    let core = core();
    core.apply_point_cloud_attach_poll(PointCloudAttachPoll::Failed {
        error: CadError::CorruptData("pointcloud.corrupt: las header truncated".into()),
    })
    .expect("failure grades a status");
    assert_eq!(
        catalog_key(&core).as_deref(),
        Some("pointcloudattach.failed")
    );
    assert_eq!(
        error_argument(&core).as_deref(),
        Some("pointcloud.corrupt: las header truncated")
    );

    let panic = CadError::Invariant(format!(
        "{POINT_CLOUD_ATTACH_WORKER_PANICKED}: secret-internal-text"
    ));
    core.apply_point_cloud_attach_poll(PointCloudAttachPoll::Failed { error: panic })
        .expect("panic maps to a generic sentence");
    let message = error_argument(&core).expect("failure reason");
    assert_eq!(
        message,
        "the point-cloud attach worker stopped unexpectedly; the drawing is unchanged"
    );
    assert!(!message.contains("secret-internal-text"));
}
