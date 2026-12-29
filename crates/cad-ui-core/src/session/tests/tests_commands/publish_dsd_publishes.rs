
/// Real local filesystem for both reading the DSD and writing the PDF.
struct NativeFiles;

impl HostResources for NativeFiles {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn read_named_file(&self, path: &Path) -> Result<Arc<[u8]>, NamedFileError> {
        cad_platform::read_named_file(path)
    }
    fn write_named_file(&self, path: &Path, bytes: &[u8]) -> Result<(), NamedFileError> {
        cad_platform::write_named_file(path, bytes)
    }
    fn supports_named_files(&self) -> bool {
        true
    }
}

/// Reads the DSD from the real filesystem but always refuses the write.
struct RefusingWriteFiles;

impl HostResources for RefusingWriteFiles {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn read_named_file(&self, path: &Path) -> Result<Arc<[u8]>, NamedFileError> {
        cad_platform::read_named_file(path)
    }
    fn write_named_file(&self, _path: &Path, _bytes: &[u8]) -> Result<(), NamedFileError> {
        Err(NamedFileError::Unreadable(
            "simulated write failure".to_string(),
        ))
    }
    fn supports_named_files(&self) -> bool {
        true
    }
}

/// Reads the DSD from the real filesystem but reports it unreadable.
struct UnreadableDsnFiles;

impl HostResources for UnreadableDsnFiles {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Ok(())
    }
    fn read_named_file(&self, _path: &Path) -> Result<Arc<[u8]>, NamedFileError> {
        Err(NamedFileError::Unreadable("permission denied".to_string()))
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
        "yacr-publish-dsd-{label}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn point(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

fn paper_line(id: u128, layout: u128, y: f64) -> cad_db::DbEntity {
    cad_db::DbEntity {
        object: cad_db::DbObject {
            id: cad_domain::ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: cad_domain::Revision(0),
            source_handle: None,
        },
        id: cad_domain::EntityId(id),
        layer: cad_domain::LayerId(1),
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

/// Layout1 (portrait), Layout2 (rotated 90 degrees), Empty (no entity, no
/// viewport), ViewportOnly (non-empty through its viewport) and a model line.
fn install_multi_sheet_drawing(session: &CadSession) {
    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    for (id, name) in [(0u128, "0"), (1, "WALLS")] {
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
    builder.insert_entity(paper_line(101, 1, 40.0)).unwrap();
    builder.insert_entity(paper_line(102, 2, 60.0)).unwrap();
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

/// Record the open `.dwg` source path on the session (what the open funnel
/// installs on a successful native open).
fn set_open_dwg(session: &CadSession, path: &Path) {
    session
        .core
        .set_opened_source_target(Some(FileTarget::from_path(&path.to_string_lossy())));
}

/// Build one DSD sheet section. `setup`, `has_3ddwf` and `original` are written
/// only when `Some`; the caller decides what the file carries.
struct SheetSpec<'a> {
    name: &'a str,
    dwg: &'a str,
    layout: &'a str,
    setup: Option<&'a str>,
    has_3ddwf: Option<&'a str>,
    original: Option<&'a str>,
}

fn dsd_text(sheets: &[SheetSpec<'_>], options: &[(&str, &str)]) -> String {
    let mut text = String::from("[DWF6Version]\nVer=1\n[DWF6MinorVersion]\nMinorVer=1\n");
    for sheet in sheets {
        text.push_str(&format!("[DWF6Sheet:{}]\n", sheet.name));
        text.push_str(&format!("DWG={}\n", sheet.dwg));
        text.push_str(&format!("Layout={}\n", sheet.layout));
        if let Some(setup) = sheet.setup {
            text.push_str(&format!("Setup={setup}\n"));
        }
        if let Some(original) = sheet.original {
            text.push_str(&format!("OriginalSheetPath={original}\n"));
        }
        if let Some(has_3ddwf) = sheet.has_3ddwf {
            text.push_str(&format!("Has3DDWF={has_3ddwf}\n"));
        }
        text.push_str("Has Plot Port=0\n");
    }
    text.push_str("[Target]\nType=2\nDWF=/out/set.dwfx\nOUT=/out\nPWD=in-dsd-secret\n");
    text.push_str("[AutoCAD Block Data]\nIncludeBlockInfo=0\n");
    text.push_str("[SheetSet Properties]\nIsSheetSet=FALSE\n");
    for (key, value) in options {
        text.push_str(&format!("{key}={value}\n"));
    }
    text
}

fn write_dsd(dir: &Path, name: &str, text: &str) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, text).expect("write the DSD fixture");
    path
}

fn simple_sheet<'a>(name: &'a str, dwg: &'a str, layout: &'a str) -> SheetSpec<'a> {
    SheetSpec {
        name,
        dwg,
        layout,
        setup: Some(""),
        has_3ddwf: Some("0"),
        original: Some(dwg),
    }
}

#[test]
fn publish_dsd_publishes_matching_sheets_in_dsd_order_without_modifying_the_drawing() {
    let dir = temp_dir("order");
    let dwg = dir.join("plan.dwg");
    let dwg_text = dwg.to_string_lossy().into_owned();
    let dsd = write_dsd(
        &dir,
        "list.dsd",
        &dsd_text(
            &[
                simple_sheet("Plan-Sheet B", &dwg_text, "Layout2"),
                simple_sheet("Plan-Sheet A", &dwg_text, "layout1"),
            ],
            &[("3DDWFOptions", "0 0")],
        ),
    );
    let dsd_before = std::fs::read(&dsd).expect("read the DSD fixture");
    let pdf = dir.join("out.pdf");
    let session = session_with_resources(Rc::new(NativeFiles));
    install_multi_sheet_drawing(&session);
    set_open_dwg(&session, &dwg);
    let before = drawing_revision(&session);
    let undo_before = can_undo(&session);

    session
        .command(&format!(
            "PUBLISH DSD \"{}\" PDF \"{}\"",
            dsd.display(),
            pdf.display()
        ))
        .expect("the current-drawing DSD subset publishes");

    let bytes = std::fs::read(&pdf).expect("the PDF exists");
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
    // DSD sheet order (Layout2 then the case-insensitively matched layout1) is
    // the PDF page order.
    let rotated = text
        .find("/MediaBox [0 0 842.25 595.5]")
        .expect("Layout2 page box");
    let portrait = text
        .find("/MediaBox [0 0 595.5 842.25]")
        .expect("Layout1 page box");
    assert!(
        rotated < portrait,
        "the DSD sheet order is the page order: {text}"
    );

    match session.core.last_status() {
        Some(StatusMessage::ExternalText(line)) => {
            assert!(line.contains("2 page(s)"), "{line}");
            assert!(line.contains("DSD sheet list"), "{line}");
            assert!(line.contains("Plan-Sheet B, Plan-Sheet A"), "{line}");
            assert!(line.contains("Layout2, Layout1"), "{line}");
            assert!(line.contains("DSD [Target]"), "{line}");
            assert!(line.contains("ignored"), "{line}");
            assert!(line.contains("no publish log"), "{line}");
            assert!(line.contains("drawing was not modified"), "{line}");
            assert!(!line.contains("in-dsd-secret"), "{line}");
        }
        _ => panic!("expected an external status line for the DSD publish"),
    }
    assert_eq!(drawing_revision(&session), before, "no revision bump");
    assert_eq!(can_undo(&session), undo_before, "not an undo step");
    assert_eq!(
        std::fs::read(&dsd).expect("the DSD fixture is unchanged"),
        dsd_before,
        "the sheet list is never written back"
    );
    let names: Vec<_> = std::fs::read_dir(&dir)
        .expect("temp dir readable")
        .map(|entry| entry.expect("entry readable").file_name())
        .collect();
    assert!(
        !names
            .iter()
            .any(|name| name.to_string_lossy().ends_with(".csv")),
        "no publish log is written: {names:?}"
    );
}
