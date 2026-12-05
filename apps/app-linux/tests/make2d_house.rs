//! Real `house.skp` -> `MAKE2D` -> `.ymodel` acceptance.
//!
//! This test uses the actual SketchUp importer, the shared `cad-app` Make2D
//! command and the Linux carrier's real `ZipArchive` adapter. It writes the
//! accepted artifact to `target/make2d/house.make2d.ymodel`, then reads that
//! archive back and asserts the flat layers/entities survived. It is a
//! **synthetic/software acceptance** of persistence and geometry, not a GPU,
//! pixel or SketchUp-UI validation.

#![cfg(target_os = "linux")]

use std::path::PathBuf;
use std::sync::Arc;

use app_linux::ymodel_archive::ZipArchive;
use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload, Make2DInput};
use cad_db::DrawingDatabase;
use cad_domain::{SemanticGeometry, SpaceId};
use cad_platform::{ArchiveWrite, DocumentArchive};

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/skp/house.skp")
}

fn output() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/make2d/house.make2d.ymodel")
}

fn model_bounds(drawing: &DrawingDatabase) -> Option<(f64, f64)> {
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    let mut include = |z: f64| {
        if z.is_finite() {
            min = min.min(z);
            max = max.max(z);
        }
    };
    for entity in drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Model)
    {
        match &entity.geometry {
            SemanticGeometry::Body3d(body) => {
                for point in &body.display.mesh.vertices {
                    include(point.z);
                }
                for edge in &body.display.edges {
                    for point in edge {
                        include(point.z);
                    }
                }
            }
            SemanticGeometry::Mesh(mesh) => {
                for point in &mesh.vertices {
                    include(point.z);
                }
            }
            _ => {}
        }
    }
    (min.is_finite() && max.is_finite() && max > min).then_some((min, max))
}

#[test]
fn house_skp_make2d_writes_a_reopenable_ymodel() {
    let fixture = fixture();
    assert!(fixture.is_file(), "fixture missing: {}", fixture.display());
    let bytes = std::fs::read(&fixture).expect("read house.skp");
    let mut controller = HostController::with_blank_document([1600.0, 1000.0]).expect("blank");
    let opened = controller
        .open_bytes(Arc::from(bytes.into_boxed_slice()), "house.skp")
        .expect("the real SketchUp importer accepts house.skp");
    assert!(opened.entities > 0, "house.skp imports visible geometry");
    let drawing = controller
        .application
        .workspace
        .documents
        .get(&controller.document_id)
        .expect("document")
        .drawing
        .clone();
    let (min_z, max_z) = model_bounds(&drawing).expect("house model has a Z extent");
    // A low plan cut removes the roof and shows the ground-floor section.
    let cut = min_z + (max_z - min_z) * 0.35;
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Make2D,
                document: controller.document_id,
                viewport: controller.viewport_id,
                payload: CommandPayload::Make2D(Make2DInput {
                    direction: "TOP".into(),
                    cut: Some(cut),
                    hidden: true,
                }),
            },
        )
        .expect("MAKE2D starts");
    // The command starts a background job; settle it exactly like the host tick.
    let mut settled = false;
    for _ in 0..120_000 {
        match controller.poll_make2d_job() {
            cad_app::host::Make2DJobPoll::Running => {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            cad_app::host::Make2DJobPoll::Done { .. } => {
                settled = true;
                break;
            }
            other => panic!("MAKE2D did not settle: {other:?}"),
        }
    }
    assert!(settled, "MAKE2D settled within the test budget");

    let drawing = controller
        .application
        .workspace
        .documents
        .get(&controller.document_id)
        .expect("document")
        .drawing
        .clone();
    let mut visible = 0usize;
    let mut hidden = 0usize;
    let mut section = 0usize;
    for entity in drawing.entities() {
        let Some(layer) = drawing.layer(entity.layer) else {
            continue;
        };
        if !layer.name.starts_with("MAKE2D_") {
            continue;
        }
        let SemanticGeometry::Polyline { points, .. } = &entity.geometry else {
            panic!("Make2D writes flat polylines");
        };
        assert!(
            points.iter().all(|point| (point.z - cut).abs() < 1.0e-9),
            "Make2D geometry is flat on the requested section plane"
        );
        if layer.name.starts_with("MAKE2D_VISIBLE") {
            visible += 1;
        } else if layer.name.starts_with("MAKE2D_HIDDEN") {
            hidden += 1;
        } else {
            section += 1;
        }
    }
    assert!(visible > 0, "visible lines are written");
    assert!(section > 0, "the plan cut writes a section boundary");

    let snapshot = controller.snapshot_document().expect("snapshot");
    let archive = ZipArchive::new();
    let written = archive
        .write(&ArchiveWrite {
            snapshot: &snapshot,
            dirty: &cad_db::ChangeScope::default(),
            previous: None,
            document_uuid: Some("make2d-house-fixture"),
            open_revision: 0,
            saved_at: Some("2026-12-03T00:00:00Z"),
        })
        .expect("encode a real .ymodel");
    let path = output();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("artifact directory");
    }
    std::fs::write(&path, &written.bytes).expect("write artifact");
    eprintln!(
        "MAKE2D artifact: {} ({} bytes; visible={visible}, hidden={hidden}, section={section})",
        path.display(),
        written.bytes.len()
    );

    let loaded = archive.read(&written.bytes).expect("reopen the artifact");
    assert_eq!(loaded.snapshot, snapshot, "the .ymodel round-trips exactly");
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("hydrate");
    assert!(reopened
        .layers()
        .any(|layer| layer.name.starts_with("MAKE2D_VISIBLE")));
    assert_eq!(
        reopened
            .entities()
            .filter(|entity| {
                reopened
                    .layer(entity.layer)
                    .is_some_and(|layer| layer.name.starts_with("MAKE2D_"))
            })
            .count(),
        visible + hidden + section,
        "every Make2D row survives save/reopen"
    );
}
