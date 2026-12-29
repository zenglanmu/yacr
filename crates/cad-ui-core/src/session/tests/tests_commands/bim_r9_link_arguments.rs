//! `LINKIFC <path.ifc>` / `LINKIFCMODEL <path.ifc>` /
//! `LINKREVIT <path.rvt|rte>` / `LINKREVITMODEL <path.rvt|rte>`: the typed
//! single-path grammar, the host file read and the Work-only admission.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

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

fn status_line(session: &CadSession) -> String {
    match session.core.last_status() {
        Some(StatusMessage::ExternalText(line)) => line,
        other => panic!("expected the link status line, got {other:?}"),
    }
}

#[test]
fn the_link_selectors_are_canonical_argument_forms_and_work_only() {
    for (selector, id) in [
        (
            "LINKIFC",
            CommandId::Extended(cad_app::ExtendedCommandId::LinkIfc),
        ),
        (
            "LINKIFCMODEL",
            CommandId::Extended(cad_app::ExtendedCommandId::LinkIfcModel),
        ),
        (
            "LINKREVIT",
            CommandId::Extended(cad_app::ExtendedCommandId::LinkRevit),
        ),
        (
            "LINKREVITMODEL",
            CommandId::Extended(cad_app::ExtendedCommandId::LinkRevitModel),
        ),
    ] {
        assert_eq!(normalize_command(selector), Some(id), "{selector}");
        assert_eq!(
            canonical_command_name(selector),
            Some(selector),
            "{selector}"
        );
        assert!(
            ARGUMENT_SELECTORS.contains(&selector),
            "{selector}: selector is admitted for typed arguments"
        );
        assert!(
            typed_command_argument(selector).is_none(),
            "{selector}: a bare selector has no argument split"
        );
        assert!(id.requires_work_mode(), "{selector}: Work-only");
        assert_eq!(
            cad_app::ExtendedCommandId::ALL
                .iter()
                .filter(|&&variant| variant.selector() == selector)
                .count(),
            1,
            "{selector}: exactly one extended variant"
        );
    }
    assert_eq!(
        typed_command_argument("LINKIFC /tmp/Model A.ifc"),
        Some(("LINKIFC", "/tmp/Model A.ifc"))
    );
    assert_eq!(
        typed_command_argument("linkifcmodel C:\\Work\\Model B.IFC"),
        Some(("LINKIFCMODEL", "C:\\Work\\Model B.IFC"))
    );
    assert_eq!(
        typed_command_argument("LINKREVIT /tmp/Model C.rvt"),
        Some(("LINKREVIT", "/tmp/Model C.rvt"))
    );
    assert_eq!(
        typed_command_argument("LINKREVITMODEL /tmp/Model D.RTE"),
        Some(("LINKREVITMODEL", "/tmp/Model D.RTE"))
    );
}

#[test]
fn link_parsers_enforce_the_ifc_and_revit_extensions() {
    use crate::session::link_model::{
        parse_link_ifc_argument, parse_link_ifc_model_argument, parse_link_revit_argument,
        parse_link_revit_model_argument,
    };
    for parser in [
        parse_link_ifc_argument as fn(&str) -> Option<String>,
        parse_link_ifc_model_argument,
    ] {
        for ok in [
            "model.ifc",
            "  /tmp/My Model.IFC  ",
            "C:\\Work\\Building.Ifc",
            "a b/c.ifc",
        ] {
            assert!(parser(ok).is_some(), "{ok:?}");
        }
        assert_eq!(
            parser("  /tmp/My Model.IFC  ").as_deref(),
            Some("/tmp/My Model.IFC")
        );
        for bad in [
            "",
            "   ",
            "model.rvt",
            "model",
            "model.ifc.bak",
            "a\nb.ifc",
            "a\u{0}.ifc",
            ".ifc",
            "model.ifc Type",
        ] {
            assert_eq!(parser(bad), None, "{bad:?}");
        }
    }
    for parser in [
        parse_link_revit_argument as fn(&str) -> Option<String>,
        parse_link_revit_model_argument,
    ] {
        for ok in [
            "model.rvt",
            "  /tmp/My Model.RVT  ",
            "C:\\Work\\Door.rte",
            "a b/c.Rte",
        ] {
            assert!(parser(ok).is_some(), "{ok:?}");
        }
        assert_eq!(
            parser("C:\\Work\\Door.rte").as_deref(),
            Some("C:\\Work\\Door.rte")
        );
        for bad in [
            "",
            "   ",
            "model.ifc",
            "model",
            "model.rvt.bak",
            "a\nb.rvt",
            "a\u{0}.rte",
            "model.rvt Type",
        ] {
            assert_eq!(parser(bad), None, "{bad:?}");
        }
    }
}

#[test]
fn link_commands_refuse_bare_bad_paths_and_a_carrier_without_a_filesystem() {
    let session = session_with_resources(Rc::new(FakeResources));
    for (command, marker) in [
        ("LINKIFC", "linkifc.payload"),
        ("LINKIFCMODEL", "linkifc.payload"),
        ("LINKREVIT", "linkrevit.payload"),
        ("LINKREVITMODEL", "linkrevit.payload"),
    ] {
        let error = session.command(command).expect_err("a bare selector");
        assert!(error.contains(marker), "{command}: {error}");
    }
    for (command, bad) in [
        ("LINKIFC", "table.rvt"),
        ("LINKIFCMODEL", "table.txt"),
        ("LINKREVIT", "table.ifc"),
        ("LINKREVITMODEL", "table"),
    ] {
        let text = format!("{command} {bad}");
        let error = session.command(&text).expect_err(&text);
        assert!(error.contains("link.path"), "{text}: {error}");
        assert_eq!(status_line(&session), error, "{text}");
    }
    for (command, path) in [
        ("LINKIFC", "/tmp/yacr-fixture/Model A.ifc"),
        ("LINKIFCMODEL", "/tmp/yacr-fixture/Model B.ifc"),
        ("LINKREVIT", "/tmp/yacr-fixture/Model C.rvt"),
        ("LINKREVITMODEL", "/tmp/yacr-fixture/Model D.rte"),
    ] {
        let text = format!("{command} {path}");
        let error = session.command(&text).expect_err(&text);
        assert!(
            error.contains("unsupported-runtime: link"),
            "{text}: {error}"
        );
        assert_eq!(status_line(&session), error, "{text}");
    }
}

#[test]
fn link_commands_refuse_missing_files_and_viewer_mode() {
    let (files, _store) = store();
    let session = session_with_resources(Rc::new(files));
    for (command, path) in [
        ("LINKIFC", "/tmp/yacr-fixture/missing.ifc"),
        ("LINKIFCMODEL", "/tmp/yacr-fixture/missing2.ifc"),
        ("LINKREVIT", "/tmp/yacr-fixture/missing.rvt"),
        ("LINKREVITMODEL", "/tmp/yacr-fixture/missing.rte"),
    ] {
        let text = format!("{command} {path}");
        let error = session.command(&text).expect_err(&text);
        assert!(error.contains("link.read"), "{text}: {error}");
        assert!(error.contains(path), "{text}: {error}");
        assert_eq!(status_line(&session), error, "{text}");
    }

    let (files, store) = store();
    let session = session_with_resources(Rc::new(files));
    let path = put(&store, "/tmp/yacr-fixture/Viewer.ifc", b"ISO-10303-21;");
    session
        .core
        .controller
        .borrow_mut()
        .set_mode(cad_app::AppMode::Viewer)
        .expect("switch to Viewer");
    let error = session
        .command(&format!("LINKIFC {}", path.display()))
        .expect_err("Viewer mode refuses the link write");
    assert!(error.contains("PermissionDenied"), "{error}");
}

#[test]
fn link_commands_read_host_bytes_and_reach_the_command_layer() {
    let (files, store) = store();
    let session = session_with_resources(Rc::new(files));
    for (command, path, bytes) in [
        (
            "LINKIFC",
            "/tmp/yacr-fixture/Model A.IFC",
            b"ISO-10303-21;\n".as_slice(),
        ),
        (
            "LINKIFCMODEL",
            "/tmp/yacr-fixture/Model B.ifc",
            b"ISO-10303-21;\n".as_slice(),
        ),
        (
            "LINKREVIT",
            "/tmp/yacr-fixture/Model C.RVT",
            b"not a compound file".as_slice(),
        ),
        (
            "LINKREVITMODEL",
            "/tmp/yacr-fixture/Model D.rte",
            b"not a compound file".as_slice(),
        ),
    ] {
        let stored = put(&store, path, bytes);
        let text = format!("{command} {}", stored.display());
        match session.command(&text) {
            Ok(()) => {
                let status = status_line(&session);
                assert!(status.contains(command), "{text}: {status}");
                assert!(
                    status.contains(&stored.display().to_string()),
                    "{text}: {status}"
                );
                assert!(
                    session
                        .snapshot(None, None, 0)
                        .command_log
                        .iter()
                        .any(|entry| entry.command.as_deref() == Some(command)),
                    "{text}: the command log records the link selector"
                );
            }
            Err(error) => {
                // The host read succeeded, so the refusal must come from the
                // command layer (parse/link write), never from the session
                // grammar, the host read or a missing filesystem.
                assert!(!error.contains("link.path"), "{text}: {error}");
                assert!(!error.contains("link.read"), "{text}: {error}");
                assert!(
                    !error.contains("unsupported-runtime: link ("),
                    "{text}: {error}"
                );
                assert_eq!(status_line(&session), error, "{text}");
            }
        }
    }
}
