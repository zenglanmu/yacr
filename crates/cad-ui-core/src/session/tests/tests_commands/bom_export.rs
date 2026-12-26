//! `BOMEXPORT <path.csv>`: the active sheet BOM written through the host file
//! channel. The CSV is a pure derivation of the stored rows; the drawing is
//! never modified.

use std::path::{Path, PathBuf};

use cad_app::{BomColumn, BomDerivedColumn, BomRow, DrawingBomTable};
use cad_domain::{LayoutId, SpaceId};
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

fn session_with_resources(resources: Rc<dyn HostResources>) -> CadSession {
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.resources = resources;
    session_with_platform(host_platform)
}

fn session_with_bom(resources: Rc<dyn HostResources>) -> CadSession {
    let session = session_with_resources(resources);
    {
        let mut controller = session.core.controller.borrow_mut();
        controller.session.active_space = SpaceId::Paper(LayoutId(1));
        controller.session.drawing_bom.push(
            DrawingBomTable::new(
                LayoutId(1),
                vec![BomRow {
                    item: 1,
                    part: "A".into(),
                    quantity: 2,
                    values: Default::default(),
                }],
            )
            .expect("BOM fixture"),
        );
    }
    session
}

fn session_with_rollup_bom(resources: Rc<dyn HostResources>) -> CadSession {
    let session = session_with_resources(resources);
    {
        let mut controller = session.core.controller.borrow_mut();
        controller.session.active_space = SpaceId::Paper(LayoutId(3));
        controller.session.bom_columns.push(BomColumn {
            key: "WEIGHT".into(),
            header: "WEIGHT".into(),
        });
        controller.session.bom_derived.push(BomDerivedColumn {
            key: "TOTAL".into(),
            header: "TOTAL".into(),
            source: "WEIGHT".into(),
        });
        let mut values = std::collections::BTreeMap::new();
        values.insert("WEIGHT".to_string(), "2.5".to_string());
        let mut table = DrawingBomTable::new(
            LayoutId(3),
            vec![
                BomRow {
                    item: 1,
                    part: "A".into(),
                    quantity: 2,
                    values,
                },
                BomRow {
                    item: 2,
                    part: "B".into(),
                    quantity: 1,
                    values: Default::default(),
                },
            ],
        )
        .expect("roll-up BOM fixture");
        table.rollup = true;
        table.sources = vec![LayoutId(1)];
        controller.session.drawing_bom.push(table);
    }
    session
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock after epoch")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "yacr-bomexport-{label}-{}-{nanos}",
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

#[test]
fn bomexport_typed_form_admits_csv_paths() {
    assert_eq!(
        normalize_command("BOMEXPORT"),
        Some(CommandId::Extended(cad_app::ExtendedCommandId::BomExport))
    );
    assert!(ARGUMENT_SELECTORS.contains(&"BOMEXPORT"));
    assert_eq!(
        typed_command_argument("BOMEXPORT a b/c.csv"),
        Some(("BOMEXPORT", "a b/c.csv"))
    );
    let session = session_with_resources(Rc::new(FakeResources));
    for text in ["", "a.txt", "a", "a.csv\u{0}"] {
        let error = session
            .bom_export_argument(text, &format!("BOMEXPORT {text}"))
            .unwrap_err();
        assert!(error.contains("bomexport.path"), "{text:?}: {error}");
    }
}

#[test]
fn bomexport_writes_the_active_sheet_bom_and_does_not_touch_the_drawing() {
    let dir = temp_dir("ok");
    let path = dir.join("bom.csv");
    let session = session_with_bom(Rc::new(NativeFiles));
    let before = revision(&session);
    session
        .command(&format!("BOMEXPORT {}", path.display()))
        .expect("the export runs");
    let text = std::fs::read_to_string(&path).expect("the file exists");
    assert_eq!(text, "ITEM,PART,QTY\r\n1,A,2\r\n");
    assert_eq!(revision(&session), before, "no revision bump");
}

#[test]
fn bomexport_rollup_rows_include_extra_and_derived_columns() {
    let dir = temp_dir("rollup");
    let path = dir.join("rollup.csv");
    let session = session_with_rollup_bom(Rc::new(NativeFiles));
    let before = revision(&session);
    session
        .command(&format!("BOMEXPORT {}", path.display()))
        .expect("the roll-up export runs");
    let text = std::fs::read_to_string(&path).expect("the file exists");
    assert_eq!(
        text,
        "ITEM,PART,QTY,WEIGHT,TOTAL\r\n1,A,2,2.5,5.00\r\n2,B,1,,\r\n"
    );
    assert_eq!(revision(&session), before, "no revision bump");
}

#[test]
fn bomexport_refuses_model_space_and_a_missing_bom() {
    let dir = temp_dir("refuse");
    let path = dir.join("bom.csv");
    let session = session_with_resources(Rc::new(NativeFiles));
    let error = session
        .command(&format!("BOMEXPORT {}", path.display()))
        .expect_err("model space");
    assert!(error.contains("bomexport.no_sheet"), "{error}");

    let session = session_with_resources(Rc::new(NativeFiles));
    {
        let mut controller = session.core.controller.borrow_mut();
        controller.session.active_space = SpaceId::Paper(LayoutId(1));
    }
    let error = session
        .command(&format!("BOMEXPORT {}", path.display()))
        .expect_err("no BOM");
    assert!(error.contains("bomexport.no_bom"), "{error}");
    assert!(!path.exists(), "a refused export creates no file");
}

#[test]
fn bomexport_uses_the_runtime_marker_without_a_filesystem() {
    let dir = temp_dir("marker");
    let path = dir.join("bom.csv");
    let session = session_with_bom(Rc::new(FakeResources));
    let error = session
        .command(&format!("BOMEXPORT {}", path.display()))
        .expect_err("no filesystem");
    assert!(error.contains("unsupported-runtime: bom-export"), "{error}");
    assert!(!path.exists());
}
