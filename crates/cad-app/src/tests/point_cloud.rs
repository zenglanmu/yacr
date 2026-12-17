//! `POINTCLOUDATTACH` / `-POINTCLOUDATTACH`: real attach, resource embedding,
//! UCS placement, undo, refusals and the background worker's terminal states.
//!
//! The worker tests use the real file-free bytes path (`HostController::execute`
//! with a `PointCloudAttach` payload) so no filesystem or GUI is involved. The
//! typed host read lives in `cad-ui-core` and is pinned by the session tests.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_db::DrawingDatabaseBuilder;
use cad_domain::{BundledKind, LayerId, SpaceId, Transform3, WorkPlane};

use crate::host::{HostController, PointCloudAttachPoll};
use crate::point_cloud::point_cloud_format_from_path;

fn attach_payload(
    path: &str,
    bytes: &[u8],
    origin: Point3,
    scale: f64,
) -> (CommandPayload, String) {
    let format = point_cloud_format_from_path(path).expect("supported extension");
    let payload = CommandPayload::PointCloudAttach(Box::new(crate::PointCloudAttachCommand {
        path: path.to_string(),
        format,
        bytes: Arc::from(bytes),
        origin,
        scale,
    }));
    (payload, format_key(path))
}

fn format_key(path: &str) -> String {
    point_cloud_format_from_path(path)
        .expect("supported extension")
        .label()
        .to_string()
}

fn attach_command(
    controller: &HostController,
    ext: ExtendedCommandId,
    payload: CommandPayload,
) -> Command {
    Command {
        schema_version: 1,
        id: CommandId::Extended(ext),
        document: controller.document_id,
        viewport: controller.viewport_id,
        payload,
    }
}

fn settle(controller: &mut HostController) -> PointCloudAttachPoll {
    for _ in 0..10_000 {
        match controller.poll_point_cloud_attach() {
            PointCloudAttachPoll::Running => {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            other => return other,
        }
    }
    panic!("the point-cloud attach job did not settle");
}

fn point(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

#[test]
fn pointcloudattach_creates_one_entity_and_resource_with_the_active_ucs_transform() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("host");
    // A rotated, translated UCS: local +X is world +Y, local +Y is world -X.
    let plane = WorkPlane {
        origin: point(10.0, 20.0, 30.0),
        u: point(0.0, 1.0, 0.0),
        v: point(-1.0, 0.0, 0.0),
    };
    controller
        .application
        .workspace
        .viewports
        .get_mut(&controller.viewport_id)
        .expect("viewport")
        .work_plane = plane;
    let bytes = b"1 2 3\n4 5 6\n";
    let origin = point(1.0, 2.0, 3.0);
    let scale = 2.0;
    let (payload, expected_format) = attach_payload("/virtual/cloud.xyz", bytes, origin, scale);
    let command = attach_command(&controller, ExtendedCommandId::PointCloudAttach, payload);
    let outcome = controller
        .execute(command)
        .expect("POINTCLOUDATTACH starts");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|row| row.code == "pointcloudattach.started"),
        "{:?}",
        outcome.diagnostics
    );
    // The command returns first: progress is exposed and nothing is committed
    // to `cad-db` until the host poll takes the terminal result.
    let progress = controller
        .point_cloud_attach_progress()
        .expect("a running/held job exposes progress");
    assert!(
        progress.done == 0 && progress.total == 0,
        "indeterminate, never faked"
    );
    assert_eq!(
        controller.drawing().expect("drawing").entity_count(),
        0,
        "the worker must not write on the command thread"
    );

    let poll = settle(&mut controller);
    let PointCloudAttachPoll::Done {
        object,
        format,
        points,
        resource_key,
        diagnostics,
    } = poll
    else {
        panic!("attach should commit, got {poll:?}");
    };
    assert_eq!(format, expected_format);
    assert_eq!(points, 2);
    let created = diagnostics
        .iter()
        .find(|row| row.code == "pointcloudattach.created")
        .expect("created diagnostic");
    for needle in [
        "format=",
        "points=2",
        "resource_key=",
        "model space",
        "ucs_plane_origin=",
        "transform=",
    ] {
        assert!(
            created.message.contains(needle),
            "{needle}: {}",
            created.message
        );
    }
    assert!(controller.point_cloud_attach_progress().is_none());

    let drawing = controller.drawing().expect("drawing");
    let entity = drawing
        .entity(EntityId(object.0))
        .expect("the committed AcDbPointCloud");
    assert_eq!(entity.object.type_key, "AcDbPointCloud");
    assert_eq!(entity.space, SpaceId::Model);
    assert_eq!(entity.layer, controller.session.active_layer);
    let SemanticGeometry::PointCloud {
        resource,
        transform,
        bounds_min,
        bounds_max,
        point_count,
        visible,
    } = &entity.geometry
    else {
        panic!("expected SemanticGeometry::PointCloud");
    };
    assert_eq!(resource.as_deref(), Some(resource_key.as_str()));
    assert_eq!(*point_count, 2);
    assert_eq!(*bounds_min, point(1.0, 2.0, 3.0));
    assert_eq!(*bounds_max, point(4.0, 5.0, 6.0));
    assert!(*visible);
    let expected = plane
        .transform()
        .matrix_mul(&Transform3::translation(origin).matrix_mul(&Transform3::scale(scale)));
    let local = point(1.0, 0.0, 0.0);
    let actual_point = transform.apply_point(local);
    let expected_point = expected.apply_point(local);
    for (a, e) in [
        (actual_point.x, expected_point.x),
        (actual_point.y, expected_point.y),
        (actual_point.z, expected_point.z),
    ] {
        assert!(
            (a - e).abs() <= 1e-9,
            "transform {actual_point:?} != {expected_point:?}"
        );
    }
    // (local 0,0,0 -> UCS origin + (1,2,3) on the rotated plane)
    let origin_world = transform.apply_point(point(0.0, 0.0, 0.0));
    assert!((origin_world.x - 8.0).abs() <= 1e-9, "{origin_world:?}");
    assert!((origin_world.y - 21.0).abs() <= 1e-9, "{origin_world:?}");
    assert!((origin_world.z - 33.0).abs() <= 1e-9, "{origin_world:?}");
    let stored = drawing
        .resource(BundledKind::PointCloud, &resource_key)
        .expect("the content-addressed resource is embedded");
    assert_eq!(&stored[..], bytes);

    // One transaction / one undo record: UNDO removes the entity.
    let undo = Command {
        schema_version: 1,
        id: CommandId::Undo,
        document: controller.document_id,
        viewport: controller.viewport_id,
        payload: CommandPayload::None,
    };
    controller.execute(undo).expect("undo");
    let after = controller.drawing().expect("drawing");
    assert!(
        after.entity(EntityId(object.0)).is_none(),
        "undo removes the entity"
    );
    assert_eq!(after.entity_count(), 0);
}

#[test]
fn dash_pointcloudattach_shares_the_same_implementation() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("host");
    let (payload, _) = attach_payload("/virtual/cloud.xyz", b"0 0 0\n", point(0.0, 0.0, 0.0), 1.0);
    let command = attach_command(
        &controller,
        ExtendedCommandId::DashPointCloudAttach,
        payload,
    );
    controller.execute(command).expect("dash spelling starts");
    let PointCloudAttachPoll::Done { points, .. } = settle(&mut controller) else {
        panic!("dash spelling should commit");
    };
    assert_eq!(points, 1);
    assert_eq!(
        controller
            .drawing()
            .expect("drawing")
            .entities()
            .filter(|entity| entity.object.type_key == "AcDbPointCloud")
            .count(),
        1
    );
}

#[test]
fn pointcloudattach_viewer_is_refused_before_any_job_or_resource() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("host");
    controller
        .session
        .switch_mode(AppMode::Viewer)
        .expect("Viewer is legal");
    let (payload, _) = attach_payload("/virtual/cloud.xyz", b"0 0 0\n", point(0.0, 0.0, 0.0), 1.0);
    let command = attach_command(&controller, ExtendedCommandId::PointCloudAttach, payload);
    let error = controller
        .execute(command)
        .expect_err("Viewer must be refused");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert!(controller.point_cloud_attach_progress().is_none());
    let drawing = controller.drawing().expect("drawing");
    assert_eq!(drawing.entity_count(), 0);
    assert!(
        drawing.resources().next().is_none(),
        "no resource was inserted"
    );
    assert!(!controller.application.can_undo(&controller.document_id));
}

#[test]
fn pointcloudattach_unsupported_extension_is_refused_before_any_job_or_resource() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("host");
    // A hand-built payload cannot smuggle a mismatched format hint either.
    let payload = CommandPayload::PointCloudAttach(Box::new(crate::PointCloudAttachCommand {
        path: "/virtual/cloud.txt".into(),
        format: crate::point_cloud::PointCloudFormat::Xyz,
        bytes: Arc::from(&b"0 0 0\n"[..]),
        origin: point(0.0, 0.0, 0.0),
        scale: 1.0,
    }));
    let command = attach_command(&controller, ExtendedCommandId::PointCloudAttach, payload);
    let error = controller.execute(command).expect_err("bad extension");
    match error {
        CadError::InvalidInput(text) => {
            assert!(text.contains("pointcloudattach.format"), "{text}");
        }
        other => panic!("expected pointcloudattach.format, got {other:?}"),
    }
    assert!(controller.point_cloud_attach_progress().is_none());
    let drawing = controller.drawing().expect("drawing");
    assert_eq!(drawing.entity_count(), 0);
    assert!(drawing.resources().next().is_none());
}

#[test]
fn pointcloudattach_corrupt_bytes_surface_the_stable_pointcloud_marker() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("host");
    let (payload, _) = attach_payload(
        "/virtual/broken.las",
        b"LASF\x00\x00",
        point(0.0, 0.0, 0.0),
        1.0,
    );
    let command = attach_command(&controller, ExtendedCommandId::PointCloudAttach, payload);
    controller
        .execute(command)
        .expect("the decode starts in the background");
    let poll = settle(&mut controller);
    let PointCloudAttachPoll::Failed { error } = poll else {
        panic!("corrupt bytes must fail, got {poll:?}");
    };
    let text = match &error {
        CadError::CorruptData(message) | CadError::InvalidInput(message) => message.clone(),
        CadError::Unsupported(message) => message.clone(),
        other => format!("{other:?}"),
    };
    assert!(text.starts_with("pointcloud.corrupt:"), "{text}");
    let drawing = controller.drawing().expect("drawing");
    assert_eq!(drawing.entity_count(), 0);
    assert!(
        drawing.resources().next().is_none(),
        "a failed decode embeds nothing"
    );
    assert!(!controller.application.can_undo(&controller.document_id));
    assert!(controller.point_cloud_attach_progress().is_none());
}

#[test]
fn pointcloudattach_drawing_change_while_decoding_discards_as_stale() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("host");
    let (payload, _) = attach_payload(
        "/virtual/cloud.xyz",
        b"0 0 0\n1 1 1\n",
        point(0.0, 0.0, 0.0),
        1.0,
    );
    let command = attach_command(&controller, ExtendedCommandId::PointCloudAttach, payload);
    controller.execute(command).expect("starts");
    // A real edit while the worker runs changes the drawing's scene identity.
    let edit = Command {
        schema_version: 1,
        id: CommandId::CreatePoint,
        document: controller.document_id,
        viewport: controller.viewport_id,
        payload: CommandPayload::Points(vec![point(0.0, 0.0, 0.0)]),
    };
    controller.execute(edit).expect("the point edit commits");
    let poll = settle(&mut controller);
    assert!(
        matches!(poll, PointCloudAttachPoll::Stale),
        "a changed drawing must discard the result, got {poll:?}"
    );
    let drawing = controller.drawing().expect("drawing");
    assert_eq!(
        drawing.entity_count(),
        1,
        "only the concurrent point exists"
    );
    assert!(
        drawing.resources().next().is_none(),
        "a stale result must not insert an orphan resource"
    );
    assert!(
        drawing
            .entities()
            .all(|entity| entity.object.type_key != "AcDbPointCloud"),
        "no point-cloud entity was created"
    );
    assert!(controller.point_cloud_attach_progress().is_none());
}

#[test]
fn pointcloudattach_cancelling_a_running_decode_writes_nothing() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("host");
    let (payload, _) = attach_payload(
        "/virtual/cloud.xyz",
        b"0 0 0\n1 1 1\n",
        point(0.0, 0.0, 0.0),
        1.0,
    );
    let command = attach_command(&controller, ExtendedCommandId::PointCloudAttach, payload);
    controller.execute(command).expect("starts");
    controller.cancel_point_cloud_attach();
    let poll = settle(&mut controller);
    assert!(
        matches!(poll, PointCloudAttachPoll::Cancelled),
        "cancel must be reported as Cancelled, got {poll:?}"
    );
    let drawing = controller.drawing().expect("drawing");
    assert_eq!(drawing.entity_count(), 0);
    assert!(drawing.resources().next().is_none());
    assert!(controller.point_cloud_attach_progress().is_none());
}
