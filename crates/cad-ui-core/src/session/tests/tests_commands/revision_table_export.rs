//! `REVISIONTABLEEXPORT <path.csv>`: the document's revision rows written
//! through the host file channel. The CSV header/rows are the pure derivation
//! `cad_app::revision_table_rows` (the same rows and columns the paper
//! `REVISIONTABLE` table prints); the drawing is never modified.

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use cad_app::RevisionRow;
use cad_db::{DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::{DatabaseId, LayerId};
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

fn base_drawing() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer fixture inserts");
    builder.finish().expect("base drawing builds")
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

fn set_revisions(session: &CadSession, rows: Vec<RevisionRow>) {
    session.core.controller.borrow_mut().session.revisions = rows;
}

fn row(label: &str, description: &str, date: &str, approved: &str) -> RevisionRow {
    RevisionRow {
        label: label.to_string(),
        description: description.to_string(),
        date: date.to_string(),
        approved: approved.to_string(),
    }
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock after epoch")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "yacr-revisiontableexport-{label}-{}-{nanos}",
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
fn revisiontableexport_typed_form_admits_csv_paths() {
    assert_eq!(
        normalize_command("REVISIONTABLEEXPORT"),
        Some(CommandId::Extended(
            cad_app::ExtendedCommandId::RevisionTableExport
        ))
    );
    assert!(ARGUMENT_SELECTORS.contains(&"REVISIONTABLEEXPORT"));
    assert_eq!(
        typed_command_argument("REVISIONTABLEEXPORT a b/c.csv"),
        Some(("REVISIONTABLEEXPORT", "a b/c.csv"))
    );
    let export = CommandId::Extended(cad_app::ExtendedCommandId::RevisionTableExport);
    assert!(export.requires_work_mode());
    let session = session_with_resources(Rc::new(FakeResources));
    for text in ["", "a.txt", "a", "a.csv\u{0}"] {
        let error = session
            .revisiontable_export_argument(text, &format!("REVISIONTABLEEXPORT {text}"))
            .unwrap_err();
        assert!(
            error.contains("revisiontableexport.path"),
            "{text:?}: {error}"
        );
    }
    // The extension match is case-insensitive; the `.CSV` path passes the
    // grammar and reaches the semantic checks instead of `.path`.
    let error = session
        .revisiontable_export_argument("a.CSV", "REVISIONTABLEEXPORT a.CSV")
        .unwrap_err();
    assert!(!error.contains("revisiontableexport.path"), "{error}");
}

#[test]
fn revisiontableexport_refuses_without_revisions() {
    let dir = temp_dir("empty");
    let path = dir.join("revisions.csv");
    let session = session_with_resources(Rc::new(NativeFiles));
    set_revisions(&session, Vec::new());
    let error = session
        .command(&format!("REVISIONTABLEEXPORT {}", path.display()))
        .expect_err("no revisions");
    assert!(
        error.contains("revisiontableexport.no_revisions"),
        "{error}"
    );
    assert!(!path.exists(), "a refused export creates no file");
}

#[test]
fn revisiontableexport_writes_the_two_column_rows_and_leaves_the_drawing_alone() {
    let (files, writes) = CapturingFiles::new();
    let session = session_with_resources(Rc::new(files));
    install_drawing(&session, base_drawing());
    // A comma, a double quote and a newline in the description exercise the
    // shared RFC 4180 encoder; labels keep their document order.
    let rows = vec![
        row("A", "Tolerance, \"tight\"\nline2", "", ""),
        row("B", "second", "", ""),
    ];
    set_revisions(&session, rows.clone());
    let before_revision = revision(&session);
    let before_entities = entity_count(&session);
    let path = PathBuf::from("/tmp/yacr-fixture/revision-table.csv");
    session
        .command(&format!("REVISIONTABLEEXPORT {}", path.display()))
        .expect("the export runs");

    let captured = writes.borrow();
    assert_eq!(captured.len(), 1, "one host file write");
    assert_eq!(captured[0].0, path);
    let written_bytes = captured[0].1.len();
    let text = std::str::from_utf8(&captured[0].1).expect("the CSV is UTF-8");
    assert_eq!(
        text,
        concat!(
            "REV,DESCRIPTION\r\n",
            "A,\"Tolerance, \"\"tight\"\"\nline2\"\r\n",
            "B,second\r\n",
        )
    );
    // The rows are exactly the shared derivation the paper REVISIONTABLE uses.
    let (headers, derived) = cad_app::revision_table_rows(&rows);
    assert_eq!(headers, &["REV", "DESCRIPTION"][..]);
    assert_eq!(derived.len(), 2);
    assert_eq!(derived[0][0], "A");
    assert_eq!(derived[0][1], "Tolerance, \"tight\"\nline2");
    assert_eq!(derived[1][1], "second");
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
        line.contains("the drawing was not modified"),
        "the status names the non-modification: {line}"
    );
    assert!(
        session
            .snapshot(None, None, 0)
            .command_log
            .iter()
            .any(|entry| entry.command.as_deref() == Some("REVISIONTABLEEXPORT")),
        "the successful export records its command"
    );
}

#[test]
fn revisiontableexport_uses_four_columns_when_any_row_has_a_detail() {
    let (files, writes) = CapturingFiles::new();
    let session = session_with_resources(Rc::new(files));
    install_drawing(&session, base_drawing());
    let rows = vec![
        row("A", "first", "2026-01-15", ""),
        row("B", "second", "", "A.Reviewer"),
        row("C", "third", "", ""),
    ];
    set_revisions(&session, rows);
    let path = PathBuf::from("/tmp/yacr-fixture/revision-details.csv");
    session
        .command(&format!("REVISIONTABLEEXPORT {}", path.display()))
        .expect("the export runs");

    let captured = writes.borrow();
    assert_eq!(captured.len(), 1, "one host file write");
    let text = std::str::from_utf8(&captured[0].1).expect("the CSV is UTF-8");
    assert_eq!(
        text,
        concat!(
            "REV,DESCRIPTION,DATE,APPROVED\r\n",
            "A,first,2026-01-15,\r\n",
            "B,second,,A.Reviewer\r\n",
            "C,third,,\r\n",
        )
    );
}

#[test]
fn revisiontableexport_uses_the_runtime_marker_without_a_filesystem() {
    let dir = temp_dir("marker");
    let path = dir.join("revisions.csv");
    let session = session_with_resources(Rc::new(FakeResources));
    set_revisions(&session, vec![row("A", "first", "", "")]);
    let error = session
        .command(&format!("REVISIONTABLEEXPORT {}", path.display()))
        .expect_err("no filesystem");
    assert!(
        error.contains("unsupported-runtime: revision-table-export"),
        "{error}"
    );
    assert!(!path.exists());
}

#[test]
fn revisiontableexport_maps_a_platform_write_failure() {
    let session = session_with_resources(Rc::new(FailingFiles));
    set_revisions(&session, vec![row("A", "first", "", "")]);
    let error = session
        .command("REVISIONTABLEEXPORT /tmp/yacr-fixture/revision-table.csv")
        .expect_err("the platform refused the write");
    assert!(
        error.contains("revisiontableexport.write_failed"),
        "{error}"
    );
    assert!(error.contains("disk full"), "{error}");
    assert!(
        !error.contains("unsupported-runtime"),
        "a failed write is not reported as a missing filesystem: {error}"
    );
}

#[test]
fn revisiontableexport_is_work_only() {
    let dir = temp_dir("viewer");
    let path = dir.join("revisions.CSV");
    let session = session_with_resources(Rc::new(NativeFiles));
    set_revisions(&session, vec![row("A", "first", "", "")]);
    session
        .core
        .controller
        .borrow_mut()
        .session
        .switch_mode(cad_app::AppMode::Viewer)
        .expect("switch to Viewer");
    let error = session
        .command(&format!("REVISIONTABLEEXPORT {}", path.display()))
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
        .command(&format!("REVISIONTABLEEXPORT {}", path.display()))
        .expect("Work runs the export");
    assert!(path.exists(), "the Work export wrote the file");
    let text = std::fs::read_to_string(&path).expect("the file exists");
    assert!(text.starts_with("REV,DESCRIPTION\r\n"), "{text}");
}
