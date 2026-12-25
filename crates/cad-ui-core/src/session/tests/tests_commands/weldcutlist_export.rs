//! `WELDCUTLISTEXPORT <path.csv>`: the document's weldment cut list written
//! through the host file channel. The CSV is the pure derivation
//! `cad_app::weldment_cut_rows` (the same rows and columns the paper
//! `WELDCUTLIST` table prints); the drawing is never modified.

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    DatabaseId, EntityId, LayerId, LayoutId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};
use cad_host::{HostCore, HostResources};
use cad_platform::NamedFileError;

use super::super::super::*;
use super::super::test_support::*;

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

struct FailingFiles;

impl HostResources for FailingFiles {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn write_named_file(&self, _path: &Path, _bytes: &[u8]) -> Result<(), NamedFileError> {
        Err(NamedFileError::Unreadable("disk full".to_string()))
    }
}

/// One captured `(path, bytes)` write.
type WriteLog = Rc<RefCell<Vec<(PathBuf, Vec<u8>)>>>;

/// Records every write so the test can assert the exact bytes the session
/// handed to the host file channel.
struct CapturingFiles {
    writes: WriteLog,
}

impl CapturingFiles {
    fn new() -> (Self, WriteLog) {
        let writes = Rc::new(RefCell::new(Vec::new()));
        (
            Self {
                writes: writes.clone(),
            },
            writes,
        )
    }
}

impl HostResources for CapturingFiles {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn write_named_file(&self, path: &Path, bytes: &[u8]) -> Result<(), NamedFileError> {
        self.writes
            .borrow_mut()
            .push((path.to_path_buf(), bytes.to_vec()));
        Ok(())
    }
}

fn session_with_resources(resources: Rc<dyn HostResources>) -> CadSession {
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.resources = resources;
    session_with_platform(host_platform)
}

fn line(id: u128, start: (f64, f64), end: (f64, f64)) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: start.0,
                y: start.1,
                z: 0.0,
            },
            end: Point3 {
                x: end.0,
                y: end.1,
                z: 0.0,
            },
        },
        draw_order: 0,
    }
}

/// One document with two `SQUARE 5` members (100 + 50 long) and one
/// `RECT 10x20` profile member (25 long), installed into the live session.
fn session_with_cut_list(resources: Rc<dyn HostResources>) -> CadSession {
    let session = session_with_resources(resources);
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer fixture inserts");
    builder
        .insert_layout(cad_db::Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .expect("layout fixture inserts");
    builder
        .insert_entity(line(10, (0.0, 0.0), (100.0, 0.0)))
        .expect("line fixture inserts");
    builder
        .insert_entity(line(11, (0.0, 0.0), (50.0, 0.0)))
        .expect("line fixture inserts");
    builder
        .insert_entity(line(12, (0.0, 0.0), (25.0, 0.0)))
        .expect("line fixture inserts");
    let drawing = builder.finish().expect("cut-list fixture builds");
    {
        let mut controller = session.core.controller.borrow_mut();
        let document_id = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document_id)
            .expect("the session's document")
            .drawing = Arc::new(drawing);
        controller.session.weldment_members = vec![
            cad_app::WeldmentMember {
                entity: EntityId(100),
                line: EntityId(10),
                size: 5.0,
                profile: None,
                end_trim: None,
            },
            cad_app::WeldmentMember {
                entity: EntityId(101),
                line: EntityId(11),
                size: 5.0,
                profile: None,
                end_trim: None,
            },
            cad_app::WeldmentMember {
                entity: EntityId(102),
                line: EntityId(12),
                size: 10.0,
                profile: Some("RECT 10x20".to_string()),
                end_trim: None,
            },
        ];
    }
    session
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock after epoch")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "yacr-weldcutlistexport-{label}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn revision(session: &CadSession) -> cad_domain::Revision {
    session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("a drawing is open")
        .revision()
}

fn entity_count(session: &CadSession) -> usize {
    session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("a drawing is open")
        .entity_count()
}

#[test]
fn weldcutlistexport_typed_form_admits_csv_paths() {
    assert_eq!(
        normalize_command("WELDCUTLISTEXPORT"),
        Some(CommandId::Extended(
            cad_app::ExtendedCommandId::WeldCutListExport
        ))
    );
    assert!(ARGUMENT_SELECTORS.contains(&"WELDCUTLISTEXPORT"));
    assert_eq!(
        typed_command_argument("WELDCUTLISTEXPORT a b/c.csv"),
        Some(("WELDCUTLISTEXPORT", "a b/c.csv"))
    );
    assert!(
        CommandId::Extended(cad_app::ExtendedCommandId::WeldCutListExport).requires_work_mode()
    );
    let session = session_with_resources(Rc::new(FakeResources));
    for text in ["", "a.txt", "a", "a.csv\u{0}"] {
        let error = session
            .weldcutlist_export_argument(text, &format!("WELDCUTLISTEXPORT {text}"))
            .unwrap_err();
        assert!(
            error.contains("weldcutlistexport.path"),
            "{text:?}: {error}"
        );
    }
}

#[test]
fn weldcutlistexport_writes_the_shared_cut_rows_and_leaves_the_drawing_alone() {
    let (files, writes) = CapturingFiles::new();
    let session = session_with_cut_list(Rc::new(files));
    let before_revision = revision(&session);
    let before_entities = entity_count(&session);
    let path = PathBuf::from("/tmp/yacr-fixture/cut-list.csv");
    session
        .command(&format!("WELDCUTLISTEXPORT {}", path.display()))
        .expect("the export runs");

    let captured = writes.borrow();
    assert_eq!(captured.len(), 1, "one host file write");
    assert_eq!(captured[0].0, path);
    let written_bytes = captured[0].1.len();
    let text = std::str::from_utf8(&captured[0].1).expect("the CSV is UTF-8");
    assert_eq!(
        text,
        concat!(
            "ITEM,SECTION,LENGTH,QTY\r\n",
            "1,RECT 10x20,25.000,1\r\n",
            "2,SQUARE 5,150.000,2\r\n",
        )
    );
    // The rows are exactly the shared derivation the paper WELDCUTLIST uses.
    let expected = {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("a drawing is open");
        cad_app::weldment_cut_rows(&controller.session.weldment_members, drawing.as_ref())
    };
    assert_eq!(expected.len(), 2);
    assert_eq!(expected[0].section, "RECT 10x20");
    assert_eq!(expected[0].length, 25.0);
    assert_eq!(expected[0].quantity, 1);
    assert_eq!(expected[1].section, "SQUARE 5");
    assert_eq!(expected[1].length, 150.0);
    assert_eq!(expected[1].quantity, 2);
    drop(captured);

    assert_eq!(revision(&session), before_revision, "no revision bump");
    assert_eq!(
        entity_count(&session),
        before_entities,
        "no entity was added or removed"
    );

    // The success line names the byte count and the destination path.
    let line = match session.core.last_status() {
        Some(StatusMessage::ExternalText(line)) => line,
        other => panic!("expected the export status line, got {other:?}"),
    };
    assert!(line.contains(&format!("{written_bytes} bytes")), "{line}");
    assert!(line.contains(&path.display().to_string()), "{line}");
    assert!(
        session
            .snapshot(None, None, 0)
            .command_log
            .iter()
            .any(|entry| entry.command.as_deref() == Some("WELDCUTLISTEXPORT")),
        "the successful export records its command"
    );
}

#[test]
fn weldcutlistexport_refuses_without_members_or_derived_rows() {
    let dir = temp_dir("empty");
    let path = dir.join("cut.csv");

    // No weldment members at all.
    let session = session_with_resources(Rc::new(NativeFiles));
    let error = session
        .command(&format!("WELDCUTLISTEXPORT {}", path.display()))
        .expect_err("no members");
    assert!(error.contains("weldcutlistexport.no_cutlist"), "{error}");

    // A member whose source line is gone derives no row (never guessed).
    let session = session_with_resources(Rc::new(NativeFiles));
    {
        let mut controller = session.core.controller.borrow_mut();
        controller.session.weldment_members = vec![cad_app::WeldmentMember {
            entity: EntityId(100),
            line: EntityId(u128::MAX),
            size: 5.0,
            profile: None,
            end_trim: None,
        }];
    }
    let error = session
        .command(&format!("WELDCUTLISTEXPORT {}", path.display()))
        .expect_err("no derivable row");
    assert!(error.contains("weldcutlistexport.no_cutlist"), "{error}");
    assert!(!path.exists(), "a refused export creates no file");
}

#[test]
fn weldcutlistexport_uses_the_runtime_marker_without_a_filesystem() {
    let dir = temp_dir("marker");
    let path = dir.join("cut.csv");
    let session = session_with_cut_list(Rc::new(FakeResources));
    let error = session
        .command(&format!("WELDCUTLISTEXPORT {}", path.display()))
        .expect_err("no filesystem");
    assert!(
        error.contains("unsupported-runtime: weld-cutlist-export"),
        "{error}"
    );
    assert!(!path.exists());
}

#[test]
fn weldcutlistexport_maps_a_platform_write_failure() {
    let session = session_with_cut_list(Rc::new(FailingFiles));
    let error = session
        .command("WELDCUTLISTEXPORT /tmp/yacr-fixture/cut-list.csv")
        .expect_err("the platform refused the write");
    assert!(error.contains("weldcutlistexport.write_failed"), "{error}");
    assert!(error.contains("disk full"), "{error}");
    assert!(
        !error.contains("unsupported-runtime"),
        "a failed write is not reported as a missing filesystem: {error}"
    );
}

#[test]
fn weldcutlistexport_is_work_only() {
    let dir = temp_dir("viewer");
    let path = dir.join("cut.csv");
    let session = session_with_cut_list(Rc::new(NativeFiles));
    session
        .core
        .controller
        .borrow_mut()
        .session
        .switch_mode(cad_app::AppMode::Viewer)
        .expect("switch to Viewer");
    let error = session
        .command(&format!("WELDCUTLISTEXPORT {}", path.display()))
        .expect_err("Viewer refuses the export");
    assert!(error.contains("PermissionDenied"), "{error}");
    assert!(!path.exists(), "a refused export creates no file");

    session
        .core
        .controller
        .borrow_mut()
        .session
        .switch_mode(cad_app::AppMode::Work)
        .expect("switch back to Work");
    session
        .command(&format!("WELDCUTLISTEXPORT {}", path.display()))
        .expect("Work runs the export");
    assert!(path.exists(), "the Work export wrote the file");
    let text = std::fs::read_to_string(&path).expect("the file exists");
    assert!(text.starts_with("ITEM,SECTION,LENGTH,QTY\r\n"), "{text}");
}
