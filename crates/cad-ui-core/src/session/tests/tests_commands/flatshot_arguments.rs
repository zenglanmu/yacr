//! `FLATSHOT REPLACE` / `FLATSHOT EXPORT <path.dxf>` typed lines (Round 63).
//!
//! The session owns the typed grammar dispatch and the host named-file write:
//! `EXPORT` writes the bounded ASCII DXF produced by the command and never
//! modifies the drawing; a carrier without a filesystem answers
//! `unsupported-runtime: flatshot`; malformed options (`flatshot.argument`) and
//! bad destinations (`flatshot.path`) are refused before anything runs.
//! `REPLACE` stays Work-only while `EXPORT` is Viewer-legal.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, Completeness, DatabaseId, EntityId, LayerId, Mesh,
    ObjectId, Point3, Precision, Revision, SemanticGeometry, SpaceId,
};
use cad_engine::render::RenderSessionHandle;
use cad_host::{HostCore, HostResources};
use cad_platform::NamedFileError;

use super::super::super::*;
use super::super::test_support::*;

/// A native filesystem sink (same shape the `WBLOCK`/`BOMEXPORT` tests use).
struct NativeFiles;

impl HostResources for NativeFiles {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn write_named_file(&self, path: &Path, bytes: &[u8]) -> Result<(), NamedFileError> {
        cad_platform::write_named_file(path, bytes)
    }
}

/// A runtime with no filesystem: every write refuses `Unavailable`.
struct NoFiles;

impl HostResources for NoFiles {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
}

fn temp_dir(label: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("yacr-flatshot-r63-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

/// One model-space wire body with a single display edge (no exact B-rep): the
/// shared HLR pass projects it to one visible `LINE`.
fn fixture_drawing() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(10),
                type_key: "AcDbBody".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(10),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Body3d(Box::new(Body3d {
                kind: BodyKind::Wire,
                exact: BodyExact::Unavailable {
                    reason: "synthetic FLATSHOT session fixture".into(),
                },
                display: BodyDisplay {
                    mesh: Mesh::default(),
                    edges: vec![vec![
                        Point3 {
                            x: 0.0,
                            y: 0.0,
                            z: 0.0,
                        },
                        Point3 {
                            x: 10.0,
                            y: 0.0,
                            z: 0.0,
                        },
                    ]],
                    tolerance: None,
                    precision: Precision::Analytic,
                    completeness: Completeness::Complete,
                },
            })),
            draw_order: 1,
        })
        .unwrap();
    builder.finish().unwrap()
}

fn session_with_flatshot_fixture(resources: Rc<dyn HostResources>) -> CadSession {
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.resources = resources;
    let session = session_with_platform(host_platform);
    {
        let mut controller = session.core.controller.borrow_mut();
        let document_id = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document_id)
            .expect("the session's document")
            .drawing = Arc::new(fixture_drawing());
        controller.session.selection.replace(vec![SelectionRef {
            document: document_id,
            entity: EntityId(10),
            instance: InstancePath::default(),
            sub_element: None,
        }]);
    }
    session
}

fn drawing_of(session: &CadSession) -> Arc<DrawingDatabase> {
    let controller = session.core.controller.borrow();
    controller.drawing().expect("the open drawing").clone()
}

#[test]
fn flatshot_is_a_typed_argument_selector_and_splits_its_tail() {
    assert!(ARGUMENT_SELECTORS.contains(&"FLATSHOT"));
    assert_eq!(
        typed_command_argument("FLATSHOT REPLACE"),
        Some(("FLATSHOT", "REPLACE"))
    );
    assert_eq!(
        typed_command_argument("FLATSHOT EXPORT out/My View.dxf"),
        Some(("FLATSHOT", "EXPORT out/My View.dxf"))
    );
    assert_eq!(typed_command_argument("FLATSHOT"), None);
}

#[test]
fn flatshot_export_writes_dxf_through_the_host_file_channel_and_is_read_only() {
    let dir = temp_dir("export");
    let path = dir.join("flat.dxf");
    let session = session_with_flatshot_fixture(Rc::new(NativeFiles));
    let before = drawing_of(&session).revision();

    session
        .command(&format!("FLATSHOT EXPORT {}", path.display()))
        .expect("FLATSHOT EXPORT runs");

    let text = std::fs::read_to_string(&path).expect("the DXF file exists");
    assert!(
        text.starts_with("  0\r\nSECTION\r\n  2\r\nHEADER\r\n"),
        "{text:?}"
    );
    assert!(text.contains("  2\r\nENTITIES\r\n"));
    assert!(text.contains("  2\r\nFLATSHOT_VISIBLE\r\n"));
    assert!(text.contains("\r\n  0\r\nLINE\r\n"), "{text:?}");
    assert!(
        text.ends_with("  0\r\nENDSEC\r\n  0\r\nEOF\r\n"),
        "{text:?}"
    );

    let after = drawing_of(&session);
    assert_eq!(after.revision(), before, "EXPORT never bumps the revision");
    assert_eq!(after.entity_count(), 1, "EXPORT writes no entity");
    assert!(
        after.block_by_name("FLATSHOT").is_none(),
        "EXPORT creates no block"
    );
    assert!(
        after
            .layers()
            .all(|layer| !layer.name.starts_with("FLATSHOT_")),
        "EXPORT creates no layer"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn flatshot_export_without_a_filesystem_refuses_with_the_stable_runtime_marker() {
    let dir = temp_dir("nofiles");
    let path = dir.join("flat.dxf");
    let session = session_with_flatshot_fixture(Rc::new(NoFiles));
    let before = drawing_of(&session).revision();
    let error = session
        .command(&format!("FLATSHOT EXPORT {}", path.display()))
        .expect_err("a host without filesystem must refuse");
    assert!(
        error.contains("unsupported-runtime: flatshot"),
        "expected the stable runtime marker, got {error}"
    );
    assert!(!path.exists(), "no file is written");
    assert_eq!(drawing_of(&session).revision(), before);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn flatshot_arguments_refuse_bad_lines_before_any_command_or_file() {
    let dir = temp_dir("bad");
    let txt = dir.join("flat.txt");
    let dxf = dir.join("flat.dxf");
    let session = session_with_flatshot_fixture(Rc::new(NativeFiles));
    let before = drawing_of(&session).revision();

    let error = session
        .command("FLATSHOT FOO")
        .expect_err("unknown option must refuse");
    assert!(error.contains("flatshot.argument"), "{error}");
    let error = session
        .command("FLATSHOT REPLACE EXPORT out.dxf")
        .expect_err("REPLACE + EXPORT must refuse");
    assert!(error.contains("flatshot.argument"), "{error}");
    let error = session
        .command(&format!("FLATSHOT EXPORT {}", txt.display()))
        .expect_err("non-.dxf path must refuse");
    assert!(error.contains("flatshot.path"), "{error}");

    assert!(!txt.exists());
    // A refused REPLACE deletes nothing; a valid EXPORT still works afterwards.
    assert!(drawing_of(&session).entity(EntityId(10)).is_some());
    let after_refusals = drawing_of(&session);
    assert_eq!(after_refusals.revision(), before);
    assert!(after_refusals.block_by_name("FLATSHOT").is_none());
    session
        .command(&format!("FLATSHOT EXPORT {}", dxf.display()))
        .expect("valid EXPORT after refusals");
    assert!(dxf.exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn flatshot_replace_is_work_only_and_viewer_export_is_legal() {
    let dir = temp_dir("viewer");
    let path = dir.join("viewer.dxf");
    let session = session_with_flatshot_fixture(Rc::new(NativeFiles));
    session
        .core
        .controller
        .borrow_mut()
        .session
        .switch_mode(cad_app::AppMode::Viewer)
        .expect("viewer mode");
    let before = drawing_of(&session).revision();

    let error = session
        .command("FLATSHOT REPLACE")
        .expect_err("Viewer FLATSHOT REPLACE must refuse");
    assert!(
        error.contains("PermissionDenied"),
        "expected PermissionDenied, got {error}"
    );
    let after_replace = drawing_of(&session);
    assert_eq!(after_replace.revision(), before);
    assert!(
        after_replace.entity(EntityId(10)).is_some(),
        "a refused REPLACE deletes nothing"
    );

    session
        .command(&format!("FLATSHOT EXPORT {}", path.display()))
        .expect("Viewer FLATSHOT EXPORT is legal");
    let exported = std::fs::read_to_string(&path).expect("the Viewer exported the DXF");
    assert!(exported.contains("  2\r\nENTITIES\r\n"));
    assert_eq!(drawing_of(&session).revision(), before);

    // Back in Work mode the same REPLACE deletes the source and inserts the
    // reference in one transaction.
    session
        .core
        .controller
        .borrow_mut()
        .session
        .switch_mode(cad_app::AppMode::Work)
        .expect("work mode");
    session
        .command("FLATSHOT REPLACE")
        .expect("Work FLATSHOT REPLACE runs");
    let after = drawing_of(&session);
    assert_eq!(after.revision(), Revision(before.0 + 1));
    assert!(after.entity(EntityId(10)).is_none());
    assert!(after.block_by_name("FLATSHOT").is_some());
    let _ = std::fs::remove_dir_all(&dir);
}
