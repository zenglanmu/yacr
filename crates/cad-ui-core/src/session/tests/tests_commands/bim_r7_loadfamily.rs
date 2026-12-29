//! `LOADFAMILY <path.rfa>` / `LOADFAMILYTYPE <path.rfa> <type-name>`: the typed
//! path grammar, the host file read and the one-revision BIM definition import.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use cad_db::DrawingDatabase;
use cad_domain::Revision;
use cad_engine::render::RenderSessionHandle;
use cad_host::{HostCore, HostResources};
use cad_platform::NamedFileError;

use super::super::super::*;
use super::super::test_support::*;

#[derive(Clone)]
struct MemoryFiles {
    files: Rc<RefCell<HashMap<PathBuf, Vec<u8>>>>,
}

impl HostResources for MemoryFiles {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn read_named_file(&self, path: &Path) -> Result<Arc<[u8]>, NamedFileError> {
        self.files
            .borrow()
            .get(path)
            .map(|bytes| Arc::from(bytes.as_slice()))
            .ok_or_else(|| NamedFileError::Missing("no such file".to_string()))
    }
}

type Store = Rc<RefCell<HashMap<PathBuf, Vec<u8>>>>;

fn store() -> (MemoryFiles, Store) {
    let files: Store = Rc::new(RefCell::new(HashMap::new()));
    (
        MemoryFiles {
            files: files.clone(),
        },
        files,
    )
}

fn put(store: &Store, path: &str, bytes: &[u8]) -> PathBuf {
    let path = PathBuf::from(path);
    store.borrow_mut().insert(path.clone(), bytes.to_vec());
    path
}

fn session_with_resources(resources: Rc<dyn HostResources>) -> CadSession {
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.resources = resources;
    session_with_platform(host_platform)
}

fn fixture_bytes(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/rvt")
        .join(name);
    std::fs::read(path).expect("RVT fixture is committed")
}

fn drawing(session: &CadSession) -> Arc<DrawingDatabase> {
    session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("a drawing is open")
}

fn revision(session: &CadSession) -> Revision {
    drawing(session).revision()
}

fn undo_depth(session: &CadSession) -> usize {
    let controller = session.core.controller.borrow();
    controller
        .application
        .history
        .get(&controller.document_id)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn status_line(session: &CadSession) -> String {
    match session.core.last_status() {
        Some(StatusMessage::ExternalText(line)) => line,
        other => panic!("expected the family status line, got {other:?}"),
    }
}

#[test]
fn loadfamily_typed_forms_are_admitted_and_work_only() {
    assert_eq!(
        normalize_command("LOADFAMILY"),
        Some(CommandId::Extended(cad_app::ExtendedCommandId::LoadFamily))
    );
    assert_eq!(
        normalize_command("LOADFAMILYTYPE"),
        Some(CommandId::Extended(
            cad_app::ExtendedCommandId::LoadFamilyType
        ))
    );
    assert_eq!(canonical_command_name("LOADFAMILY"), Some("LOADFAMILY"));
    assert_eq!(
        canonical_command_name("LOADFAMILYTYPE"),
        Some("LOADFAMILYTYPE")
    );
    assert!(ARGUMENT_SELECTORS.contains(&"LOADFAMILY"));
    assert!(ARGUMENT_SELECTORS.contains(&"LOADFAMILYTYPE"));
    assert_eq!(
        typed_command_argument("LOADFAMILY /tmp/My Family.rfa"),
        Some(("LOADFAMILY", "/tmp/My Family.rfa"))
    );
    assert_eq!(
        typed_command_argument("LOADFAMILYTYPE /tmp/My Family.rfa Type One"),
        Some(("LOADFAMILYTYPE", "/tmp/My Family.rfa Type One"))
    );
    assert!(CommandId::Extended(cad_app::ExtendedCommandId::LoadFamily).requires_work_mode());
    assert!(CommandId::Extended(cad_app::ExtendedCommandId::LoadFamilyType).requires_work_mode());
}

#[test]
fn loadfamily_parsers_enforce_the_rfa_rft_grammar_and_two_part_split() {
    use crate::session::load_family::{
        parse_load_family_argument, parse_load_family_type_argument,
    };
    assert_eq!(
        parse_load_family_argument("  /tmp/My Family.RFA  ").as_deref(),
        Some("/tmp/My Family.RFA")
    );
    assert_eq!(
        parse_load_family_argument("C:\\Work\\Door.rft").as_deref(),
        Some("C:\\Work\\Door.rft")
    );
    for bad in ["", "   ", "family.rvt", "family", "a.rfa\u{0}", "a\nb.rfa"] {
        assert_eq!(parse_load_family_argument(bad), None, "{bad:?}");
    }
    assert_eq!(
        parse_load_family_type_argument("/tmp/My Family.rfa 600 x 2100mm"),
        Some(("/tmp/My Family.rfa".to_string(), "600 x 2100mm".to_string()))
    );
    assert_eq!(
        parse_load_family_type_argument("Door.rft Type A"),
        Some(("Door.rft".to_string(), "Type A".to_string()))
    );
    for bad in [
        "",
        "family.rfa",
        "family.rfa ",
        "family.txt Type",
        "Type family.rfa",
        "family.rfa Type\u{0}",
    ] {
        assert_eq!(parse_load_family_type_argument(bad), None, "{bad:?}");
    }
}

#[test]
fn loadfamily_loads_the_partatom_types_and_projects_them_into_bim_families() {
    let (files, store) = store();
    let session = session_with_resources(Rc::new(files));
    let path = put(
        &store,
        "/tmp/yacr-fixture/Family A.rfa",
        &fixture_bytes("synthetic-family.rfa"),
    );
    let before_revision = revision(&session);
    let before_undo = undo_depth(&session);
    session
        .command(&format!("LOADFAMILY {}", path.display()))
        .expect("the family loads");
    assert_eq!(
        revision(&session),
        Revision(before_revision.0 + 1),
        "one revision"
    );
    assert_eq!(undo_depth(&session), before_undo + 1, "one undo step");
    {
        let drawing = drawing(&session);
        assert!(drawing
            .bim_definition("type:rvt-family:Family A:Type A")
            .is_some());
        assert!(drawing
            .bim_definition("type:rvt-family:Family A:Type B")
            .is_some());
        assert_eq!(drawing.bim_definitions().len(), 2);
    }
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.bim_families.len(), 1, "one family group");
    let family = &status.bim_families[0];
    assert_eq!(family.name, "Family A");
    assert_eq!(family.source, "rvt");
    assert_eq!(family.category.as_deref(), Some("Doors"));
    assert_eq!(
        family
            .types
            .iter()
            .map(|row| row.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Type A", "Type B"]
    );
    let type_a = &family.types[0];
    assert_eq!(type_a.id, "type:rvt-family:Family A:Type A");
    assert_eq!(type_a.class.as_deref(), Some("FamilyType"));
    assert_eq!(type_a.source, "rvt");
    assert_eq!(type_a.instance_count, 0);
    assert!(
        type_a
            .parameters
            .iter()
            .any(|parameter| parameter.group == "Revit Type Parameters"
                && parameter.name == "W"
                && parameter.value == "800.00"),
        "{:?}",
        type_a.parameters
    );
    let line = status_line(&session);
    assert!(line.contains("LOADFAMILY"), "{line}");
    assert!(line.contains(&path.display().to_string()), "{line}");
    assert!(
        session
            .snapshot(None, None, 0)
            .command_log
            .iter()
            .any(|entry| entry.command.as_deref() == Some("LOADFAMILY")),
        "the successful load records its command"
    );
}

#[test]
fn loadfamilytype_writes_only_the_named_type() {
    let (files, store) = store();
    let session = session_with_resources(Rc::new(files));
    let path = put(
        &store,
        "/tmp/yacr-fixture/Family A.rfa",
        &fixture_bytes("synthetic-family.rfa"),
    );
    session
        .command(&format!("LOADFAMILYTYPE {} Type B", path.display()))
        .expect("the one type loads");
    let drawing = drawing(&session);
    assert_eq!(drawing.bim_definitions().len(), 1);
    assert!(drawing
        .bim_definition("type:rvt-family:Family A:Type B")
        .is_some());
    assert!(drawing
        .bim_definition("type:rvt-family:Family A:Type A")
        .is_none());
}

#[test]
fn loadfamily_refuses_bad_grammar_reads_parses_empty_types_and_missing_types_without_writes() {
    let (files, store) = store();
    let session = session_with_resources(Rc::new(files));
    let family = put(
        &store,
        "/tmp/yacr-fixture/Family A.rfa",
        &fixture_bytes("synthetic-family.rfa"),
    );
    let empty = put(
        &store,
        "/tmp/yacr-fixture/Empty.rfa",
        &fixture_bytes("upstream-metadata-scaffold-2024-no-geometry.rvt"),
    );
    let bad = put(&store, "/tmp/yacr-fixture/Bad.rfa", b"not an OLE container");
    let before_revision = revision(&session);
    let before_undo = undo_depth(&session);
    let before_table = drawing(&session).bim_definitions().clone();

    for (text, marker) in [
        ("LOADFAMILY".to_string(), "loadfamily.payload"),
        ("LOADFAMILY table.txt".to_string(), "loadfamily.path"),
        ("LOADFAMILY table.rvt".to_string(), "loadfamily.path"),
        ("LOADFAMILYTYPE table.rfa".to_string(), "loadfamily.path"),
        (
            "LOADFAMILY /tmp/yacr-fixture/missing.rfa".to_string(),
            "loadfamily.read",
        ),
        (format!("LOADFAMILY {}", bad.display()), "loadfamily.parse"),
        (
            format!("LOADFAMILY {}", empty.display()),
            "loadfamily.empty",
        ),
        (
            format!("LOADFAMILYTYPE {} Type C", family.display()),
            "loadfamily.type_missing",
        ),
    ] {
        let error = session.command(&text).expect_err(&text);
        assert!(error.contains(marker), "{text}: {error}");
        assert_eq!(revision(&session), before_revision, "{text}: no revision");
        assert_eq!(undo_depth(&session), before_undo, "{text}: no undo");
        assert_eq!(
            drawing(&session).bim_definitions(),
            &before_table,
            "{text}: zero writes"
        );
    }
}

#[test]
fn loadfamily_refuses_a_carrier_without_a_filesystem_and_viewer_mode() {
    let session = session_with_resources(Rc::new(FakeResources));
    let error = session
        .command("LOADFAMILY /tmp/yacr-fixture/Family A.rfa")
        .expect_err("no filesystem");
    assert!(error.contains("unsupported-runtime: loadfamily"), "{error}");

    let (files, store) = store();
    let session = session_with_resources(Rc::new(files));
    let path = put(
        &store,
        "/tmp/yacr-fixture/Family A.rfa",
        &fixture_bytes("synthetic-family.rfa"),
    );
    let before_revision = revision(&session);
    let before_undo = undo_depth(&session);
    session
        .core
        .controller
        .borrow_mut()
        .set_mode(cad_app::AppMode::Viewer)
        .expect("switch to Viewer");
    let error = session
        .command(&format!("LOADFAMILY {}", path.display()))
        .expect_err("Viewer mode refuses the definition write");
    assert!(error.contains("PermissionDenied"), "{error}");
    assert_eq!(revision(&session), before_revision);
    assert_eq!(undo_depth(&session), before_undo);
}
