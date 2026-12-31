//! Page setup (`PlotSettingsRecord`) export → import round trip through the
//! output `LAYOUT` record's embedded `AcDbPlotSettings` data.
//!
//! Writer + our reader agreement is **internal consistency**, not third-party
//! compatibility: the exports are read back by the same acadrust reader.
//!
//! The default document (no stored page setup) must keep writing the same
//! objects it wrote before: no standalone `PLOTSETTINGS` object is introduced,
//! `Layout1` keeps the writer defaults, and a database layout row without a
//! stored setup changes no output byte.

use super::*;

/// A matching `Layout1` host database with one layer and the given layouts.
fn db_with_layouts(layouts: &[(&str, Option<cad_db::PlotSettingsRecord>)]) -> DrawingDatabase {
    db_with_layouts_and_library(layouts, None)
}

/// Same host database with an optional named page-setup library.
fn db_with_layouts_and_library(
    layouts: &[(&str, Option<cad_db::PlotSettingsRecord>)],
    library: Option<cad_db::DocumentPageSetups>,
) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for (index, (name, plot)) in layouts.iter().enumerate() {
        let id = LayoutId(index as u128 + 1);
        builder
            .insert_layout(cad_db::Layout {
                id,
                name: (*name).into(),
                viewports: Vec::new(),
            })
            .unwrap();
        if let Some(plot) = plot {
            let mut plot = plot.clone();
            plot.layout = id;
            builder.set_plot_settings(plot).unwrap();
        }
    }
    if let Some(library) = library {
        builder.set_page_setups(library).unwrap();
    }
    builder.finish().unwrap()
}

/// A page setup that exercises every modelled field with non-default values.
fn modelled_record(layout: LayoutId) -> cad_db::PlotSettingsRecord {
    cad_db::PlotSettingsRecord {
        layout,
        paper_size_name: "ISO_A3_(297.00_x_420.00_MM)".into(),
        paper_width: 297.0,
        paper_height: 420.0,
        margins: cad_db::PlotMargins {
            left: 12.5,
            bottom: 10.0,
            right: 9.5,
            top: 8.25,
        },
        rotation: cad_db::PlotRotation::Degrees270,
        scale_numerator: 2.0,
        scale_denominator: 5.0,
        plot_type: cad_db::PlotType::Extents,
        paper_units: cad_db::PlotPaperUnits::Millimeters,
        device_name: Some("DWG To PDF.pc3".into()),
        plot_style_sheet: Some("monochrome.ctb".into()),
        page_setup_name: Some("Plot A3".into()),
        provenance: cad_db::PlotProvenance::Authored,
    }
}

/// A named page-setup library row built from the same field values.
fn named_setup(name: &str) -> cad_db::NamedPageSetup {
    let record = modelled_record(LayoutId(0));
    cad_db::NamedPageSetup {
        name: name.into(),
        paper_size_name: record.paper_size_name,
        paper_width: record.paper_width,
        paper_height: record.paper_height,
        margins: record.margins,
        rotation: record.rotation,
        scale_numerator: record.scale_numerator,
        scale_denominator: record.scale_denominator,
        plot_type: record.plot_type,
        paper_units: record.paper_units,
        device_name: record.device_name,
        plot_style_sheet: record.plot_style_sheet,
    }
}

/// Import bytes through the single acadrust boundary and keep the report.
fn import_page_setup(bytes: &[u8]) -> crate::ImportedDrawing {
    let request = ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: Arc::from(bytes.to_vec().into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    };
    AcadrustImporter::new()
        .import(&request, &|| false)
        .expect("the exported bytes re-import")
}

fn find_layout<'a>(acad: &'a CadDocument, name: &str) -> &'a acadrust::objects::Layout {
    acad.objects
        .values()
        .find_map(|object| match object {
            acadrust::objects::ObjectType::Layout(layout) if layout.name == name => {
                Some(layout.as_ref())
            }
            _ => None,
        })
        .expect("the output document has the named layout")
}

fn diagnostic_codes(imported: &crate::ImportedDrawing) -> Vec<&str> {
    imported
        .report
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect()
}

#[test]
fn a_stored_page_setup_round_trips_through_dxf() {
    let original = modelled_record(LayoutId(1));
    let db = db_with_layouts(&[("Layout1", Some(original.clone()))]);
    let (bytes, report) = export_db(&db);
    assert_eq!(report.counts.dropped, 0);
    assert!(
        !report
            .entries
            .iter()
            .any(|entry| entry.code == "export.plot_settings_not_written"),
        "the single Layout1 tab receives the setup: {:?}",
        report.entries
    );
    assert!(
        !report
            .notes
            .iter()
            .any(|note| note.code == "export.plot_settings_single_tab"),
        "a name-matching Layout1 needs no default-tab note"
    );

    // The values are in the LAYOUT record's embedded plot settings, not in a
    // newly invented standalone PLOTSETTINGS object.
    let acad = DxfReader::from_reader(Cursor::new(bytes.clone()))
        .expect("reader")
        .read()
        .expect("the export re-reads");
    assert!(
        !acad
            .objects
            .values()
            .any(|object| matches!(object, acadrust::objects::ObjectType::PlotSettings(_))),
        "no standalone PLOTSETTINGS object is added"
    );
    let layout = find_layout(&acad, "Layout1");
    assert_eq!(layout.paper_size, "ISO_A3_(297.00_x_420.00_MM)");
    assert_eq!(layout.paper_width, 297.0);
    assert_eq!(layout.paper_height, 420.0);
    assert_eq!(layout.plot_margin_left, 12.5);
    assert_eq!(layout.plot_margin_bottom, 10.0);
    assert_eq!(layout.plot_margin_right, 9.5);
    assert_eq!(layout.plot_margin_top, 8.25);
    assert_eq!(layout.plot_paper_units, 1, "group 72 millimetres");
    assert_eq!(layout.plot_rotation, 3, "group 73 270 degrees");
    assert_eq!(layout.plot_type, 1, "group 74 extents");
    assert_eq!(layout.plot_scale_numerator, 2.0);
    assert_eq!(layout.plot_scale_denominator, 5.0);
    assert_eq!(layout.plot_scale_type, 1, "the ratio is a custom scale");
    assert_eq!(layout.plot_printer_name, "DWG To PDF.pc3");
    assert_eq!(layout.plot_style_sheet, "monochrome.ctb");
    assert_eq!(layout.plot_page_name, "Plot A3");
    // Unmodelled fields keep the output defaults instead of invented values.
    assert_eq!(layout.plot_origin_x, 0.0);
    assert_eq!(layout.plot_origin_y, 0.0);
    assert_eq!(layout.plot_window_min_x, 0.0);
    assert_eq!(layout.plot_window_max_y, 0.0);
    assert_eq!(layout.plot_view_name, "");
    assert_eq!(layout.shade_plot_mode, 0);
    assert_eq!(layout.plot_flags, acadrust::objects::PlotFlags::default());

    let imported = import_page_setup(&bytes);
    let imported_layout = imported
        .database
        .layouts()
        .find(|layout| layout.name == "Layout1")
        .expect("the output Layout1 is imported");
    let stored = imported
        .database
        .plot_settings(imported_layout.id)
        .expect("the written page setup is imported");
    let mut expected = original.clone();
    expected.layout = imported_layout.id;
    expected.provenance = cad_db::PlotProvenance::Imported;
    assert_eq!(stored, &expected, "every modelled field is equivalent");

    let codes = diagnostic_codes(&imported);
    // The referenced CTB table is still a named Unsupported finding: the name
    // round-trips, the pen table itself is not applied.
    assert!(
        codes.contains(&"import.plot_style_unsupported"),
        "the CTB reference stays reported: {codes:?}"
    );
    for code in [
        "import.shade_plot_unsupported",
        "import.plot_scale_unsupported",
        "import.plot_offset_unsupported",
        "import.plot_window_unsupported",
        "import.plot_view_unsupported",
        "import.plot_flags_unsupported",
        "import.page_setup_name_unsupported",
    ] {
        assert!(
            !codes.contains(&code),
            "a fully modelled setup must not report {code}: {codes:?}"
        );
    }
    assert!(matches!(
        imported.report.completeness,
        Completeness::Partial(_)
    ));

    // import → export → import is stable.
    let (again, _) = export_db(&imported.database);
    let twice = import_page_setup(&again);
    let layout = twice
        .database
        .layouts()
        .find(|layout| layout.name == "Layout1")
        .expect("Layout1 again");
    assert_eq!(
        twice.database.plot_settings(layout.id),
        Some(stored),
        "the second round trip changes nothing"
    );
}

#[test]
fn a_stored_page_setup_round_trips_through_dwg() {
    let mut original = modelled_record(LayoutId(1));
    original.paper_size_name = "ANSI_B_(11.00_x_17.00_Inches)".into();
    original.paper_width = 17.0;
    original.paper_height = 11.0;
    original.margins = cad_db::PlotMargins {
        left: 0.25,
        bottom: 0.5,
        right: 0.75,
        top: 1.0,
    };
    original.rotation = cad_db::PlotRotation::Degrees180;
    original.scale_numerator = 1.0;
    original.scale_denominator = 4.0;
    original.plot_type = cad_db::PlotType::Layout;
    original.paper_units = cad_db::PlotPaperUnits::Inches;
    original.device_name = Some("HP DesignJet.pc3".into());
    original.plot_style_sheet = None;
    original.page_setup_name = None;

    let db = db_with_layouts(&[("Layout1", Some(original.clone()))]);
    let (bytes, report) = export_db_format(&db, ExportFormat::Dwg);
    assert_eq!(report.format, ExportFormat::Dwg);
    assert_eq!(report.counts.dropped, 0);

    let imported = import_page_setup(&bytes);
    let imported_layout = imported
        .database
        .layouts()
        .find(|layout| layout.name == "Layout1")
        .expect("the DWG output Layout1 is imported");
    let stored = imported
        .database
        .plot_settings(imported_layout.id)
        .expect("the written DWG page setup is imported");
    let mut expected = original.clone();
    expected.layout = imported_layout.id;
    expected.provenance = cad_db::PlotProvenance::Imported;
    assert_eq!(stored, &expected, "DWG carries every modelled field");

    let codes = diagnostic_codes(&imported);
    for code in [
        "import.plot_style_unsupported",
        "import.shade_plot_unsupported",
        "import.plot_scale_unsupported",
        "import.plot_offset_unsupported",
        "import.plot_window_unsupported",
        "import.plot_view_unsupported",
        "import.plot_flags_unsupported",
    ] {
        assert!(
            !codes.contains(&code),
            "a layout with only modelled fields must not report {code}: {codes:?}"
        );
    }
}

#[test]
fn a_single_sheet_with_another_name_keeps_its_setup_on_the_default_tab() {
    // The layout display name is not part of the layout-less export; the single
    // sheet's stored page setup still rides on the output's single paper tab and
    // the name loss is stated in a note, not hidden.
    let original = modelled_record(LayoutId(1));
    let db = db_with_layouts(&[("Sheet1", Some(original.clone()))]);
    let (bytes, report) = export_db(&db);
    assert!(
        report
            .notes
            .iter()
            .any(|note| note.code == "export.plot_settings_single_tab"),
        "the single-tab mapping is stated: {:?}",
        report.notes
    );
    assert!(!report
        .entries
        .iter()
        .any(|entry| entry.code == "export.plot_settings_not_written"));
    let imported = import_page_setup(&bytes);
    let layouts: Vec<_> = imported.database.layouts().collect();
    assert_eq!(layouts.len(), 1, "one paper tab in the output");
    assert_eq!(layouts[0].name, "Layout1");
    let stored = imported
        .database
        .plot_settings(layouts[0].id)
        .expect("the page setup is on the default tab");
    let mut expected = original.clone();
    expected.layout = layouts[0].id;
    expected.provenance = cad_db::PlotProvenance::Imported;
    assert_eq!(stored, &expected);
}

#[test]
fn a_page_setup_without_a_matching_layout_is_reported_dropped() {
    let first = modelled_record(LayoutId(1));
    let mut second = modelled_record(LayoutId(2));
    second.paper_size_name = "ISO_A4_(210.00_x_297.00_MM)".into();
    second.paper_width = 210.0;
    second.paper_height = 297.0;
    let db = db_with_layouts(&[("Layout1", Some(first.clone())), ("Sheet2", Some(second))]);
    let (bytes, report) = export_db(&db);
    let entry = report
        .entries
        .iter()
        .find(|entry| entry.code == "export.plot_settings_not_written")
        .expect("the unwritable page setup is a named entry");
    assert!(entry.message.contains("Sheet2"), "{}", entry.message);
    assert_eq!(entry.outcome, crate::export::ExportOutcome::Dropped);
    assert_eq!(report.counts.dropped, 1);
    assert!(matches!(report.completeness, Completeness::Missing(_)));

    let imported = import_page_setup(&bytes);
    let layout = imported
        .database
        .layouts()
        .find(|layout| layout.name == "Layout1")
        .expect("Layout1 was written");
    let stored = imported
        .database
        .plot_settings(layout.id)
        .expect("Layout1 keeps its setup");
    let mut expected = first;
    expected.layout = layout.id;
    expected.provenance = cad_db::PlotProvenance::Imported;
    assert_eq!(stored, &expected);
}

#[test]
fn a_document_without_stored_page_setups_keeps_the_default_layout_output() {
    let without_layout = db_with_layouts(&[]);
    let with_layout_without_record = db_with_layouts(&[("Layout1", None)]);
    let (bytes, report) = export_db(&without_layout);
    assert_eq!(report.completeness, Completeness::Complete);
    assert_eq!(report.counts.dropped, 0);
    assert!(!report
        .notes
        .iter()
        .any(|note| note.code.starts_with("export.plot_settings")));
    assert!(!report
        .entries
        .iter()
        .any(|entry| entry.code.starts_with("export.plot_settings")));

    let pairs = dxf_pairs(&bytes);
    assert!(
        !pairs
            .iter()
            .any(|(code, value)| *code == 0 && value == "PLOTSETTINGS"),
        "no standalone PLOTSETTINGS object is introduced"
    );
    let acad = DxfReader::from_reader(Cursor::new(bytes.clone()))
        .expect("reader")
        .read()
        .expect("the default export re-reads");
    let layout = find_layout(&acad, "Layout1");
    // The default output keeps the writer's Layout::new values untouched.
    assert_eq!(layout.paper_size, "");
    assert_eq!(layout.paper_width, 0.0);
    assert_eq!(layout.paper_height, 0.0);
    assert_eq!(layout.plot_paper_units, 0);
    assert_eq!(layout.plot_rotation, 0);
    assert_eq!(layout.plot_type, 5);
    assert_eq!(layout.plot_scale_type, 0, "writer default scale-to-fit");
    assert_eq!(layout.plot_scale_numerator, 1.0);
    assert_eq!(layout.plot_scale_denominator, 1.0);
    assert_eq!(layout.plot_printer_name, "");
    assert_eq!(layout.plot_style_sheet, "");
    assert_eq!(layout.plot_page_name, "");
    assert_eq!(layout.plot_origin_x, 0.0);
    assert_eq!(layout.plot_origin_y, 0.0);
    assert_eq!(layout.plot_flags, acadrust::objects::PlotFlags::default());
    // The named page-setup library is empty: its dictionary stays empty and
    // no PlotSettings object exists.
    let root = acad.named_objects_dictionary().expect("root dictionary");
    if let Some(handle) = root.get("ACAD_PLOTSETTINGS") {
        match acad.objects.get(&handle) {
            Some(acadrust::objects::ObjectType::Dictionary(dict)) => assert!(
                dict.entries.is_empty(),
                "the default output's ACAD_PLOTSETTINGS dictionary stays empty: {:?}",
                dict.entries
            ),
            other => panic!("ACAD_PLOTSETTINGS must stay a dictionary: {other:?}"),
        }
    }

    // A database layout row without a stored setup changes no output byte.
    let (with_layout_bytes, _) = export_db(&with_layout_without_record);
    assert_eq!(
        with_layout_bytes, bytes,
        "an unstored layout row must not alter the output"
    );
}

/// Set the recorded plot fields on the default `Layout1` of a fresh acadrust
/// document, then write it as a synthetic DXF.
fn synthetic_layout_dxf(apply: impl FnOnce(&mut acadrust::objects::Layout)) -> Vec<u8> {
    let mut doc = acadrust::CadDocument::new();
    let handle = doc
        .objects
        .iter()
        .find_map(|(handle, object)| match object {
            acadrust::objects::ObjectType::Layout(layout) if layout.name == "Layout1" => {
                Some(*handle)
            }
            _ => None,
        })
        .expect("Layout1 exists in a new document");
    let Some(acadrust::objects::ObjectType::Layout(layout)) = doc.objects.get_mut(&handle) else {
        unreachable!("the handle names the Layout1 object")
    };
    apply(layout);
    acadrust::DxfWriter::new(&doc)
        .write_to_vec()
        .expect("write synthetic DXF")
}

#[test]
fn unmodelled_plot_fields_still_yield_named_partial_findings() {
    let bytes = synthetic_layout_dxf(|layout| {
        layout.paper_size = "ISO_A3_(297.00_x_420.00_MM)".into();
        layout.paper_width = 297.0;
        layout.paper_height = 420.0;
        layout.plot_paper_units = 1;
        layout.plot_rotation = 1;
        layout.plot_type = 1; // extents
        layout.plot_scale_type = 0; // scale to fit
        layout.plot_scale_numerator = 1.0;
        layout.plot_scale_denominator = 1.0;
        layout.plot_origin_x = 5.0;
        layout.plot_origin_y = -3.0;
        layout.plot_window_min_x = 10.0;
        layout.plot_window_min_y = 20.0;
        layout.plot_window_max_x = 30.0;
        layout.plot_window_max_y = 40.0;
        layout.plot_view_name = "PlotViewA".into();
        layout.plot_flags.plot_centered = true;
        layout.plot_flags.plot_hidden = true;
        layout.shade_plot_mode = 3; // rendered
        layout.plot_style_sheet = "monochrome.ctb".into();
    });
    let imported = import_page_setup(&bytes);
    let layout = imported
        .database
        .layouts()
        .next()
        .expect("the synthetic Layout1 imports");
    let record = imported
        .database
        .plot_settings(layout.id)
        .expect("the modelled fields are still imported");
    assert_eq!(record.paper_size_name, "ISO_A3_(297.00_x_420.00_MM)");
    assert_eq!(record.paper_width, 297.0);
    assert_eq!(record.paper_height, 420.0);
    assert_eq!(record.rotation, cad_db::PlotRotation::Degrees90);
    assert_eq!(record.plot_type, cad_db::PlotType::Extents);
    assert_eq!(record.scale_numerator, 1.0);
    assert_eq!(record.scale_denominator, 1.0);
    assert_eq!(
        record.plot_style_sheet.as_deref(),
        Some("monochrome.ctb"),
        "the table name is modelled even though the pen table is not applied"
    );

    let codes = diagnostic_codes(&imported);
    for code in [
        "import.plot_style_unsupported",
        "import.shade_plot_unsupported",
        "import.plot_scale_unsupported",
        "import.plot_offset_unsupported",
        "import.plot_window_unsupported",
        "import.plot_view_unsupported",
        "import.plot_flags_unsupported",
    ] {
        assert!(codes.contains(&code), "missing {code}: {codes:?}");
    }
    let message = |code: &str| {
        imported
            .report
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == code)
            .map(|diagnostic| diagnostic.message.clone())
            .unwrap_or_default()
    };
    assert!(message("import.plot_scale_unsupported").contains("ScaleToFit"));
    assert!(message("import.plot_offset_unsupported").contains("origin (5, -3)"));
    assert!(message("import.plot_offset_unsupported").contains("centered true"));
    assert!(message("import.plot_window_unsupported").contains("[10, 20, 30, 40]"));
    assert!(message("import.plot_view_unsupported").contains("PlotViewA"));
    assert!(message("import.plot_flags_unsupported").contains("plot_hidden"));
    assert!(matches!(
        imported.report.completeness,
        Completeness::Partial(_)
    ));
}

#[test]
fn a_fully_modelled_layout_imports_without_plot_findings() {
    let bytes = synthetic_layout_dxf(|layout| {
        layout.paper_size = "ISO_A3_(297.00_x_420.00_MM)".into();
        layout.paper_width = 297.0;
        layout.paper_height = 420.0;
        layout.plot_paper_units = 1;
        layout.plot_rotation = 2;
        layout.plot_type = 1; // extents
        layout.plot_scale_type = acadrust::objects::ScaledType::CustomScale.to_code();
        layout.plot_scale_numerator = 1.0;
        layout.plot_scale_denominator = 2.0;
        layout.plot_margin_left = 1.0;
        layout.plot_margin_bottom = 2.0;
        layout.plot_margin_right = 3.0;
        layout.plot_margin_top = 4.0;
        layout.plot_printer_name = "HP DesignJet.pc3".into();
        layout.plot_page_name = "Plot A3".into();
    });
    let imported = import_page_setup(&bytes);
    let layout = imported
        .database
        .layouts()
        .next()
        .expect("the synthetic Layout1 imports");
    let record = imported
        .database
        .plot_settings(layout.id)
        .expect("all modelled fields are imported");
    assert_eq!(record.paper_size_name, "ISO_A3_(297.00_x_420.00_MM)");
    assert_eq!(record.rotation, cad_db::PlotRotation::Degrees180);
    assert_eq!(record.plot_type, cad_db::PlotType::Extents);
    assert_eq!(record.paper_units, cad_db::PlotPaperUnits::Millimeters);
    assert_eq!(record.scale_numerator, 1.0);
    assert_eq!(record.scale_denominator, 2.0);
    assert_eq!(record.margins.left, 1.0);
    assert_eq!(record.margins.bottom, 2.0);
    assert_eq!(record.margins.right, 3.0);
    assert_eq!(record.margins.top, 4.0);
    assert_eq!(record.device_name.as_deref(), Some("HP DesignJet.pc3"));
    assert_eq!(record.page_setup_name.as_deref(), Some("Plot A3"));

    let codes = diagnostic_codes(&imported);
    assert!(
        !codes.iter().any(|code| code.starts_with("import.plot")
            || *code == "import.shade_plot_unsupported"
            || *code == "import.page_setup_name_unsupported"),
        "a fully modelled page setup has no plot finding: {codes:?}"
    );
}

/// The `ACAD_PLOTSETTINGS` dictionary entries of a re-read document, in file
/// order: `(name, paper_size, printer, style_sheet, scale_type)`.
fn named_setup_entries(acad: &CadDocument) -> Vec<(String, String, String, String, i16)> {
    let root = acad.named_objects_dictionary().expect("root dictionary");
    let dictionary = root
        .get("ACAD_PLOTSETTINGS")
        .expect("the root dictionary names ACAD_PLOTSETTINGS");
    let Some(acadrust::objects::ObjectType::Dictionary(dict)) = acad.objects.get(&dictionary)
    else {
        panic!("ACAD_PLOTSETTINGS is a dictionary");
    };
    dict.entries
        .iter()
        .map(|(name, handle)| {
            let settings = match acad.objects.get(handle) {
                Some(acadrust::objects::ObjectType::PlotSettings(settings)) => settings.as_ref(),
                other => panic!("entry {name} names a PlotSettings object: {other:?}"),
            };
            (
                name.clone(),
                settings.paper_size.clone(),
                settings.printer_name.clone(),
                settings.current_style_sheet.clone(),
                settings.scale_type.to_code(),
            )
        })
        .collect()
}

fn library_fixture() -> (
    cad_db::NamedPageSetup,
    cad_db::NamedPageSetup,
    cad_db::DocumentPageSetups,
) {
    let a3 = named_setup("Plot A3");
    let mut a4 = named_setup("Plot A4");
    a4.paper_size_name = "ISO_A4_(210.00_x_297.00_MM)".into();
    a4.paper_width = 210.0;
    a4.paper_height = 297.0;
    a4.margins = cad_db::PlotMargins {
        left: 1.0,
        bottom: 2.0,
        right: 3.0,
        top: 4.0,
    };
    a4.rotation = cad_db::PlotRotation::None;
    a4.scale_numerator = 1.0;
    a4.scale_denominator = 1.0;
    a4.plot_type = cad_db::PlotType::Layout;
    a4.device_name = None;
    a4.plot_style_sheet = None;
    let block = cad_db::DocumentPageSetups::new(vec![a3.clone(), a4.clone()]).unwrap();
    (a3, a4, block)
}

#[test]
fn the_named_page_setup_library_round_trips_through_dxf() {
    let (_a3, _a4, block) = library_fixture();
    // The layout is bound to the first named setup; the layout's own record is
    // written to LAYOUT1 and the library to ACAD_PLOTSETTINGS.
    let mut layout_record = modelled_record(LayoutId(1));
    layout_record.page_setup_name = Some("Plot A3".into());
    let db = db_with_layouts_and_library(
        &[("Layout1", Some(layout_record.clone()))],
        Some(block.clone()),
    );
    let (bytes, report) = export_db(&db);
    assert_eq!(report.counts.dropped, 0);
    assert!(
        !report
            .entries
            .iter()
            .any(|entry| entry.code == "export.page_setup_not_written"),
        "every named setup is written: {:?}",
        report.entries
    );

    let acad = DxfReader::from_reader(Cursor::new(bytes.clone()))
        .expect("reader")
        .read()
        .expect("the export re-reads");
    assert_eq!(
        named_setup_entries(&acad),
        vec![
            (
                "Plot A3".to_string(),
                "ISO_A3_(297.00_x_420.00_MM)".to_string(),
                "DWG To PDF.pc3".to_string(),
                "monochrome.ctb".to_string(),
                1,
            ),
            (
                "Plot A4".to_string(),
                "ISO_A4_(210.00_x_297.00_MM)".to_string(),
                String::new(),
                String::new(),
                1,
            ),
        ],
        "two standalone PLOTSETTINGS objects live in ACAD_PLOTSETTINGS in save order"
    );
    // The dictionary-owned objects point at the dictionary and carry the setup
    // name as their page name; the layout's own record still binds Plot A3.
    let root = acad.named_objects_dictionary().expect("root dictionary");
    let dictionary = root
        .get("ACAD_PLOTSETTINGS")
        .expect("the root dictionary names ACAD_PLOTSETTINGS");
    let Some(acadrust::objects::ObjectType::Dictionary(dict)) = acad.objects.get(&dictionary)
    else {
        panic!("ACAD_PLOTSETTINGS is a dictionary");
    };
    for (name, handle) in &dict.entries {
        let Some(acadrust::objects::ObjectType::PlotSettings(settings)) = acad.objects.get(handle)
        else {
            panic!("entry {name} names a PlotSettings object");
        };
        assert_eq!(settings.owner, dictionary);
        assert_eq!(settings.page_name, *name);
    }
    let layout = find_layout(&acad, "Layout1");
    assert_eq!(layout.plot_printer_name, "DWG To PDF.pc3");
    assert_eq!(layout.plot_style_sheet, "monochrome.ctb");
    assert_eq!(layout.plot_page_name, "Plot A3");

    let imported = import_page_setup(&bytes);
    assert_eq!(
        imported.database.page_setups(),
        &block,
        "the named library is read back field for field"
    );
    let imported_layout = imported
        .database
        .layouts()
        .find(|layout| layout.name == "Layout1")
        .expect("Layout1 is imported");
    let stored = imported
        .database
        .plot_settings(imported_layout.id)
        .expect("the layout record is imported");
    let mut expected = layout_record;
    expected.layout = imported_layout.id;
    expected.provenance = cad_db::PlotProvenance::Imported;
    assert_eq!(stored, &expected);

    let codes = diagnostic_codes(&imported);
    assert!(
        codes.contains(&"import.plot_style_unsupported"),
        "the named setup's CTB reference stays reported: {codes:?}"
    );
    for code in [
        "import.page_setup_library_unsupported",
        "import.plot_scale_unsupported",
        "import.plot_offset_unsupported",
        "import.plot_window_unsupported",
        "import.plot_view_unsupported",
        "import.plot_flags_unsupported",
    ] {
        assert!(
            !codes.contains(&code),
            "a fully modelled library must not report {code}: {codes:?}"
        );
    }
}

#[test]
fn the_named_page_setup_library_round_trips_through_dwg() {
    let (_a3, _a4, block) = library_fixture();
    let db = db_with_layouts_and_library(&[("Layout1", None)], Some(block.clone()));
    let (bytes, report) = export_db_format(&db, ExportFormat::Dwg);
    assert_eq!(report.counts.dropped, 0);

    let imported = import_page_setup(&bytes);
    assert_eq!(
        imported.database.page_setups(),
        &block,
        "the DWG carries the named page-setup library"
    );
    let codes = diagnostic_codes(&imported);
    assert!(
        codes.contains(&"import.plot_style_unsupported"),
        "the CTB reference is still reported: {codes:?}"
    );
    for code in [
        "import.page_setup_library_unsupported",
        "import.plot_scale_unsupported",
        "import.plot_offset_unsupported",
        "import.plot_window_unsupported",
        "import.plot_view_unsupported",
        "import.plot_flags_unsupported",
    ] {
        assert!(
            !codes.contains(&code),
            "a fully modelled library must not report {code}: {codes:?}"
        );
    }
}

#[test]
fn named_page_setup_rows_that_cannot_be_stored_are_reported_and_skipped() {
    // A synthetic document whose ACAD_PLOTSETTINGS dictionary holds a modelled
    // row, a row with unmodelled plot fields (fit scale, rendered shade plot), a
    // row with an invalid zero paper size, a duplicate key, and an entry that
    // names a non-PlotSettings object. Only the modelled row is stored; every
    // other row is a named finding.
    let mut doc = acadrust::CadDocument::new();
    let dictionary = doc.header.acad_plotsettings_dict_handle;
    let layout_handle = doc
        .objects
        .iter()
        .find_map(|(handle, object)| match object {
            acadrust::objects::ObjectType::Layout(layout) if layout.name == "Layout1" => {
                Some(*handle)
            }
            _ => None,
        })
        .expect("Layout1 exists");

    let mut fit = acadrust::objects::PlotSettings::new("Fit");
    fit.handle = doc.allocate_handle();
    fit.owner = dictionary;
    fit.paper_size = "ISO_A4_(210.00_x_297.00_MM)".into();
    fit.paper_width = 210.0;
    fit.paper_height = 297.0;
    fit.paper_units = acadrust::objects::PlotPaperUnits::Millimeters;
    fit.scale_type = acadrust::objects::ScaledType::ScaleToFit;
    fit.shade_plot_mode = acadrust::objects::ShadePlotMode::Rendered;
    let fit_handle = fit.handle;
    doc.objects.insert(
        fit_handle,
        acadrust::objects::ObjectType::PlotSettings(Box::new(fit)),
    );

    let mut bad = acadrust::objects::PlotSettings::new("BadRow");
    bad.handle = doc.allocate_handle();
    bad.owner = dictionary;
    let bad_handle = bad.handle;
    doc.objects.insert(
        bad_handle,
        acadrust::objects::ObjectType::PlotSettings(Box::new(bad)),
    );

    let Some(acadrust::objects::ObjectType::Dictionary(dict)) = doc.objects.get_mut(&dictionary)
    else {
        panic!("ACAD_PLOTSETTINGS is a dictionary");
    };
    dict.add_entry("Fit", fit_handle);
    dict.add_entry("fit", fit_handle);
    dict.add_entry("BadRow", bad_handle);
    dict.add_entry("Ghost", layout_handle);

    let bytes = acadrust::DxfWriter::new(&doc)
        .write_to_vec()
        .expect("write synthetic DXF");
    let imported = import_page_setup(&bytes);
    let library = imported.database.page_setups();
    assert_eq!(library.len(), 1, "only the valid modelled row is stored");
    assert_eq!(library.setups()[0].name, "Fit");
    assert_eq!(library.setups()[0].paper_width, 210.0);

    let library_findings: Vec<&str> = imported
        .report
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "import.page_setup_library_unsupported")
        .map(|diagnostic| diagnostic.message.as_str())
        .collect();
    assert!(
        library_findings
            .iter()
            .any(|message| message.contains("BadRow")),
        "the invalid row is named: {library_findings:?}"
    );
    assert!(
        library_findings
            .iter()
            .any(|message| message.contains("Ghost") && message.contains("not a PLOTSETTINGS")),
        "the dangling entry is named: {library_findings:?}"
    );
    assert!(
        library_findings
            .iter()
            .any(|message| message.contains("more than once")),
        "the duplicate key is named: {library_findings:?}"
    );
    let codes = diagnostic_codes(&imported);
    assert!(codes.contains(&"import.plot_scale_unsupported"));
    assert!(codes.contains(&"import.shade_plot_unsupported"));
    let subject = imported
        .report
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "import.plot_scale_unsupported")
        .expect("the fit row reports its scale");
    assert!(
        subject.message.starts_with("named page setup 'Fit'"),
        "{}",
        subject.message
    );
    assert!(matches!(
        imported.report.completeness,
        Completeness::Partial(_)
    ));
}
