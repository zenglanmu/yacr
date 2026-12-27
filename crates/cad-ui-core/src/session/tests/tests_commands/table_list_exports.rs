//! `MATLISTEXPORT <path.csv>` and `SHEETLISTEXPORT <path.csv>`: the material
//! list and sheet index written through the host file channel. The CSV rows are
//! the pure derivations `cad_app::material_list_rows` / `cad_app::sheet_list_rows`
//! (the same rows and columns the paper `MATLIST` / `SHEETLIST` tables print);
//! the drawing is never modified.

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer, Layout};
use cad_domain::material::MaterialDocument;
use cad_domain::{
    DatabaseId, EntityId, LayerId, LayoutId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};
use cad_host::{HostCore, HostResources};
use cad_platform::NamedFileError;

use super::super::super::*;
use super::super::test_support::*;

const TEXTURE_KEY: &str = "4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png";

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

/// Records every write so the tests assert the exact bytes the session handed
/// to the host file channel.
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

fn install_drawing(session: &CadSession, drawing: DrawingDatabase) {
    let mut controller = session.core.controller.borrow_mut();
    let document_id = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document_id)
        .expect("the session's document")
        .drawing = Arc::new(drawing);
}

fn remove_document(session: &CadSession) {
    let mut controller = session.core.controller.borrow_mut();
    let document_id = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .remove(&document_id);
}

fn line(id: u128, space: SpaceId, start: (f64, f64), end: (f64, f64)) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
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

fn base_builder() -> DrawingDatabaseBuilder {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer fixture inserts");
    builder
}

/// One material table with a comma/quote name (RFC 4180 quoting), a plain row
/// with a document texture key, and one empty-texture row.
fn material_drawing() -> DrawingDatabase {
    let mut builder = base_builder();
    let mut materials = MaterialDocument::new();
    materials
        .ensure("Steel, \"A\"", [178, 34, 34], 0.25)
        .expect("material fixture");
    let glass = materials
        .ensure("Glass", [0, 128, 255], 0.5)
        .expect("material fixture");
    materials
        .set_texture(glass, Some(TEXTURE_KEY.to_string()))
        .expect("texture fixture");
    builder
        .insert_texture(
            TEXTURE_KEY,
            std::sync::Arc::from(vec![0x89u8, 0x50, 0x4e, 0x47]),
        )
        .expect("texture fixture");
    builder.set_materials(materials).expect("materials fixture");
    builder.finish().expect("material drawing builds")
}

/// Two layouts (`Sheet1` with one paper line, `Sheet Two` empty) plus one
/// model-space line that must not be counted.
fn sheet_drawing() -> DrawingDatabase {
    let mut builder = base_builder();
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .expect("layout fixture inserts");
    builder
        .insert_layout(Layout {
            id: LayoutId(2),
            name: "Sheet Two".into(),
            viewports: Vec::new(),
        })
        .expect("layout fixture inserts");
    builder
        .insert_entity(line(
            10,
            SpaceId::Paper(LayoutId(1)),
            (1.5, 2.5),
            (3.5, 4.5),
        ))
        .expect("paper line fixture inserts");
    builder
        .insert_entity(line(11, SpaceId::Model, (0.0, 0.0), (10.0, 0.0)))
        .expect("model line fixture inserts");
    builder.finish().expect("sheet drawing builds")
}

fn session_with_materials(resources: Rc<dyn HostResources>) -> CadSession {
    let session = session_with_resources(resources);
    install_drawing(&session, material_drawing());
    session
}

fn session_with_sheets(resources: Rc<dyn HostResources>) -> CadSession {
    let session = session_with_resources(resources);
    install_drawing(&session, sheet_drawing());
    session
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock after epoch")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "yacr-tablelistexport-{label}-{}-{nanos}",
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
fn matlistexport_typed_form_admits_csv_paths() {
    assert_eq!(
        normalize_command("MATLISTEXPORT"),
        Some(CommandId::Extended(
            cad_app::ExtendedCommandId::MatListExport
        ))
    );
    assert!(ARGUMENT_SELECTORS.contains(&"MATLISTEXPORT"));
    assert_eq!(
        typed_command_argument("MATLISTEXPORT a b/c.csv"),
        Some(("MATLISTEXPORT", "a b/c.csv"))
    );
    assert!(CommandId::Extended(cad_app::ExtendedCommandId::MatListExport).requires_work_mode());
    let session = session_with_resources(Rc::new(FakeResources));
    for text in ["", "a.txt", "a", "a.csv\u{0}"] {
        let error = session
            .matlist_export_argument(text, &format!("MATLISTEXPORT {text}"))
            .unwrap_err();
        assert!(error.contains("matlistexport.path"), "{text:?}: {error}");
    }
    // The extension match is case-insensitive; the `.CSV` path passes the
    // grammar and reaches the semantic checks instead of `matlistexport.path`.
    let error = session
        .matlist_export_argument("a.CSV", "MATLISTEXPORT a.CSV")
        .unwrap_err();
    assert!(!error.contains("matlistexport.path"), "{error}");
}

#[test]
fn matlistexport_writes_the_shared_material_rows_and_leaves_the_drawing_alone() {
    let (files, writes) = CapturingFiles::new();
    let session = session_with_materials(Rc::new(files));
    let before_revision = revision(&session);
    let before_entities = entity_count(&session);
    let path = PathBuf::from("/tmp/yacr-fixture/material-list.csv");
    session
        .command(&format!("MATLISTEXPORT {}", path.display()))
        .expect("the export runs");

    let captured = writes.borrow();
    assert_eq!(captured.len(), 1, "one host file write");
    assert_eq!(captured[0].0, path);
    let written_bytes = captured[0].1.len();
    let text = std::str::from_utf8(&captured[0].1).expect("the CSV is UTF-8");
    assert_eq!(
        text,
        format!(
            concat!(
                "MATERIAL,COLOR,TRANSPARENCY,TEXTURE\r\n",
                "\"Steel, \"\"A\"\"\",#b22222,25%,\r\n",
                "Glass,#0080ff,50%,{}\r\n",
            ),
            TEXTURE_KEY
        )
    );
    // The rows are exactly the shared derivation the paper MATLIST uses.
    let expected = {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("a drawing is open");
        cad_app::material_list_rows(drawing.as_ref())
    };
    assert_eq!(expected.len(), 2);
    assert_eq!(expected[0][0], "Steel, \"A\"");
    assert_eq!(expected[0][1], "#b22222");
    assert_eq!(expected[0][2], "25%");
    assert_eq!(expected[0][3], "");
    assert_eq!(expected[1][3], TEXTURE_KEY);
    drop(captured);

    assert_eq!(revision(&session), before_revision, "no revision bump");
    assert_eq!(
        entity_count(&session),
        before_entities,
        "no entity was added or removed"
    );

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
            .any(|entry| entry.command.as_deref() == Some("MATLISTEXPORT")),
        "the successful export records its command"
    );
}

#[test]
fn matlistexport_refuses_without_materials() {
    let dir = temp_dir("mat-empty");
    let path = dir.join("materials.csv");
    // No open document at all.
    let session = session_with_resources(Rc::new(NativeFiles));
    remove_document(&session);
    let error = session
        .command(&format!("MATLISTEXPORT {}", path.display()))
        .expect_err("no document");
    assert!(error.contains("matlistexport.no_materials"), "{error}");
    // A document with an empty material table.
    let session = session_with_resources(Rc::new(NativeFiles));
    let error = session
        .command(&format!("MATLISTEXPORT {}", path.display()))
        .expect_err("no materials");
    assert!(error.contains("matlistexport.no_materials"), "{error}");
    assert!(!path.exists(), "a refused export creates no file");
}

#[test]
fn matlistexport_uses_the_runtime_marker_without_a_filesystem() {
    let dir = temp_dir("mat-marker");
    let path = dir.join("materials.csv");
    let session = session_with_materials(Rc::new(FakeResources));
    let error = session
        .command(&format!("MATLISTEXPORT {}", path.display()))
        .expect_err("no filesystem");
    assert!(
        error.contains("unsupported-runtime: matlist-export"),
        "{error}"
    );
    assert!(!path.exists());
}

#[test]
fn matlistexport_maps_a_platform_write_failure() {
    let session = session_with_materials(Rc::new(FailingFiles));
    let error = session
        .command("MATLISTEXPORT /tmp/yacr-fixture/material-list.csv")
        .expect_err("the platform refused the write");
    assert!(error.contains("matlistexport.write_failed"), "{error}");
    assert!(error.contains("disk full"), "{error}");
    assert!(
        !error.contains("unsupported-runtime"),
        "a failed write is not reported as a missing filesystem: {error}"
    );
}

#[test]
fn matlistexport_is_work_only() {
    let dir = temp_dir("mat-viewer");
    let path = dir.join("materials.CSV");
    let session = session_with_materials(Rc::new(NativeFiles));
    session
        .core
        .controller
        .borrow_mut()
        .session
        .switch_mode(cad_app::AppMode::Viewer)
        .expect("switch to Viewer");
    let error = session
        .command(&format!("MATLISTEXPORT {}", path.display()))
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
        .command(&format!("MATLISTEXPORT {}", path.display()))
        .expect("Work runs the export");
    assert!(path.exists(), "the Work export wrote the file");
    let text = std::fs::read_to_string(&path).expect("the file exists");
    assert!(
        text.starts_with("MATERIAL,COLOR,TRANSPARENCY,TEXTURE\r\n"),
        "{text}"
    );
}

#[test]
fn sheetlistexport_typed_form_admits_csv_paths() {
    assert_eq!(
        normalize_command("SHEETLISTEXPORT"),
        Some(CommandId::Extended(
            cad_app::ExtendedCommandId::SheetListExport
        ))
    );
    assert!(ARGUMENT_SELECTORS.contains(&"SHEETLISTEXPORT"));
    assert_eq!(
        typed_command_argument("SHEETLISTEXPORT a b/c.csv"),
        Some(("SHEETLISTEXPORT", "a b/c.csv"))
    );
    assert!(CommandId::Extended(cad_app::ExtendedCommandId::SheetListExport).requires_work_mode());
    let session = session_with_resources(Rc::new(FakeResources));
    for text in ["", "a.txt", "a", "a.csv\u{0}"] {
        let error = session
            .sheetlist_export_argument(text, &format!("SHEETLISTEXPORT {text}"))
            .unwrap_err();
        assert!(error.contains("sheetlistexport.path"), "{text:?}: {error}");
    }
    let error = session
        .sheetlist_export_argument("a.CSV", "SHEETLISTEXPORT a.CSV")
        .unwrap_err();
    assert!(!error.contains("sheetlistexport.path"), "{error}");
}

#[test]
fn sheetlistexport_writes_the_shared_sheet_rows_and_leaves_the_drawing_alone() {
    let (files, writes) = CapturingFiles::new();
    let session = session_with_sheets(Rc::new(files));
    let before_revision = revision(&session);
    let before_entities = entity_count(&session);
    let path = PathBuf::from("/tmp/yacr-fixture/sheet-list.csv");
    session
        .command(&format!("SHEETLISTEXPORT {}", path.display()))
        .expect("the export runs");

    let captured = writes.borrow();
    assert_eq!(captured.len(), 1, "one host file write");
    assert_eq!(captured[0].0, path);
    let written_bytes = captured[0].1.len();
    let text = std::str::from_utf8(&captured[0].1).expect("the CSV is UTF-8");
    assert_eq!(
        text,
        concat!(
            "SHEET,NAME,ENTITIES,FORMAT\r\n",
            "1,Sheet1,1,\r\n",
            "2,Sheet Two,0,\r\n",
        )
    );
    // The rows are exactly the shared derivation the paper SHEETLIST uses.
    let expected = {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("a drawing is open");
        cad_app::sheet_list_rows(drawing.as_ref())
    };
    assert_eq!(expected.len(), 2);
    assert_eq!(expected[0][0], "1");
    assert_eq!(expected[0][1], "Sheet1");
    assert_eq!(expected[0][2], "1");
    assert_eq!(expected[0][3], "");
    assert_eq!(expected[1][1], "Sheet Two");
    drop(captured);

    assert_eq!(revision(&session), before_revision, "no revision bump");
    assert_eq!(
        entity_count(&session),
        before_entities,
        "no entity was added or removed"
    );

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
            .any(|entry| entry.command.as_deref() == Some("SHEETLISTEXPORT")),
        "the successful export records its command"
    );
}

#[test]
fn sheetlistexport_refuses_without_layouts() {
    let dir = temp_dir("sheet-empty");
    let path = dir.join("sheets.csv");
    // No open document at all.
    let session = session_with_resources(Rc::new(NativeFiles));
    remove_document(&session);
    let error = session
        .command(&format!("SHEETLISTEXPORT {}", path.display()))
        .expect_err("no document");
    assert!(error.contains("sheetlistexport.no_sheets"), "{error}");
    // A document with no paper layout.
    let session = session_with_resources(Rc::new(NativeFiles));
    install_drawing(&session, base_builder().finish().expect("empty drawing"));
    let error = session
        .command(&format!("SHEETLISTEXPORT {}", path.display()))
        .expect_err("no layouts");
    assert!(error.contains("sheetlistexport.no_sheets"), "{error}");
    assert!(!path.exists(), "a refused export creates no file");
}

#[test]
fn sheetlistexport_uses_the_runtime_marker_without_a_filesystem() {
    let dir = temp_dir("sheet-marker");
    let path = dir.join("sheets.csv");
    let session = session_with_sheets(Rc::new(FakeResources));
    let error = session
        .command(&format!("SHEETLISTEXPORT {}", path.display()))
        .expect_err("no filesystem");
    assert!(
        error.contains("unsupported-runtime: sheetlist-export"),
        "{error}"
    );
    assert!(!path.exists());
}

#[test]
fn sheetlistexport_maps_a_platform_write_failure() {
    let session = session_with_sheets(Rc::new(FailingFiles));
    let error = session
        .command("SHEETLISTEXPORT /tmp/yacr-fixture/sheet-list.csv")
        .expect_err("the platform refused the write");
    assert!(error.contains("sheetlistexport.write_failed"), "{error}");
    assert!(error.contains("disk full"), "{error}");
    assert!(
        !error.contains("unsupported-runtime"),
        "a failed write is not reported as a missing filesystem: {error}"
    );
}

#[test]
fn sheetlistexport_is_work_only() {
    let dir = temp_dir("sheet-viewer");
    let path = dir.join("sheets.CSV");
    let session = session_with_sheets(Rc::new(NativeFiles));
    session
        .core
        .controller
        .borrow_mut()
        .session
        .switch_mode(cad_app::AppMode::Viewer)
        .expect("switch to Viewer");
    let error = session
        .command(&format!("SHEETLISTEXPORT {}", path.display()))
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
        .command(&format!("SHEETLISTEXPORT {}", path.display()))
        .expect("Work runs the export");
    assert!(path.exists(), "the Work export wrote the file");
    let text = std::fs::read_to_string(&path).expect("the file exists");
    assert!(text.starts_with("SHEET,NAME,ENTITIES,FORMAT\r\n"), "{text}");
}
