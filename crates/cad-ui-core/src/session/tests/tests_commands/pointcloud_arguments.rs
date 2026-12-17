//! Typed `POINTCLOUDATTACH` / `-POINTCLOUDATTACH` grammar, selector admission,
//! the session host read and the pre-read refusal order.
//!
//! The grammar is pure, so it is pinned without a host. The session tests use an
//! in-memory `HostResources` strategy (no real filesystem) to prove: the read
//! happens exactly once for a valid line; a bad extension/argument/Viewer/
//! dom-canvas/no-document refusal happens **before** any host read; a host
//! failure maps to `pointcloudattach.read_failed` / `unsupported-runtime`; and
//! the command returns first with live progress while the host tick creates the
//! entity and resource.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;

use std::path::Path;

use cad_app::{AppMode, CommandId, ExtendedCommandId};
use cad_host::HostResources;
use cad_platform::NamedFileError;

use crate::session::commands::{
    invalid_pointcloudattach_argument_reason, parse_pointcloudattach_argument,
    pointcloudattach_format_reason, PointCloudAttachArguments, ARGUMENT_SELECTORS,
    DASH_POINTCLOUDATTACH_SELECTOR, POINTCLOUDATTACH_SELECTOR,
};
use cad_domain::{BundledKind, Point3, SemanticGeometry};

struct MemoryResources {
    path: String,
    bytes: Arc<[u8]>,
    reads: Rc<Cell<usize>>,
}

impl HostResources for MemoryResources {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn read_named_file(&self, path: &Path) -> Result<Arc<[u8]>, NamedFileError> {
        self.reads.set(self.reads.get() + 1);
        if path.to_string_lossy() == self.path {
            Ok(Arc::clone(&self.bytes))
        } else {
            Err(NamedFileError::Missing(format!(
                "no such file: {}",
                path.display()
            )))
        }
    }
}

fn memory_session(path: &str, bytes: &[u8], reads: Rc<Cell<usize>>) -> CadSession {
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.resources = Rc::new(MemoryResources {
        path: path.to_string(),
        bytes: Arc::from(bytes),
        reads,
    });
    session_with_platform(host_platform)
}

fn plain_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

fn revision(session: &CadSession) -> cad_domain::Revision {
    session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("a drawing")
        .revision()
}

#[test]
fn pointcloudattach_grammar_admits_one_four_or_five_tokens_only() {
    assert_eq!(
        parse_pointcloudattach_argument("/tmp/cloud.xyz"),
        Some(PointCloudAttachArguments {
            path: "/tmp/cloud.xyz".into(),
            origin: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            scale: 1.0,
        })
    );
    assert_eq!(
        parse_pointcloudattach_argument("cloud.las 1 -2.5 3"),
        Some(PointCloudAttachArguments {
            path: "cloud.las".into(),
            origin: Point3 {
                x: 1.0,
                y: -2.5,
                z: 3.0,
            },
            scale: 1.0,
        })
    );
    assert_eq!(
        parse_pointcloudattach_argument("cloud.ply -1 +2 0 2.5"),
        Some(PointCloudAttachArguments {
            path: "cloud.ply".into(),
            origin: Point3 {
                x: -1.0,
                y: 2.0,
                z: 0.0,
            },
            scale: 2.5,
        })
    );
    for refused in [
        "",
        "cloud.xyz 1",
        "cloud.xyz 1 2",
        "cloud.xyz 1 2 3 4 5",
        "cloud.xyz abc 0 0",
        "cloud.xyz 0 0 0 0",
        "cloud.xyz 0 0 0 -2",
        "cloud.xyz 0 0 0 NaN",
        "cloud.xyz 0 0 0 inf",
    ] {
        assert_eq!(
            parse_pointcloudattach_argument(refused),
            None,
            "{refused:?} must be outside the grammar"
        );
    }
    assert!(
        invalid_pointcloudattach_argument_reason("POINTCLOUDATTACH cloud.xyz 1")
            .starts_with("pointcloudattach.argument:")
    );
    assert!(pointcloudattach_format_reason("cloud.txt").starts_with("pointcloudattach.format:"));
}

#[test]
fn both_selectors_are_admitted_argument_forms_of_the_work_only_extended_command() {
    for (selector, variant) in [
        ("POINTCLOUDATTACH", ExtendedCommandId::PointCloudAttach),
        ("-POINTCLOUDATTACH", ExtendedCommandId::DashPointCloudAttach),
    ] {
        assert!(ARGUMENT_SELECTORS.contains(&selector), "{selector}");
        assert_eq!(
            normalize_command(selector),
            Some(CommandId::Extended(variant)),
            "{selector}"
        );
        assert_eq!(canonical_command_name(selector), Some(selector));
        assert!(
            variant.requires_work_mode(),
            "{selector} writes the drawing"
        );
        assert!(ExtendedCommandId::ALL.contains(&variant));
    }
    assert_eq!(
        typed_command_argument("pointcloudattach cloud.xyz 1 2 3 2"),
        Some(("POINTCLOUDATTACH", "cloud.xyz 1 2 3 2"))
    );
    assert_eq!(
        typed_command_argument("-pointcloudattach cloud.xyz"),
        Some(("-POINTCLOUDATTACH", "cloud.xyz"))
    );
}

#[test]
fn typed_pointcloudattach_reads_once_starts_a_job_and_the_tick_commits() {
    let reads = Rc::new(Cell::new(0));
    let bytes = b"1 2 3\n4 5 6\n";
    let session = memory_session("/virtual/cloud.xyz", bytes, Rc::clone(&reads));
    let before = session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("demo drawing")
        .entities()
        .filter(|entity| entity.object.type_key == "AcDbPointCloud")
        .count();

    session
        .command("POINTCLOUDATTACH /virtual/cloud.xyz 1 -2 3 2")
        .expect("the typed line starts the background attach");
    assert_eq!(reads.get(), 1, "the session read the path exactly once");
    // The command returned before the worker committed its result.
    assert!(
        session
            .core
            .controller
            .borrow()
            .drawing()
            .expect("drawing")
            .entities()
            .filter(|entity| entity.object.type_key == "AcDbPointCloud")
            .count()
            == before,
        "nothing is committed on the command thread"
    );
    let status = session.snapshot(None, None, 0);
    let progress = status
        .point_cloud_attach_progress
        .expect("live progress is exposed");
    assert!(
        progress.phase == "decode" || progress.phase == "finalize",
        "{}",
        progress.phase
    );
    assert_eq!(
        (progress.done, progress.total),
        (0, 0),
        "indeterminate, honest"
    );

    // The host owner tick polls and settles the job.
    for _ in 0..10_000 {
        session.tick().expect("owner tick");
        if session
            .snapshot(None, None, 0)
            .point_cloud_attach_progress
            .is_none()
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert!(
        session
            .snapshot(None, None, 0)
            .point_cloud_attach_progress
            .is_none(),
        "the terminal poll removes the progress block"
    );
    let controller = session.core.controller.borrow();
    let drawing = controller.drawing().expect("drawing");
    let clouds: Vec<_> = drawing
        .entities()
        .filter(|entity| entity.object.type_key == "AcDbPointCloud")
        .collect();
    assert_eq!(clouds.len(), before + 1, "exactly one new AcDbPointCloud");
    let cloud = clouds
        .iter()
        .find(|entity| matches!(&entity.geometry, SemanticGeometry::PointCloud { .. }))
        .expect("the attached point cloud");
    let SemanticGeometry::PointCloud {
        resource: Some(key),
        transform,
        point_count,
        ..
    } = &cloud.geometry
    else {
        panic!("point-cloud fields");
    };
    assert_eq!(*point_count, 2);
    let origin_world = transform.apply_point(Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    });
    for (actual, expected) in [
        (origin_world.x, 1.0),
        (origin_world.y, -2.0),
        (origin_world.z, 3.0),
    ] {
        assert!((actual - expected).abs() <= 1e-9, "{origin_world:?}");
    }
    let stored = drawing
        .resource(BundledKind::PointCloud, key)
        .expect("the embedded resource");
    assert_eq!(&stored[..], bytes);
}

#[test]
fn pointcloudattach_refusals_happen_before_any_host_read() {
    // 1. Malformed grammar.
    let reads = Rc::new(Cell::new(0));
    let session = memory_session("/virtual/cloud.xyz", b"0 0 0\n", Rc::clone(&reads));
    let before = revision(&session);
    let error = session
        .command("POINTCLOUDATTACH /virtual/cloud.xyz 1 2")
        .expect_err("three coordinate tokens are required");
    assert!(error.contains("pointcloudattach.argument:"), "{error}");
    assert_eq!(reads.get(), 0);
    assert_eq!(revision(&session), before);

    // 2. Unsupported extension: refused before the host read.
    let error = session
        .command("POINTCLOUDATTACH /virtual/cloud.txt")
        .expect_err("unsupported extension");
    assert!(error.contains("pointcloudattach.format:"), "{error}");
    assert_eq!(reads.get(), 0);
    assert_eq!(revision(&session), before);
    assert!(session
        .snapshot(None, None, 0)
        .point_cloud_attach_progress
        .is_none());

    // 3. Viewer refusal before the host read.
    session
        .core
        .controller
        .borrow_mut()
        .session
        .switch_mode(AppMode::Viewer)
        .expect("Viewer");
    let error = session
        .command("POINTCLOUDATTACH /virtual/cloud.xyz")
        .expect_err("Viewer must be refused");
    assert!(error.contains("PermissionDenied"), "{error}");
    assert_eq!(reads.get(), 0);
    assert_eq!(revision(&session), before);
    session
        .core
        .controller
        .borrow_mut()
        .session
        .switch_mode(AppMode::Work)
        .expect("Work");

    // 4. dom-canvas carrier refusal by name.
    session.set_surface_mode(crate::session::HostSurfaceMode::DomCanvas);
    let error = session
        .command("POINTCLOUDATTACH /virtual/cloud.xyz")
        .expect_err("dom-canvas has no attach path");
    assert!(
        error.contains("unsupported-runtime: pointcloudattach"),
        "{error}"
    );
    assert_eq!(reads.get(), 0);
    assert_eq!(revision(&session), before);

    // 5. No document: refused before the host read and before any resource insert.
    session.set_surface_mode(crate::session::HostSurfaceMode::NativeBelow);
    session
        .core
        .controller
        .borrow_mut()
        .close_document()
        .expect("close");
    let error = session
        .command("POINTCLOUDATTACH /virtual/cloud.xyz")
        .expect_err("no document");
    assert!(error.contains("pointcloudattach.no_document"), "{error}");
    assert_eq!(reads.get(), 0);
}

#[test]
fn a_missing_file_and_a_hostless_bridge_keep_their_stable_markers() {
    // The in-memory strategy has a file bridge but the path is missing.
    let reads = Rc::new(Cell::new(0));
    let session = memory_session("/virtual/other.xyz", b"0 0 0\n", Rc::clone(&reads));
    let before = revision(&session);
    let error = session
        .command("POINTCLOUDATTACH /virtual/cloud.xyz")
        .expect_err("missing file");
    assert!(error.contains("pointcloudattach.read_failed:"), "{error}");
    assert_eq!(reads.get(), 1);
    assert_eq!(revision(&session), before);

    // The default fake resources implement no named-file bridge (`Unavailable`).
    let session = plain_session();
    let error = session
        .command("-POINTCLOUDATTACH /virtual/cloud.xyz")
        .expect_err("no filesystem");
    assert!(
        error.contains("unsupported-runtime: pointcloudattach"),
        "{error}"
    );
    assert!(session
        .snapshot(None, None, 0)
        .error
        .unwrap()
        .contains("unsupported-runtime"));
}
