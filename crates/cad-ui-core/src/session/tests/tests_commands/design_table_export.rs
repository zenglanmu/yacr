//! `DESIGNTABLEEXPORT <path.csv>`: the parameter × configuration design table
//! written through the host file channel. The CSV is a pure derivation of
//! `CadSession::param_list`; the document is never modified.

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use cad_db::{DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::param::{
    Expr, ParamConfig, ParamConfigTable, ParamKind, ParamRow, ParamSeq, ParamTable,
};
use cad_domain::{DatabaseId, LayerId, TransactionId};
use cad_engine::render::RenderSessionHandle;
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

fn session_without_document(resources: Rc<dyn HostResources>) -> CadSession {
    let mut host_options = options();
    host_options.document_at_start = StartDocument::Empty;
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.resources = resources;
    CadSession::new(host_options, host_platform, RenderSessionHandle::default())
        .expect("empty session builds")
}

/// Base rows `r=20`, `q=10`, `w=12.5`; configuration `A,B` overrides `r=5` and
/// suppresses `q`; configuration `Q"X` overrides `r=7.5` and `w=3`. The
/// configuration names exercise RFC 4180 quoting in the header.
fn design_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(21));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".to_string(),
            visible: true,
        })
        .expect("layer");
    let table = ParamTable::from_rows([
        ParamRow::new(ParamSeq(1), "r", ParamKind::Length, Expr::Num(20.0)).expect("r"),
        ParamRow::new(ParamSeq(2), "q", ParamKind::Number, Expr::Num(10.0)).expect("q"),
        ParamRow::new(ParamSeq(3), "w", ParamKind::Length, Expr::Num(12.5)).expect("w"),
    ])
    .expect("table");
    builder.set_parameters(table).expect("parameters");
    let mut configs = ParamConfigTable::new();
    let mut comma = ParamConfig::new("A,B").expect("name");
    comma
        .set_override(ParamSeq(1), Expr::Num(5.0))
        .expect("override");
    comma.suppress(ParamSeq(2));
    configs.insert(comma).expect("config");
    let mut quoted = ParamConfig::new("Q\"X").expect("name");
    quoted
        .set_override(ParamSeq(1), Expr::Num(7.5))
        .expect("override");
    quoted
        .set_override(ParamSeq(3), Expr::Num(3.0))
        .expect("override");
    configs.insert(quoted).expect("config");
    builder.set_param_configs(configs).expect("configs");
    builder.finish().expect("design database")
}

/// Two base rows and no named configuration: the base-only design table.
fn base_only_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(22));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".to_string(),
            visible: true,
        })
        .expect("layer");
    let table = ParamTable::from_rows([
        ParamRow::new(ParamSeq(1), "r", ParamKind::Length, Expr::Num(12.0)).expect("r"),
        ParamRow::new(ParamSeq(2), "s", ParamKind::Length, Expr::Num(12.5)).expect("s"),
    ])
    .expect("table");
    builder.set_parameters(table).expect("parameters");
    builder.finish().expect("base-only database")
}

/// Base rows `r=20`, `q=10`, `w=12.5`; `large` overrides `r=30` and `w=3`;
/// `small` overrides `r=12` and suppresses `q`; `small` is the active
/// configuration.
fn active_override_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(23));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".to_string(),
            visible: true,
        })
        .expect("layer");
    let table = ParamTable::from_rows([
        ParamRow::new(ParamSeq(1), "r", ParamKind::Length, Expr::Num(20.0)).expect("r"),
        ParamRow::new(ParamSeq(2), "q", ParamKind::Number, Expr::Num(10.0)).expect("q"),
        ParamRow::new(ParamSeq(3), "w", ParamKind::Length, Expr::Num(12.5)).expect("w"),
    ])
    .expect("table");
    builder.set_parameters(table).expect("parameters");
    let mut configs = ParamConfigTable::new();
    let mut large = ParamConfig::new("large").expect("name");
    large
        .set_override(ParamSeq(1), Expr::Num(30.0))
        .expect("override");
    large
        .set_override(ParamSeq(3), Expr::Num(3.0))
        .expect("override");
    configs.insert(large).expect("config");
    let mut small = ParamConfig::new("small").expect("name");
    small
        .set_override(ParamSeq(1), Expr::Num(12.0))
        .expect("override");
    small.suppress(ParamSeq(2));
    configs.insert(small).expect("config");
    builder.set_param_configs(configs).expect("configs");
    let mut database = builder.finish().expect("active design database");
    database
        .set_active_configuration(Some("small".to_string()), "test", TransactionId(1))
        .expect("active config");
    database
}

fn install_drawing(session: &CadSession, drawing: DrawingDatabase) {
    let mut controller = session.core.controller.borrow_mut();
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("the session's document")
        .drawing = Arc::new(drawing);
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

#[test]
fn designtableexport_typed_form_admits_csv_paths() {
    assert_eq!(
        normalize_command("DESIGNTABLEEXPORT"),
        Some(CommandId::Extended(
            cad_app::ExtendedCommandId::DesignTableExport
        ))
    );
    assert_eq!(
        canonical_command_name("DESIGNTABLEEXPORT"),
        Some("DESIGNTABLEEXPORT")
    );
    assert!(ARGUMENT_SELECTORS.contains(&"DESIGNTABLEEXPORT"));
    assert_eq!(
        typed_command_argument("DESIGNTABLEEXPORT a b/c.csv"),
        Some(("DESIGNTABLEEXPORT", "a b/c.csv"))
    );
    // Like BOMEXPORT, the export writes a file, never the document: it is
    // Viewer-legal and does not ask for Work mode.
    assert!(
        !CommandId::Extended(cad_app::ExtendedCommandId::DesignTableExport).requires_work_mode()
    );
    let session = session_with_resources(Rc::new(FakeResources));
    for text in ["", "a.txt", "a", "a.csv\u{0}"] {
        let error = session
            .design_table_export_argument(text, &format!("DESIGNTABLEEXPORT {text}"))
            .unwrap_err();
        assert!(
            error.contains("design-table-export.path"),
            "{text:?}: {error}"
        );
    }
}

#[test]
fn designtableexport_writes_parameters_by_configuration_and_the_base_value() {
    let (files, writes) = CapturingFiles::new();
    let session = session_with_resources(Rc::new(files));
    install_drawing(&session, design_database());
    let before = revision(&session);
    let path = PathBuf::from("/tmp/yacr-fixture/design-table.csv");
    session
        .command(&format!("DESIGNTABLEEXPORT {}", path.display()))
        .expect("the export runs");

    let captured = writes.borrow();
    assert_eq!(captured.len(), 1, "one host file write");
    assert_eq!(captured[0].0, path);
    let written_bytes = captured[0].1.len();
    let text = std::str::from_utf8(&captured[0].1).expect("the CSV is UTF-8");
    assert_eq!(
        text,
        concat!(
            "PARAMETER,\"A,B\",\"Q\"\"X\",BASE\r\n",
            "r,5,7.5,20\r\n",
            "q,10,10,10\r\n",
            "w,12.5,3,12.5\r\n",
        )
    );
    drop(captured);

    assert_eq!(revision(&session), before, "no revision bump");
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
            .any(|entry| entry.command.as_deref() == Some("DESIGNTABLEEXPORT")),
        "the successful export records its command"
    );
}

#[test]
fn designtableexport_writes_the_parameter_base_value_not_the_active_effective_value() {
    let (files, writes) = CapturingFiles::new();
    let session = session_with_resources(Rc::new(files));
    install_drawing(&session, active_override_database());
    session
        .command("DESIGNTABLEEXPORT /tmp/yacr-fixture/active-table.csv")
        .expect("the export runs");

    let captured = writes.borrow();
    let text = std::str::from_utf8(&captured[0].1).expect("the CSV is UTF-8");
    assert_eq!(
        text,
        concat!(
            "PARAMETER,large,small,BASE\r\n",
            "r,30,12,20\r\n",
            "q,10,10,10\r\n",
            "w,3,12.5,12.5\r\n",
        ),
        "BASE is the parameter's base value (r=20), not the active `small` override (r=12); \
         the suppressed q cell and q's BASE both fall back to q's base value"
    );
}

#[test]
fn designtableexport_without_named_configurations_writes_the_base_column_only() {
    let (files, writes) = CapturingFiles::new();
    let session = session_with_resources(Rc::new(files));
    install_drawing(&session, base_only_database());
    session
        .command("DESIGNTABLEEXPORT /tmp/yacr-fixture/base-table.csv")
        .expect("the export runs");
    let captured = writes.borrow();
    let text = std::str::from_utf8(&captured[0].1).expect("the CSV is UTF-8");
    assert_eq!(text, "PARAMETER,BASE\r\nr,12\r\ns,12.5\r\n");
}

#[test]
fn designtableexport_refuses_an_empty_parameter_table_and_a_closed_document() {
    let dir = temp_dir("empty");
    let path = dir.join("design-table.csv");

    // A drawing with no parameter rows has nothing to export.
    let session = session_with_resources(Rc::new(NativeFiles));
    let error = session
        .command(&format!("DESIGNTABLEEXPORT {}", path.display()))
        .expect_err("no parameters");
    assert!(
        error.contains("design-table-export.no_parameters"),
        "{error}"
    );
    assert!(!path.exists(), "a refused export creates no file");

    // No document is the parameter list's empty answer, so it takes the same
    // refusal instead of writing a header-only file.
    let session = session_without_document(Rc::new(NativeFiles));
    let error = session
        .command(&format!("DESIGNTABLEEXPORT {}", path.display()))
        .expect_err("no document");
    assert!(
        error.contains("design-table-export.no_parameters"),
        "{error}"
    );
    assert!(!path.exists(), "a refused export creates no file");
}

#[test]
fn designtableexport_uses_the_runtime_marker_without_a_filesystem() {
    let dir = temp_dir("marker");
    let path = dir.join("design-table.csv");
    let session = session_with_resources(Rc::new(FakeResources));
    install_drawing(&session, design_database());
    let error = session
        .command(&format!("DESIGNTABLEEXPORT {}", path.display()))
        .expect_err("no filesystem");
    assert!(
        error.contains("unsupported-runtime: design-table-export"),
        "{error}"
    );
    assert!(!path.exists());
}

#[test]
fn designtableexport_maps_a_platform_write_failure() {
    let session = session_with_resources(Rc::new(FailingFiles));
    install_drawing(&session, design_database());
    let error = session
        .command("DESIGNTABLEEXPORT /tmp/yacr-fixture/design-table.csv")
        .expect_err("the platform refused the write");
    assert!(
        error.contains("design-table-export.write_failed"),
        "{error}"
    );
    assert!(error.contains("disk full"), "{error}");
    assert!(
        !error.contains("unsupported-runtime"),
        "a failed write is not reported as a missing filesystem: {error}"
    );
}

#[test]
fn designtableexport_bare_line_writes_nothing() {
    let (files, writes) = CapturingFiles::new();
    let session = session_with_resources(Rc::new(files));
    install_drawing(&session, design_database());
    // A bare selector carries no destination path; like bare BOMEXPORT it is
    // not an export through the typed argument funnel.
    assert!(session.command("DESIGNTABLEEXPORT").is_err());
    assert!(writes.borrow().is_empty(), "a bare line writes no file");
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock after epoch")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "yacr-designtableexport-{label}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}
