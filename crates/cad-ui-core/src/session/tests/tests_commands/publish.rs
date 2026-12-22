//! `PUBLISH PDF <path.pdf> [layout...]`: the selected paper layouts become one
//! multi-page PDF through the `EXPORTPDF` renderer/write path. The drawing is
//! never modified; every refusal writes nothing and leaves an existing target
//! untouched. Bare `PUBLISH`, `-PUBLISH` and the other batch-publish forms keep
//! their named refusals.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use cad_engine::protocol::StatusMessage;
use cad_engine::render::RenderSessionHandle;
use cad_host::{HostCore, HostResources};
use cad_platform::NamedFileError;

use super::super::super::*;
use super::super::test_support::*;
use crate::session::publish::parse_publish_argument;
use crate::shell::check_command;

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
        "yacr-publish-{label}-{}-{nanos}",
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
/// line), Empty (skipped/refused when selected), ViewportOnly (non-empty
/// through its viewport), and a model-space line that only appears through that
/// viewport.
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
fn publish_pdf_argument_form_is_admitted_and_parses_the_pdf_subset() {
    // Bare PUBLISH keeps its existing CommandId (and its Wave 6 refusal).
    assert_eq!(
        normalize_command("PUBLISH"),
        Some(CommandId::Extended(cad_app::ExtendedCommandId::Publish))
    );
    assert!(normalize_command("PUBLISH PDF out.pdf").is_none());
    assert!(ARGUMENT_SELECTORS.contains(&"PUBLISH"));
    assert!(!ARGUMENT_SELECTORS.contains(&"-PUBLISH"));
    assert_eq!(
        typed_command_argument("PUBLISH PDF out.pdf Layout1"),
        Some(("PUBLISH", "PDF out.pdf Layout1"))
    );
    // The wire gate queues the canonical selector plus the typed tail, keeping
    // the path and layout spelling; bare PUBLISH and -PUBLISH stay admitted
    // names (their refusal is the command layer's).
    assert_eq!(
        check_command(
            true,
            false,
            0,
            "publish PDF /tmp/Out.PDF \"Sheet A\" Layout1"
        )
        .as_deref(),
        Ok("PUBLISH PDF /tmp/Out.PDF \"Sheet A\" Layout1")
    );
    assert_eq!(
        check_command(true, false, 0, "PUBLISH").as_deref(),
        Ok("PUBLISH")
    );
    assert_eq!(
        check_command(true, false, 0, "-PUBLISH").as_deref(),
        Ok("-PUBLISH")
    );

    let all = parse_publish_argument("PDF /tmp/out.pdf").expect("the no-layout form parses");
    match all {
        crate::session::publish::PublishArguments::Pdf { path, layouts } => {
            assert_eq!(path, "/tmp/out.pdf");
            assert!(layouts.is_empty());
        }
        other => panic!("expected the PDF form, got {other:?}"),
    }
    let quoted = parse_publish_argument("PDF \"/tmp/My Sheets.PDF\" \"Sheet A\" Layout1")
        .expect("quoted path and layout names parse");
    match quoted {
        crate::session::publish::PublishArguments::Pdf { path, layouts } => {
            assert_eq!(path, "/tmp/My Sheets.PDF");
            assert_eq!(layouts, vec!["Sheet A", "Layout1"]);
        }
        other => panic!("expected the PDF form, got {other:?}"),
    }
    match parse_publish_argument("PDF out.PDF Layout1 Layout2").expect("layout order is preserved")
    {
        crate::session::publish::PublishArguments::Pdf { layouts, .. } => {
            assert_eq!(layouts, vec!["Layout1", "Layout2"])
        }
        other => panic!("expected the PDF form, got {other:?}"),
    }
    match parse_publish_argument("DSD /tmp/list.dsd PDF /tmp/out.pdf")
        .expect("the current-drawing DSD form parses")
    {
        crate::session::publish::PublishArguments::Dsd {
            sheet_list,
            pdf_path,
        } => {
            assert_eq!(sheet_list, "/tmp/list.dsd");
            assert_eq!(pdf_path, "/tmp/out.pdf");
        }
        other => panic!("expected the DSD form, got {other:?}"),
    }

    for (text, code) in [
        ("", "publish.format"),
        ("DPI out.pdf", "publish.format"),
        ("PDF", "publish.path"),
        ("PDF out.txt", "publish.path"),
        ("PDF out.pdf \"\"", "publish.empty_layout_name"),
        ("PDF out.pdf \"unterminated", "publish.grammar"),
        ("PDF -BACKGROUND out.pdf", "publish.background.unsupported"),
        ("PDF out.pdf -BACKGROUND", "publish.background.unsupported"),
        ("PDF out.pdf -LOG", "publish.log.unsupported"),
        ("PDF out.pdf -FOO", "publish.option.unsupported"),
        ("DSD out.dsd", "publish.dsd.grammar"),
        ("DSD out.dsd PDF out.txt", "publish.path"),
        ("DSD out.txt PDF out.pdf", "publish.dsd.path"),
        ("DSD out.bp3 PDF out.pdf", "publish.bp3.unsupported"),
        ("DSD out.dsd DWF out.dwf", "publish.dwf.unsupported"),
        ("DSD out.dsd PLOTTER out.pdf", "publish.plotter.unsupported"),
        ("DSD out.dsd BMP out.bmp", "publish.dsd.grammar"),
        ("DSD out.dsd PDF out.pdf extra", "publish.dsd.grammar"),
        ("DSD out.dsd PDF out.pdf \"unterminated", "publish.grammar"),
        ("-DSD out.dsd PDF out.pdf", "publish.dsd.unsupported"),
        (
            "DSD out.dsd PDF out.pdf -BACKGROUND",
            "publish.background.unsupported",
        ),
        ("DSD out.dsd PDF out.pdf -FOO", "publish.option.unsupported"),
        ("BP3 out.bp3", "publish.bp3.unsupported"),
        ("DWF out.dwf", "publish.dwf.unsupported"),
        ("DWFX out.dwfx", "publish.dwf.unsupported"),
        ("PDF DWF", "publish.dwf.unsupported"),
        ("MULTIDOC out.pdf", "publish.multidoc.unsupported"),
        ("BACKGROUND out.pdf", "publish.background.unsupported"),
        ("PDF BACKGROUND", "publish.background.unsupported"),
        ("LOG out.log", "publish.log.unsupported"),
        ("PLOTTER out.pdf", "publish.plotter.unsupported"),
    ] {
        let error = parse_publish_argument(text).unwrap_err();
        assert!(error.contains(code), "{text:?}: {error}");
    }

    // The session's own refusal path reports the path code for the same input.
    let session = session_with_resources(Rc::new(FakeResources));
    let error = session
        .publish_argument("PDF a.txt", "PUBLISH PDF a.txt")
        .unwrap_err();
    assert!(error.contains("publish.path"), "{error}");
}

#[test]
fn publish_pdf_selected_layouts_render_in_argument_order_without_modifying_the_drawing() {
    let dir = temp_dir("order");
    let path = dir.join("selected.pdf");
    let session = session_with_resources(Rc::new(NativeFiles));
    install_multi_sheet_drawing(&session);
    let before = drawing_revision(&session);
    let undo_before = can_undo(&session);
    session
        .command(&format!("PUBLISH PDF {} Layout2 Layout1", path.display()))
        .expect("the selected publish runs");
    let bytes = std::fs::read(&path).expect("the PDF exists");
    let text = String::from_utf8_lossy(&bytes).into_owned();
    assert!(text.starts_with("%PDF-1.4\n"), "{text}");
    assert!(
        text.contains("/Type /Pages /Kids [3 0 R 5 0 R] /Count 2"),
        "{text}"
    );
    assert_eq!(
        text.matches("/Type /Page /Parent 2 0 R").count(),
        2,
        "{text}"
    );
    // Layout2 (rotated 90 degrees) is page 1 and Layout1 (portrait) is page 2.
    let rotated = text
        .find("/MediaBox [0 0 842.25 595.5]")
        .expect("Layout2 page box");
    let portrait = text
        .find("/MediaBox [0 0 595.5 842.25]")
        .expect("Layout1 page box");
    assert!(
        rotated < portrait,
        "the argument order is the page order: {text}"
    );
    match session.core.last_status() {
        Some(StatusMessage::ExternalText(line)) => {
            assert!(line.contains("2 page(s)"), "{line}");
            assert!(line.contains(&path.display().to_string()), "{line}");
            assert!(line.contains("Layout2, Layout1"), "{line}");
            assert!(line.contains("drawing was not modified"), "{line}");
        }
        _ => panic!("expected an external status line for the publish"),
    }
    assert_eq!(drawing_revision(&session), before, "no revision bump");
    assert_eq!(
        can_undo(&session),
        undo_before,
        "the publish is not an undo step"
    );

    // One selected layout through its viewport is one page.
    let single = dir.join("viewport.pdf");
    session
        .command(&format!("PUBLISH PDF {} ViewportOnly", single.display()))
        .expect("one selected viewport layout runs");
    let bytes = std::fs::read(&single).expect("the single-page PDF exists");
    let text = String::from_utf8_lossy(&bytes).into_owned();
    assert!(text.starts_with("%PDF-1.4\n"), "{text}");
    assert!(
        text.contains("/Type /Pages /Kids [3 0 R] /Count 1"),
        "{text}"
    );
    assert_eq!(
        text.matches("/Type /Page /Parent 2 0 R").count(),
        1,
        "{text}"
    );
}

#[test]
fn publish_pdf_without_layout_arguments_publishes_every_non_empty_paper_layout() {
    let dir = temp_dir("all");
    let path = dir.join("all.pdf");
    let session = session_with_resources(Rc::new(NativeFiles));
    install_multi_sheet_drawing(&session);
    let before = drawing_revision(&session);
    let undo_before = can_undo(&session);
    session
        .command(&format!("PUBLISH PDF {}", path.display()))
        .expect("the all-layout publish runs");
    let bytes = std::fs::read(&path).expect("the PDF exists");
    let text = String::from_utf8_lossy(&bytes).into_owned();
    assert!(text.starts_with("%PDF-1.4\n"), "{text}");
    assert!(
        text.contains("/Type /Pages /Kids [3 0 R 5 0 R 7 0 R] /Count 3"),
        "{text}"
    );
    match session.core.last_status() {
        Some(StatusMessage::ExternalText(line)) => {
            assert!(line.contains("3 page(s)"), "{line}");
            assert!(line.contains("Layout1, Layout2, ViewportOnly"), "{line}");
            assert!(
                line.contains("skipped 1 empty paper layout(s): Empty"),
                "{line}"
            );
            assert!(line.contains("drawing was not modified"), "{line}");
        }
        _ => panic!("expected an external status line for the publish"),
    }
    assert_eq!(drawing_revision(&session), before);
    assert_eq!(can_undo(&session), undo_before);
}

#[test]
fn publish_pdf_refuses_unknown_empty_duplicate_and_model_layouts_without_writing() {
    let dir = temp_dir("refusals");
    let path = dir.join("never.pdf");
    let session = session_with_resources(Rc::new(NativeFiles));
    install_multi_sheet_drawing(&session);
    let before = drawing_revision(&session);
    let undo_before = can_undo(&session);
    for (arguments, code) in [
        ("Nope", "publish.unknown_layout"),
        ("Empty", "publish.empty_layout"),
        ("Layout1 Layout1", "publish.duplicate_layout"),
        ("Model", "publish.model_space"),
        ("\"\"", "publish.empty_layout_name"),
        ("-BACKGROUND", "publish.background.unsupported"),
        ("-LOG", "publish.log.unsupported"),
        ("-FOO", "publish.option.unsupported"),
        ("Layout1 Nope", "publish.unknown_layout"),
    ] {
        let error = session
            .command(&format!("PUBLISH PDF {} {arguments}", path.display()))
            .expect_err("the selection is refused");
        assert!(error.contains(code), "{arguments:?}: {error}");
        assert!(
            !path.exists(),
            "a refused publish creates no file ({arguments:?})"
        );
    }
    assert_eq!(drawing_revision(&session), before);
    assert_eq!(can_undo(&session), undo_before);
}

#[test]
fn publish_pdf_refuses_a_drawing_with_no_non_empty_paper_layout_and_writes_nothing() {
    let dir = temp_dir("nolayout");
    let path = dir.join("never.pdf");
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
        .command(&format!("PUBLISH PDF {}", path.display()))
        .expect_err("model space and an empty sheet are not pages");
    assert!(error.contains("publish.no_layout"), "{error}");
    assert!(error.contains("Empty"), "{error}");
    assert!(!path.exists(), "a refused publish creates no file");
}

#[test]
fn publish_pdf_refuses_without_a_filesystem_using_the_stable_runtime_marker() {
    let dir = temp_dir("browser");
    let path = dir.join("never.pdf");
    let session = session_with_resources(Rc::new(FakeResources));
    install_multi_sheet_drawing(&session);
    let before = drawing_revision(&session);
    let undo_before = can_undo(&session);
    let error = session
        .command(&format!("PUBLISH PDF {} Layout1", path.display()))
        .expect_err("no filesystem");
    assert!(error.contains("unsupported-runtime: publish"), "{error}");
    assert!(!path.exists(), "the browser writes nothing");
    assert_eq!(drawing_revision(&session), before);
    assert_eq!(can_undo(&session), undo_before);
}

#[test]
fn publish_pdf_write_failure_leaves_no_file_and_the_drawing_unchanged() {
    let dir = temp_dir("writefail");
    let path = dir.join("absent").join("never.pdf");
    let session = session_with_resources(Rc::new(NativeFiles));
    install_multi_sheet_drawing(&session);
    let before = drawing_revision(&session);
    let undo_before = can_undo(&session);
    let error = session
        .command(&format!("PUBLISH PDF {} Layout1", path.display()))
        .expect_err("the parent directory does not exist");
    assert!(error.contains("publish.write_failed"), "{error}");
    assert!(!path.exists());
    assert_eq!(drawing_revision(&session), before);
    assert_eq!(can_undo(&session), undo_before);

    let wrong = dir.join("never.txt");
    let error = session
        .command(&format!("PUBLISH PDF {}", wrong.display()))
        .expect_err("not a .pdf path");
    assert!(error.contains("publish.path"), "{error}");
    assert!(!wrong.exists());

    // A failing write strategy leaves an existing target untouched.
    let existing = dir.join("existing.pdf");
    std::fs::write(&existing, b"previous bytes").expect("seed the existing target");
    let refusing = session_with_resources(Rc::new(RefusingFiles));
    install_multi_sheet_drawing(&refusing);
    let error = refusing
        .command(&format!("PUBLISH PDF {} Layout1", existing.display()))
        .expect_err("the write strategy refuses");
    assert!(error.contains("publish.write_failed"), "{error}");
    assert_eq!(
        std::fs::read(&existing).expect("the existing target is readable"),
        b"previous bytes",
        "a failed publish must not replace the existing file"
    );
}

#[test]
fn publish_other_forms_keep_their_named_refusals_and_write_nothing() {
    let dir = temp_dir("otherforms");
    let before: Vec<_> = std::fs::read_dir(&dir)
        .expect("temp dir readable")
        .map(|entry| entry.expect("entry readable").file_name())
        .collect();
    let session = session_with_resources(Rc::new(NativeFiles));
    install_multi_sheet_drawing(&session);
    let before_revision = drawing_revision(&session);

    let bare = session.command("PUBLISH").unwrap_err();
    assert_eq!(bare, "publish.unsupported: no batch publish model");
    let dash = session.command("-PUBLISH").unwrap_err();
    assert_eq!(dash, "-publish.unsupported: no batch publish model");
    let auto = session.command("AUTOPUBLISH").unwrap_err();
    assert_eq!(auto, "autopublish.unsupported: no automatic publish model");

    for (line, code) in [
        ("PUBLISH DSD out.dsd", "publish.dsd.grammar"),
        (
            "PUBLISH -DSD out.dsd PDF out.pdf",
            "publish.dsd.unsupported",
        ),
        ("PUBLISH BP3 out.bp3", "publish.bp3.unsupported"),
        ("PUBLISH DWF out.dwf", "publish.dwf.unsupported"),
        ("PUBLISH DWFX out.dwfx", "publish.dwf.unsupported"),
        ("PUBLISH MULTIDOC out.pdf", "publish.multidoc.unsupported"),
        (
            "PUBLISH BACKGROUND out.pdf",
            "publish.background.unsupported",
        ),
        ("PUBLISH LOG out.log", "publish.log.unsupported"),
        ("PUBLISH PLOTTER out.pdf", "publish.plotter.unsupported"),
        ("PUBLISH PDF DWF", "publish.dwf.unsupported"),
        (
            "PUBLISH PDF out.pdf -BACKGROUND",
            "publish.background.unsupported",
        ),
        ("PUBLISH PDF out.pdf -LOG", "publish.log.unsupported"),
        ("PUBLISH PDF out.pdf Model", "publish.model_space"),
        (
            "PUBLISH PDF out.pdf Layout1 Layout1",
            "publish.duplicate_layout",
        ),
        ("PUBLISH PDF out.pdf Nope", "publish.unknown_layout"),
        ("PUBLISH PDF out.pdf Empty", "publish.empty_layout"),
    ] {
        let error = session.command(line).unwrap_err();
        assert!(error.contains(code), "{line}: {error}");
    }
    let after: Vec<_> = std::fs::read_dir(&dir)
        .expect("temp dir readable")
        .map(|entry| entry.expect("entry readable").file_name())
        .collect();
    assert_eq!(before, after, "no other publish form created a file");
    assert_eq!(drawing_revision(&session), before_revision);
}
