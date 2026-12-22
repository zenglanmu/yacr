//! `EXPORTPDF <path.pdf>`: every non-empty paper layout becomes one page of a
//! multi-page PDF written through the host file channel. The drawing is never
//! modified; every refusal writes nothing.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use cad_engine::protocol::StatusMessage;
use cad_engine::render::RenderSessionHandle;
use cad_host::{HostCore, HostResources};
use cad_platform::NamedFileError;

use super::super::super::*;
use super::super::test_support::*;
use crate::session::exportpdf::parse_exportpdf_argument;

/// A strategy that serves a real filesystem through the platform carrier.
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

/// A strategy whose write always fails, so the failure path can be observed
/// without touching an existing target.
struct RefusingFiles;

impl HostResources for RefusingFiles {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn write_named_file(&self, _path: &Path, _bytes: &[u8]) -> Result<(), NamedFileError> {
        Err(NamedFileError::Unreadable(
            "simulated write failure".to_string(),
        ))
    }
}

fn session_with_resources(resources: Rc<dyn HostResources>) -> CadSession {
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.resources = resources;
    session_with_platform(host_platform)
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock after epoch")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "yacr-exportpdf-{label}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn point(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

fn paper_line(id: u128, layout: u128, layer: u128, y: f64) -> cad_db::DbEntity {
    cad_db::DbEntity {
        object: cad_db::DbObject {
            id: cad_domain::ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: cad_domain::Revision(0),
            source_handle: None,
        },
        id: cad_domain::EntityId(id),
        layer: cad_domain::LayerId(layer),
        space: cad_domain::SpaceId::Paper(cad_domain::LayoutId(layout)),
        geometry: cad_domain::SemanticGeometry::Line {
            start: point(10.0, y),
            end: point(190.0, y),
        },
        draw_order: 1,
    }
}

fn model_line(id: u128, y: f64) -> cad_db::DbEntity {
    cad_db::DbEntity {
        object: cad_db::DbObject {
            id: cad_domain::ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: cad_domain::Revision(0),
            source_handle: None,
        },
        id: cad_domain::EntityId(id),
        layer: cad_domain::LayerId(1),
        space: cad_domain::SpaceId::Model,
        geometry: cad_domain::SemanticGeometry::Line {
            start: point(20.0, y),
            end: point(30.0, y),
        },
        draw_order: 1,
    }
}

fn viewport() -> cad_db::PaperViewport {
    cad_db::PaperViewport {
        clip: vec![
            point(10.0, 10.0),
            point(90.0, 10.0),
            point(90.0, 60.0),
            point(10.0, 60.0),
        ],
        model_to_paper: cad_domain::Transform3::translation(point(0.0, 0.0)),
        completeness: cad_domain::Completeness::Complete,
        layer_overrides: std::collections::BTreeMap::new(),
        frame: None,
        source_handle: None,
        locked: false,
        hide_plot: false,
        off: false,
    }
}

fn plot_record(
    layout: u128,
    width: f64,
    height: f64,
    rotation: cad_db::PlotRotation,
) -> cad_db::PlotSettingsRecord {
    cad_db::PlotSettingsRecord {
        layout: cad_domain::LayoutId(layout),
        paper_size_name: "ISO A4".into(),
        paper_width: width,
        paper_height: height,
        margins: cad_db::PlotMargins::default(),
        rotation,
        scale_numerator: 1.0,
        scale_denominator: 1.0,
        plot_type: cad_db::PlotType::Layout,
        paper_units: cad_db::PlotPaperUnits::Millimeters,
        device_name: None,
        plot_style_sheet: None,
        page_setup_name: None,
        provenance: cad_db::PlotProvenance::Authored,
    }
}

fn install_drawing(session: &CadSession, drawing: cad_db::DrawingDatabase) {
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

/// Layout1 (A4 portrait paper line), Layout2 (A4 rotated 90 degrees paper
/// line), Empty (skipped), ViewportOnly (non-empty through its viewport), and
/// a model-space line that only appears through that viewport.
fn install_multi_sheet_drawing(session: &CadSession) {
    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    for (id, name) in [(0u128, "0"), (1, "WALLS"), (2, "GRID")] {
        builder
            .insert_layer(cad_db::Layer {
                id: cad_domain::LayerId(id),
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    for (id, name, viewports) in [
        (1u128, "Layout1", Vec::new()),
        (2, "Layout2", Vec::new()),
        (3, "Empty", Vec::new()),
        (4, "ViewportOnly", vec![viewport()]),
    ] {
        builder
            .insert_layout(cad_db::Layout {
                id: cad_domain::LayoutId(id),
                name: name.into(),
                viewports,
            })
            .unwrap();
    }
    builder
        .set_plot_settings(plot_record(1, 210.0, 297.0, cad_db::PlotRotation::None))
        .unwrap();
    builder
        .set_plot_settings(plot_record(
            2,
            210.0,
            297.0,
            cad_db::PlotRotation::Degrees90,
        ))
        .unwrap();
    builder
        .set_plot_settings(plot_record(4, 210.0, 297.0, cad_db::PlotRotation::None))
        .unwrap();
    builder.insert_entity(paper_line(101, 1, 1, 40.0)).unwrap();
    builder.insert_entity(paper_line(102, 2, 2, 60.0)).unwrap();
    builder.insert_entity(model_line(201, 20.0)).unwrap();
    install_drawing(session, builder.finish().unwrap());
}

fn drawing_revision(session: &CadSession) -> cad_domain::Revision {
    session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("a drawing is open")
        .revision()
}

fn can_undo(session: &CadSession) -> bool {
    let controller = session.core.controller.borrow();
    let document = controller.document_id;
    controller.application.can_undo(&document)
}

#[test]
fn exportpdf_argument_form_is_admitted_and_parses_a_pdf_path() {
    assert_eq!(
        normalize_command("EXPORTPDF"),
        Some(CommandId::Extended(cad_app::ExtendedCommandId::ExportPdf))
    );
    assert!(ARGUMENT_SELECTORS.contains(&"EXPORTPDF"));
    assert_eq!(
        typed_command_argument("EXPORTPDF a b/out.PDF"),
        Some(("EXPORTPDF", "a b/out.PDF"))
    );
    assert_eq!(
        parse_exportpdf_argument(" /tmp/My Sheets.PDF "),
        Some("/tmp/My Sheets.PDF".to_string())
    );
    for text in ["", "a.txt", "a", "a.pdf\u{0}"] {
        assert_eq!(parse_exportpdf_argument(text), None, "{text:?}");
    }
    let session = session_with_resources(Rc::new(FakeResources));
    for text in ["", "a.txt", "a", "a.pdf\u{0}"] {
        let error = session
            .exportpdf_argument(text, &format!("EXPORTPDF {text}"))
            .unwrap_err();
        assert!(error.contains("exportpdf.path"), "{text:?}: {error}");
    }
}

#[test]
fn exportpdf_writes_every_non_empty_paper_layout_as_pages_without_modifying_the_drawing() {
    let dir = temp_dir("ok");
    let path = dir.join("sheets.pdf");
    let session = session_with_resources(Rc::new(NativeFiles));
    install_multi_sheet_drawing(&session);
    let before = drawing_revision(&session);
    let undo_before = can_undo(&session);
    session
        .command(&format!("EXPORTPDF {}", path.display()))
        .expect("the export runs");
    let bytes = std::fs::read(&path).expect("the PDF exists");
    let text = String::from_utf8_lossy(&bytes).into_owned();
    assert!(text.starts_with("%PDF-1.4\n"), "{text}");
    assert!(
        text.contains("/Type /Pages /Kids [3 0 R 5 0 R 7 0 R] /Count 3"),
        "{text}"
    );
    assert_eq!(
        text.matches("/Type /Page /Parent 2 0 R").count(),
        3,
        "{text}"
    );
    // At 96 DPI A4 plans to 794 x 1123 px = 595.5 x 842.25 pt; the rotated
    // Layout2 swaps the two dimensions. Layout1 and ViewportOnly are portrait.
    assert_eq!(
        text.matches("/MediaBox [0 0 595.5 842.25]").count(),
        2,
        "{text}"
    );
    assert_eq!(
        text.matches("/MediaBox [0 0 842.25 595.5]").count(),
        1,
        "{text}"
    );
    // The status line reports the page count, layout names and skipped empty
    // sheet (the bare revision/drawing is untouched).
    match session.core.last_status() {
        Some(StatusMessage::ExternalText(line)) => {
            assert!(line.contains("3 page(s)"), "{line}");
            assert!(line.contains(&path.display().to_string()), "{line}");
            assert!(line.contains("Layout1, Layout2, ViewportOnly"), "{line}");
            assert!(
                line.contains("skipped 1 empty paper layout(s): Empty"),
                "{line}"
            );
            assert!(line.contains("drawing was not modified"), "{line}");
        }
        _ => panic!("expected an external status line for the export"),
    }
    assert_eq!(drawing_revision(&session), before, "no revision bump");
    assert_eq!(
        can_undo(&session),
        undo_before,
        "the export is not an undo step"
    );
    assert!(session.core.last_status().is_some());
}

#[test]
fn exportpdf_refuses_a_drawing_with_no_non_empty_paper_layout_and_writes_nothing() {
    let dir = temp_dir("nolayout");
    let path = dir.join("sheets.pdf");
    let session = session_with_resources(Rc::new(NativeFiles));
    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    builder
        .insert_layer(cad_db::Layer {
            id: cad_domain::LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layer(cad_db::Layer {
            id: cad_domain::LayerId(1),
            name: "WALLS".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(cad_db::Layout {
            id: cad_domain::LayoutId(1),
            name: "Empty".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    builder.insert_entity(model_line(201, 20.0)).unwrap();
    install_drawing(&session, builder.finish().unwrap());
    let error = session
        .command(&format!("EXPORTPDF {}", path.display()))
        .expect_err("model space and an empty sheet are not pages");
    assert!(error.contains("exportpdf.no_layout"), "{error}");
    assert!(error.contains("Empty"), "{error}");
    assert!(!path.exists(), "a refused export creates no file");
}

#[test]
fn exportpdf_refuses_without_a_filesystem_using_the_stable_runtime_marker() {
    let dir = temp_dir("browser");
    let path = dir.join("sheets.pdf");
    let session = session_with_resources(Rc::new(FakeResources));
    install_multi_sheet_drawing(&session);
    let before = drawing_revision(&session);
    let undo_before = can_undo(&session);
    let error = session
        .command(&format!("EXPORTPDF {}", path.display()))
        .expect_err("no filesystem");
    assert!(error.contains("unsupported-runtime: exportpdf"), "{error}");
    assert!(!path.exists(), "the browser writes nothing");
    assert_eq!(drawing_revision(&session), before);
    assert_eq!(can_undo(&session), undo_before);
}

#[test]
fn exportpdf_write_failure_leaves_no_file_and_the_drawing_unchanged() {
    let dir = temp_dir("writefail");
    let path = dir.join("absent").join("sheets.pdf");
    let session = session_with_resources(Rc::new(NativeFiles));
    install_multi_sheet_drawing(&session);
    let before = drawing_revision(&session);
    let undo_before = can_undo(&session);
    let error = session
        .command(&format!("EXPORTPDF {}", path.display()))
        .expect_err("the parent directory does not exist");
    assert!(error.contains("exportpdf.write_failed"), "{error}");
    assert!(!path.exists());
    assert_eq!(drawing_revision(&session), before);
    assert_eq!(can_undo(&session), undo_before);

    // A wrong extension is refused before any rendering or write.
    let wrong = dir.join("sheets.txt");
    let error = session
        .command(&format!("EXPORTPDF {}", wrong.display()))
        .expect_err("not a .pdf path");
    assert!(error.contains("exportpdf.path"), "{error}");
    assert!(!wrong.exists());
    assert_eq!(drawing_revision(&session), before);
}

#[test]
fn exportpdf_failed_write_leaves_an_existing_target_untouched() {
    let dir = temp_dir("preserve");
    let path = dir.join("sheets.pdf");
    std::fs::write(&path, b"previous bytes").expect("seed the existing target");
    let session = session_with_resources(Rc::new(RefusingFiles));
    install_multi_sheet_drawing(&session);
    let before = drawing_revision(&session);
    let error = session
        .command(&format!("EXPORTPDF {}", path.display()))
        .expect_err("the write strategy refuses");
    assert!(error.contains("exportpdf.write_failed"), "{error}");
    assert_eq!(
        std::fs::read(&path).expect("the existing target is readable"),
        b"previous bytes",
        "a failed export must not replace the existing file"
    );
    assert_eq!(drawing_revision(&session), before);
}
