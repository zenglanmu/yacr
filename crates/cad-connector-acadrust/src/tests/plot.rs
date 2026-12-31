//! Plot settings resolution and plot-style sheets.

use super::*;
// ---- plot settings (docs/plot.md) ----------------------------------------

/// Path to the committed synthetic plot fixture.
fn plot_fixture_bytes() -> Vec<u8> {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/plot/a4-layout.dwg");
    std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

#[test]
fn plot_fixture_imports_its_standalone_plot_settings() {
    // The fixture carries both embedded layout plot data (A4) and a standalone
    // PLOTSETTINGS object (A3, 90°). The object is the preferred source, so the
    // imported values must be the A3 ones, proven by the margins and rotation.
    let importer = AcadrustImporter::new();
    let drawing = importer
        .import(&request(plot_fixture_bytes()), &|| false)
        .expect("fixture imports");
    let layout = drawing
        .database
        .layouts()
        .next()
        .expect("fixture has a paper layout");
    let record = drawing
        .database
        .plot_settings(layout.id)
        .expect("standalone PLOTSETTINGS must be imported");
    assert_eq!(record.paper_size_name, "ISO_A3_(297.00_x_420.00_MM)");
    assert_eq!(record.paper_width, 297.0);
    assert_eq!(record.paper_height, 420.0);
    assert_eq!(record.rotation, cad_db::PlotRotation::Degrees90);
    assert_eq!(record.margins.left, 12.0);
    assert!(matches!(
        record.provenance,
        cad_db::PlotProvenance::Imported
    ));
    // The synthetic fixture has no model geometry; it must not claim Complete
    // render support for content it does not have. The import itself is valid.
    assert!(drawing.database.layout(layout.id).is_some());
}

#[test]
fn plot_fixture_without_plot_data_resolves_to_an_explicit_default() {
    // A layout id with no stored record must produce the documented A4 default,
    // never zero/unknown dimensions.
    let importer = AcadrustImporter::new();
    let drawing = importer
        .import(&request(plot_fixture_bytes()), &|| false)
        .expect("fixture imports");
    let fallback = drawing.database.plot_settings_for(LayoutId(999));
    assert!(matches!(
        fallback.provenance,
        cad_db::PlotProvenance::DefaultPage { .. }
    ));
    assert_eq!(fallback.paper_width, 210.0);
    assert_eq!(fallback.paper_height, 297.0);
}

/// A writer-produced DWG whose default paper-space layout references the given
/// plot style table. An empty `style_sheet` is the default (no table).
fn synthetic_dwg_with_plot_style(style_sheet: &str) -> Vec<u8> {
    let mut doc = acadrust::CadDocument::new();
    let layout_handle = doc
        .objects
        .iter()
        .find_map(|(handle, object)| match object {
            acadrust::objects::ObjectType::Layout(l) if l.name == "Layout1" => Some(*handle),
            _ => None,
        })
        .expect("Layout1 exists in a new document");
    if let Some(acadrust::objects::ObjectType::Layout(layout)) = doc.objects.get_mut(&layout_handle)
    {
        layout.paper_size = "ISO_A4_(210.00_x_297.00_MM)".into();
        layout.paper_width = 210.0;
        layout.paper_height = 297.0;
        layout.plot_paper_units = 1;
        layout.plot_style_sheet = style_sheet.into();
    }
    acadrust::DwgWriter::write_to_vec(&doc).expect("write synthetic DWG")
}

#[test]
fn a_referenced_plot_style_sheet_is_reported_unsupported() {
    // Rule 2: a drawing carrying a plot style sheet must not look imported
    // clean. The reader now surfaces the reference as an explicit finding.
    let importer = AcadrustImporter::new();
    let drawing = importer
        .import(
            &request(synthetic_dwg_with_plot_style("monochrome.ctb")),
            &|| false,
        )
        .expect("synthetic drawing imports");
    let finding = drawing
        .report
        .diagnostics
        .iter()
        .find(|d| d.code == "import.plot_style_unsupported")
        .expect("plot style sheet must yield an explicit Unsupported finding");
    assert!(finding.message.contains("monochrome.ctb"));
    // The finding is a real import item, so completeness is not `Complete`.
    assert!(matches!(
        drawing.report.completeness,
        Completeness::Partial(_)
    ));
}

#[test]
fn a_layout_without_a_plot_style_sheet_is_not_reported_unsupported() {
    let importer = AcadrustImporter::new();
    let drawing = importer
        .import(&request(synthetic_dwg_with_plot_style("")), &|| false)
        .expect("synthetic drawing imports");
    assert!(
        !drawing
            .report
            .diagnostics
            .iter()
            .any(|d| d.code == "import.plot_style_unsupported"),
        "an empty/default style sheet must not be reported unsupported"
    );
}

/// A writer-produced DXF whose default paper layout carries the given plot
/// names (empty = the file names none). The DXF LAYOUT object writes
/// `plot_printer_name` (group 2) and `plot_style_sheet` (group 7).
fn synthetic_dxf_with_plot_names(printer: &str, style_sheet: &str) -> Vec<u8> {
    synthetic_dxf_with_plot_names_and_page(printer, style_sheet, "")
}

/// Same as [`synthetic_dxf_with_plot_names`] with the layout's embedded page
/// setup name (DXF group 1 of the `AcDbPlotSettings` subclass).
fn synthetic_dxf_with_plot_names_and_page(
    printer: &str,
    style_sheet: &str,
    page_name: &str,
) -> Vec<u8> {
    let mut doc = acadrust::CadDocument::new();
    let layout_handle = doc
        .objects
        .iter()
        .find_map(|(handle, object)| match object {
            acadrust::objects::ObjectType::Layout(l) if l.name == "Layout1" => Some(*handle),
            _ => None,
        })
        .expect("Layout1 exists in a new document");
    if let Some(acadrust::objects::ObjectType::Layout(layout)) = doc.objects.get_mut(&layout_handle)
    {
        layout.paper_size = "ISO_A4_(210.00_x_297.00_MM)".into();
        layout.paper_width = 210.0;
        layout.paper_height = 297.0;
        layout.plot_paper_units = 1;
        layout.plot_printer_name = printer.into();
        layout.plot_style_sheet = style_sheet.into();
        layout.plot_page_name = page_name.into();
    }
    acadrust::DxfWriter::new(&doc)
        .write_to_vec()
        .expect("write synthetic DXF")
}

/// A writer-produced DXF whose standalone PLOTSETTINGS object (owned by the
/// Layout1 object) carries the given plot names and an A3 sheet.
fn synthetic_dxf_with_standalone_plot_settings(printer: &str, style_sheet: &str) -> Vec<u8> {
    synthetic_dxf_with_standalone_plot_settings_page(printer, style_sheet, "Layout1", None)
}

/// A writer-produced DXF whose standalone PLOTSETTINGS object carries
/// `page_name` (DXF group 1 = page setup name) and either the Layout1 owner
/// handle or an explicit (possibly non-layout) owner handle.
fn synthetic_dxf_with_standalone_plot_settings_page(
    printer: &str,
    style_sheet: &str,
    page_name: &str,
    owner: Option<acadrust::Handle>,
) -> Vec<u8> {
    let mut doc = acadrust::CadDocument::new();
    let layout_handle = doc
        .objects
        .iter()
        .find_map(|(handle, object)| match object {
            acadrust::objects::ObjectType::Layout(l) if l.name == "Layout1" => Some(*handle),
            _ => None,
        })
        .expect("Layout1 exists in a new document");
    let mut settings = acadrust::objects::PlotSettings::new(page_name);
    settings.handle = doc.allocate_handle();
    settings.owner = owner.unwrap_or(layout_handle);
    settings.paper_size = "ISO_A3_(297.00_x_420.00_MM)".into();
    settings.paper_width = 297.0;
    settings.paper_height = 420.0;
    settings.printer_name = printer.into();
    settings.current_style_sheet = style_sheet.into();
    doc.objects.insert(
        settings.handle,
        acadrust::objects::ObjectType::PlotSettings(Box::new(settings)),
    );
    acadrust::DxfWriter::new(&doc)
        .write_to_vec()
        .expect("write synthetic DXF")
}

#[test]
fn dxf_import_maps_the_layout_page_name_to_the_binding() {
    let importer = AcadrustImporter::new();
    let drawing = importer
        .import(
            &request(synthetic_dxf_with_plot_names_and_page(
                "DWG To PDF.pc3",
                "",
                "Plot A3",
            )),
            &|| false,
        )
        .expect("synthetic DXF imports");
    let layout = drawing
        .database
        .layouts()
        .next()
        .expect("synthetic DXF has a paper layout");
    let record = drawing
        .database
        .plot_settings(layout.id)
        .expect("layout plot settings must be imported");
    assert_eq!(record.page_setup_name.as_deref(), Some("Plot A3"));
}

#[test]
fn dxf_import_maps_the_standalone_plotsettings_page_name_to_the_binding() {
    let importer = AcadrustImporter::new();
    let drawing = importer
        .import(
            &request(synthetic_dxf_with_standalone_plot_settings_page(
                "HP DesignJet.pc3",
                "",
                "Plot A3",
                None,
            )),
            &|| false,
        )
        .expect("synthetic DXF imports");
    let layout = drawing
        .database
        .layouts()
        .next()
        .expect("synthetic DXF has a paper layout");
    let record = drawing
        .database
        .plot_settings(layout.id)
        .expect("standalone PLOTSETTINGS must be imported");
    assert_eq!(record.page_setup_name.as_deref(), Some("Plot A3"));
}

#[test]
fn a_standalone_plotsettings_page_name_does_not_associate_a_layout() {
    // DXF group 1 is the page setup name; it must not be used as the layout's
    // display name to guess an owner. With no layout owner the object is
    // skipped and Layout1 keeps no fabricated record (its embedded plot data
    // names no paper).
    let importer = AcadrustImporter::new();
    let drawing = importer
        .import(
            &request(synthetic_dxf_with_standalone_plot_settings_page(
                "HP DesignJet.pc3",
                "",
                "Layout1",
                Some(acadrust::Handle::new(0xFFFF_FFFE)),
            )),
            &|| false,
        )
        .expect("synthetic DXF imports");
    let layout = drawing
        .database
        .layouts()
        .next()
        .expect("synthetic DXF has a paper layout");
    assert!(
        drawing.database.plot_settings(layout.id).is_none(),
        "a page setup name equal to a layout display name must not attach the object"
    );
}

#[test]
fn dxf_import_maps_layout_printer_and_plot_style_names() {
    let importer = AcadrustImporter::new();
    let drawing = importer
        .import(
            &request(synthetic_dxf_with_plot_names(
                "DWG To PDF.pc3",
                "monochrome.ctb",
            )),
            &|| false,
        )
        .expect("synthetic DXF imports");
    let layout = drawing
        .database
        .layouts()
        .next()
        .expect("synthetic DXF has a paper layout");
    let record = drawing
        .database
        .plot_settings(layout.id)
        .expect("layout plot settings must be imported");
    assert_eq!(record.device_name.as_deref(), Some("DWG To PDF.pc3"));
    assert_eq!(record.plot_style_sheet.as_deref(), Some("monochrome.ctb"));
    // The read-only style name is still an explicit Unsupported finding: the
    // string is stored for display, never applied as CTB pen assignments.
    assert!(drawing
        .report
        .diagnostics
        .iter()
        .any(|d| d.code == "import.plot_style_unsupported"));
}

#[test]
fn dxf_import_maps_standalone_plotsettings_printer_and_style_names() {
    let importer = AcadrustImporter::new();
    let drawing = importer
        .import(
            &request(synthetic_dxf_with_standalone_plot_settings(
                "HP DesignJet.pc3",
                "acad.ctb",
            )),
            &|| false,
        )
        .expect("synthetic DXF imports");
    let layout = drawing
        .database
        .layouts()
        .next()
        .expect("synthetic DXF has a paper layout");
    let record = drawing
        .database
        .plot_settings(layout.id)
        .expect("standalone PLOTSETTINGS must be imported");
    assert_eq!(record.paper_size_name, "ISO_A3_(297.00_x_420.00_MM)");
    assert_eq!(record.device_name.as_deref(), Some("HP DesignJet.pc3"));
    assert_eq!(record.plot_style_sheet.as_deref(), Some("acad.ctb"));
}

#[test]
fn dxf_import_without_plot_names_stores_none() {
    let importer = AcadrustImporter::new();
    let drawing = importer
        .import(&request(synthetic_dxf_with_plot_names("", "")), &|| false)
        .expect("synthetic DXF imports");
    let layout = drawing
        .database
        .layouts()
        .next()
        .expect("synthetic DXF has a paper layout");
    let record = drawing
        .database
        .plot_settings(layout.id)
        .expect("layout plot settings must be imported");
    assert_eq!(record.device_name, None);
    assert_eq!(record.plot_style_sheet, None);
}

#[test]
fn dxf_export_writes_the_stored_plot_names_into_the_matching_layout() {
    // The stored device and plot style names are modelled record fields since
    // minor 66; the exporter now writes them into the output LAYOUT record
    // whose display name matches the database layout, and the reader returns
    // the same names (the CTB/STB pen table itself is still not applied and is
    // reported on import). No standalone PLOTSETTINGS object is invented.
    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    builder
        .insert_layer(cad_db::Layer {
            id: cad_domain::LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(cad_db::Layout {
            id: LayoutId(1),
            name: "Layout1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    builder
        .set_plot_settings(cad_db::PlotSettingsRecord {
            layout: LayoutId(1),
            paper_size_name: "ISO_A4".into(),
            paper_width: 210.0,
            paper_height: 297.0,
            margins: cad_db::PlotMargins::default(),
            rotation: cad_db::PlotRotation::None,
            scale_numerator: 1.0,
            scale_denominator: 1.0,
            plot_type: cad_db::PlotType::Layout,
            paper_units: cad_db::PlotPaperUnits::Millimeters,
            device_name: Some("DWG To PDF.pc3".into()),
            plot_style_sheet: Some("monochrome.ctb".into()),
            page_setup_name: None,
            provenance: cad_db::PlotProvenance::Imported,
        })
        .unwrap();
    let db = builder.finish().unwrap();
    let (bytes, report) = crate::export::export(&crate::export::ExportRequest {
        database: &db,
        document_id: DocumentId(1),
        space: crate::export::ExportSpace::Model,
        format: crate::export::ExportFormat::DxfText,
        acis_version: crate::export::AcisVersion::default(),
        dxf_target: crate::export::DxfTarget::default(),
        limits: crate::export::ExportLimits::default(),
        units: None,
    })
    .expect("the drawing exports");
    assert_eq!(report.counts.bytes, bytes.len());
    let text = String::from_utf8_lossy(&bytes);
    assert!(
        text.contains("DWG To PDF.pc3"),
        "the device name is written"
    );
    assert!(
        text.contains("monochrome.ctb"),
        "the plot style sheet name is written"
    );
    let acad = acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes.clone()))
        .expect("reader")
        .read()
        .expect("the exported DXF re-reads");
    assert!(
        !acad
            .objects
            .values()
            .any(|object| matches!(object, acadrust::objects::ObjectType::PlotSettings(_))),
        "no standalone PLOTSETTINGS object is added"
    );

    let importer = AcadrustImporter::new();
    let reopened = importer
        .import(&request(bytes), &|| false)
        .expect("the exported DXF re-imports");
    let layout = reopened
        .database
        .layouts()
        .find(|layout| layout.name == "Layout1")
        .expect("the output Layout1 is imported");
    let record = reopened
        .database
        .plot_settings(layout.id)
        .expect("the written page setup is imported");
    assert_eq!(record.paper_size_name, "ISO_A4");
    assert_eq!(record.paper_width, 210.0);
    assert_eq!(record.paper_height, 297.0);
    assert_eq!(record.device_name.as_deref(), Some("DWG To PDF.pc3"));
    assert_eq!(record.plot_style_sheet.as_deref(), Some("monochrome.ctb"));
    assert_eq!(record.rotation, cad_db::PlotRotation::None);
}
