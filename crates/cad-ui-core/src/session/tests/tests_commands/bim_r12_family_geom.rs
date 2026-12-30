//! `LOADFAMILYGEOM <path.rfa|.rvt>`: the typed single-path grammar, the host
//! file read, the Work-only admission and the fixture-backed geometry refusal.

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
        other => panic!("expected the family-geometry status line, got {other:?}"),
    }
}

#[test]
fn loadfamilygeom_is_a_canonical_argument_form_and_work_only() {
    let id = CommandId::Extended(cad_app::ExtendedCommandId::LoadFamilyGeom);
    assert_eq!(normalize_command("LOADFAMILYGEOM"), Some(id));
    assert_eq!(
        canonical_command_name("LOADFAMILYGEOM"),
        Some("LOADFAMILYGEOM")
    );
    assert!(
        ARGUMENT_SELECTORS.contains(&"LOADFAMILYGEOM"),
        "the selector is admitted for typed arguments"
    );
    assert!(
        typed_command_argument("LOADFAMILYGEOM").is_none(),
        "a bare selector has no argument split"
    );
    assert!(id.requires_work_mode(), "Work-only");
    assert_eq!(
        cad_app::ExtendedCommandId::ALL
            .iter()
            .filter(|&&variant| variant.selector() == "LOADFAMILYGEOM")
            .count(),
        1,
        "exactly one extended variant"
    );
    assert_eq!(
        typed_command_argument("LOADFAMILYGEOM /tmp/My Family.rfa"),
        Some(("LOADFAMILYGEOM", "/tmp/My Family.rfa"))
    );
    assert_eq!(
        typed_command_argument("loadfamilygeom C:\\Work\\Door.Rvt"),
        Some(("LOADFAMILYGEOM", "C:\\Work\\Door.Rvt"))
    );
}

#[test]
fn loadfamilygeom_parser_enforces_the_rfa_rvt_grammar() {
    use crate::session::load_family_geom::parse_load_family_geom_argument;
    assert_eq!(
        parse_load_family_geom_argument("  /tmp/My Family.RFA  ").as_deref(),
        Some("/tmp/My Family.RFA")
    );
    assert_eq!(
        parse_load_family_geom_argument("C:\\Work\\Door.rvt").as_deref(),
        Some("C:\\Work\\Door.rvt")
    );
    assert_eq!(
        parse_load_family_geom_argument("a b/c.Rvt").as_deref(),
        Some("a b/c.Rvt")
    );
    for bad in [
        "",
        "   ",
        "family.rft",
        "family.ifc",
        "family",
        "family.rfa.bak",
        "a\nb.rfa",
        "a\u{0}.rvt",
        ".rfa",
        ".rvt",
    ] {
        assert_eq!(parse_load_family_geom_argument(bad), None, "{bad:?}");
    }
}

#[test]
fn loadfamilygeom_refuses_bare_bad_paths_missing_files_and_a_carrier_without_a_filesystem() {
    let session = session_with_resources(Rc::new(FakeResources));
    let error = session
        .command("LOADFAMILYGEOM")
        .expect_err("a bare selector");
    assert!(error.contains("loadfamilygeom.payload"), "{error}");
    for bad in [
        "LOADFAMILYGEOM table.ifc",
        "LOADFAMILYGEOM table.rft",
        "LOADFAMILYGEOM table",
        "LOADFAMILYGEOM bad\nname.rfa",
    ] {
        let error = session.command(bad).expect_err(bad);
        assert!(error.contains("loadfamilygeom.path"), "{bad}: {error}");
        assert_eq!(status_line(&session), error, "{bad}");
    }
    for path in [
        "/tmp/yacr-fixture/Model A.rfa",
        "/tmp/yacr-fixture/Model B.rvt",
    ] {
        let text = format!("LOADFAMILYGEOM {path}");
        let error = session.command(&text).expect_err(&text);
        assert!(
            error.contains("unsupported-runtime: loadfamilygeom"),
            "{text}: {error}"
        );
        assert_eq!(status_line(&session), error, "{text}");
    }

    let (files, _store) = store();
    let session = session_with_resources(Rc::new(files));
    for path in [
        "/tmp/yacr-fixture/missing.rfa",
        "/tmp/yacr-fixture/missing.rvt",
    ] {
        let text = format!("LOADFAMILYGEOM {path}");
        let error = session.command(&text).expect_err(&text);
        assert!(error.contains("loadfamilygeom.read"), "{text}: {error}");
        assert!(error.contains(path), "{text}: {error}");
        assert_eq!(status_line(&session), error, "{text}");
    }
}

#[test]
fn loadfamilygeom_refuses_viewer_mode() {
    let (files, store) = store();
    let session = session_with_resources(Rc::new(files));
    let path = put(
        &store,
        "/tmp/yacr-fixture/Viewer.rfa",
        &fixture_bytes("synthetic-family.rfa"),
    );
    session
        .core
        .controller
        .borrow_mut()
        .set_mode(cad_app::AppMode::Viewer)
        .expect("switch to Viewer");
    let error = session
        .command(&format!("LOADFAMILYGEOM {}", path.display()))
        .expect_err("Viewer mode refuses the family geometry write");
    assert!(error.contains("PermissionDenied"), "{error}");
}

#[test]
fn loadfamilygeom_reads_host_bytes_and_refuses_geometry_less_fixtures_without_writing() {
    let (files, store) = store();
    let session = session_with_resources(Rc::new(files));
    for (name, fixture, marker, detail) in [
        (
            "Family A R12.rfa",
            "synthetic-family.rfa",
            "loadfamilygeom.no_geometry",
            "import.rvt.family_metadata_only",
        ),
        (
            "Scaffold 2024.rvt",
            "upstream-metadata-scaffold-2024-no-geometry.rvt",
            "loadfamilygeom.import",
            "import.rvt.no_geometry",
        ),
    ] {
        let path = put(
            &store,
            &format!("/tmp/yacr-fixture/{name}"),
            &fixture_bytes(fixture),
        );
        let before_revision = revision(&session);
        let before_undo = undo_depth(&session);
        let before_entities = drawing(&session).entities().count();
        let before_blocks = drawing(&session).blocks().count();
        let before_layers = drawing(&session).layers().count();
        let before_xrefs = drawing(&session).external_references().count();
        let text = format!("LOADFAMILYGEOM {}", path.display());
        let error = session.command(&text).expect_err(&text);
        assert!(error.contains(marker), "{text}: {error}");
        assert!(error.contains(detail), "{text}: {error}");
        assert_eq!(status_line(&session), error, "{text}");
        assert_eq!(revision(&session), before_revision, "{text}: no revision");
        assert_eq!(undo_depth(&session), before_undo, "{text}: no undo step");
        assert_eq!(
            drawing(&session).entities().count(),
            before_entities,
            "{text}: no entity row"
        );
        assert_eq!(
            drawing(&session).blocks().count(),
            before_blocks,
            "{text}: no block row"
        );
        assert_eq!(
            drawing(&session).layers().count(),
            before_layers,
            "{text}: no layer row"
        );
        assert_eq!(
            drawing(&session).external_references().count(),
            before_xrefs,
            "{text}: no xref row"
        );
    }
}
