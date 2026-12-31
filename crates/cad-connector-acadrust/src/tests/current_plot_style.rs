//! Current plot style import (`$CEPSNTYPE` / `$CEPSNID` / `$PSTYLEMODE`).
//!
//! Synthesised acadrust documents only: the writer emits the header and the
//! `ACAD_PLOTSTYLENAME` dictionary, and the importer must preserve the resolved
//! selection (named style key, dictionary default, ByBlock, ByLayer) and the
//! plot style mode, or fall back to ByLayer with a stable diagnostic when the
//! header cannot be resolved.

use super::*;

fn import_drawing(bytes: Vec<u8>) -> ImportedDrawing {
    AcadrustImporter::new()
        .import(&request(bytes), &|| false)
        .expect("synthetic drawing imports")
}

/// Register `name` as a placeholder entry in the document's
/// `ACAD_PLOTSTYLENAME` dictionary and return the placeholder handle.
fn add_placeholder(doc: &mut acadrust::CadDocument, name: &str) -> acadrust::Handle {
    let dictionary = doc.header.acad_plotstylename_dict_handle;
    let handle = doc.allocate_handle();
    doc.objects.insert(
        handle,
        acadrust::objects::ObjectType::PlaceHolder(acadrust::objects::PlaceHolder {
            handle,
            owner: dictionary,
        }),
    );
    if let Some(acadrust::objects::ObjectType::DictionaryWithDefault(dict)) =
        doc.objects.get_mut(&dictionary)
    {
        dict.entries.push((name.to_string(), handle));
    }
    handle
}

/// A document whose header carries the given plot style mode/type/handle; a
/// `named` style is registered as a placeholder entry and pointed at.
fn synthetic_doc(
    plotstyle_mode: bool,
    current_type: i16,
    handle: Option<acadrust::Handle>,
    named: Option<&str>,
) -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();
    let handle = match named {
        Some(name) => Some(add_placeholder(&mut doc, name)),
        None => handle,
    };
    doc.header.plotstyle_mode = plotstyle_mode;
    doc.header.current_plotstyle_type = current_type;
    if let Some(handle) = handle {
        doc.header.current_plotstyle_handle = handle;
    }
    doc
}

fn dxf_bytes(doc: &acadrust::CadDocument) -> Vec<u8> {
    acadrust::DxfWriter::new(doc)
        .write_to_vec()
        .expect("write synthetic DXF")
}

fn set_layout_plot_style_sheet(doc: &mut acadrust::CadDocument, style_sheet: &str) {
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
}

#[test]
fn a_named_current_plot_style_is_preserved_on_import() {
    let doc = synthetic_doc(false, 3, None, Some("StyleA"));
    let drawing = import_drawing(dxf_bytes(&doc));
    assert_eq!(
        drawing.database.plot_style().mode,
        cad_db::PlotStyleMode::Named
    );
    assert_eq!(
        drawing.database.plot_style().current,
        cad_db::CurrentPlotStyle::Named {
            name: "StyleA".into()
        }
    );
    assert!(
        !drawing
            .report
            .diagnostics
            .iter()
            .any(|d| d.code.starts_with("import.current_plot_style")),
        "a resolved named style is preserved, not reported lost: {:?}",
        drawing.report.diagnostics
    );
    assert!(
        !drawing
            .report
            .diagnostics
            .iter()
            .any(|d| d.code == "import.plot_style_unsupported"),
        "no plot-style-sheet was referenced, so the narrowed finding must not fire"
    );
}

#[test]
fn the_dictionary_default_and_by_block_selections_are_preserved() {
    // `$CEPSNTYPE` 2 resolves the dictionary default (the default document's
    // ACAD_PLOTSTYLENAME default is the Normal placeholder).
    let default_doc = synthetic_doc(false, 2, None, None);
    let default_drawing = import_drawing(dxf_bytes(&default_doc));
    assert_eq!(
        default_drawing.database.plot_style().mode,
        cad_db::PlotStyleMode::Named
    );
    assert_eq!(
        default_drawing.database.plot_style().current,
        cad_db::CurrentPlotStyle::DictionaryDefault {
            name: "Normal".into()
        }
    );
    assert!(!default_drawing
        .report
        .diagnostics
        .iter()
        .any(|d| d.code.starts_with("import.current_plot_style")));

    // `$CEPSNTYPE` 1 is ByBlock; color-dependent mode stays the default.
    let by_block_doc = synthetic_doc(true, 1, None, None);
    let by_block_drawing = import_drawing(dxf_bytes(&by_block_doc));
    assert_eq!(
        by_block_drawing.database.plot_style(),
        &cad_db::DocumentPlotStyle {
            mode: cad_db::PlotStyleMode::ColorDependent,
            current: cad_db::CurrentPlotStyle::ByBlock,
        }
    );
    assert!(!by_block_drawing
        .report
        .diagnostics
        .iter()
        .any(|d| d.code.starts_with("import.current_plot_style")));
}

#[test]
fn an_ordinary_document_keeps_the_default_plot_style_without_findings() {
    let doc = acadrust::CadDocument::new();
    let drawing = import_drawing(dxf_bytes(&doc));
    assert!(drawing.database.plot_style().is_default());
    assert!(!drawing
        .report
        .diagnostics
        .iter()
        .any(|d| d.code.starts_with("import.current_plot_style")
            || d.code == "import.plot_style_unsupported"));
}

#[test]
fn a_dangling_current_plot_style_handle_falls_back_to_bylayer_with_a_diagnostic() {
    let dangling = acadrust::Handle::new(0xFFFF_FFFE);
    let doc = synthetic_doc(false, 3, Some(dangling), None);
    let drawing = import_drawing(dxf_bytes(&doc));
    assert_eq!(
        drawing.database.plot_style().mode,
        cad_db::PlotStyleMode::Named,
        "the plot style mode itself is still preserved"
    );
    assert_eq!(
        drawing.database.plot_style().current,
        cad_db::CurrentPlotStyle::ByLayer,
        "an unresolvable CPSNID falls back to ByLayer"
    );
    let finding = drawing
        .report
        .diagnostics
        .iter()
        .find(|d| d.code == "import.current_plot_style_dangling")
        .expect("a dangling handle yields a named diagnostic");
    assert!(
        finding.message.contains("0xFFFFFFFE"),
        "{}",
        finding.message
    );
    assert!(
        !drawing
            .report
            .diagnostics
            .iter()
            .any(|d| d.code == "import.plot_style_unsupported"),
        "the fallback diagnostic is its own code, not the CTB/STB sheet finding"
    );
}

#[test]
fn a_dictionary_default_without_a_resolvable_default_entry_falls_back_with_a_diagnostic() {
    // An empty ACAD_PLOTSTYLENAME dictionary-with-default: no entry names the
    // default handle, so `$CEPSNTYPE` 2 cannot be resolved to a name.
    let mut doc = acadrust::CadDocument::new();
    let dictionary = doc.header.acad_plotstylename_dict_handle;
    if let Some(acadrust::objects::ObjectType::DictionaryWithDefault(dict)) =
        doc.objects.get_mut(&dictionary)
    {
        dict.default_handle = acadrust::Handle::new(0xFFFF_FFFD);
    }
    doc.header.plotstyle_mode = false;
    doc.header.current_plotstyle_type = 2;
    let drawing = import_drawing(dxf_bytes(&doc));
    assert_eq!(
        drawing.database.plot_style().current,
        cad_db::CurrentPlotStyle::ByLayer
    );
    assert!(drawing
        .report
        .diagnostics
        .iter()
        .any(|d| d.code == "import.current_plot_style_dangling"));
}

#[test]
fn an_unknown_current_plot_style_type_falls_back_to_bylayer_with_a_diagnostic() {
    let doc = synthetic_doc(true, 9, None, None);
    let drawing = import_drawing(dxf_bytes(&doc));
    assert_eq!(
        drawing.database.plot_style().current,
        cad_db::CurrentPlotStyle::ByLayer
    );
    let finding = drawing
        .report
        .diagnostics
        .iter()
        .find(|d| d.code == "import.current_plot_style_unsupported")
        .expect("an unknown $CEPSNTYPE yields a named diagnostic");
    assert!(
        finding.message.contains("$CEPSNTYPE 9"),
        "{}",
        finding.message
    );
}

#[test]
fn a_preserved_named_current_plot_style_keeps_the_stb_sheet_finding() {
    // The current named style is now preserved, but the layout still names an
    // STB plot style table whose pen assignments are not applied: that finding
    // stays, and only the header selection's own diagnostics are absent.
    let mut doc = synthetic_doc(false, 3, None, Some("StyleA"));
    set_layout_plot_style_sheet(&mut doc, "acad.stb");
    let drawing = import_drawing(dxf_bytes(&doc));
    assert_eq!(
        drawing.database.plot_style().current,
        cad_db::CurrentPlotStyle::Named {
            name: "StyleA".into()
        }
    );
    assert!(drawing
        .report
        .diagnostics
        .iter()
        .any(|d| d.code == "import.plot_style_unsupported"));
    assert!(!drawing
        .report
        .diagnostics
        .iter()
        .any(|d| d.code.starts_with("import.current_plot_style")));
}

#[test]
fn a_dwg_current_plot_style_handle_is_resolved_to_its_name() {
    let doc = synthetic_doc(false, 3, None, Some("StyleA"));
    let bytes = acadrust::DwgWriter::write_to_vec(&doc).expect("write synthetic DWG");
    let drawing = import_drawing(bytes);
    assert_eq!(
        drawing.database.plot_style(),
        &cad_db::DocumentPlotStyle {
            mode: cad_db::PlotStyleMode::Named,
            current: cad_db::CurrentPlotStyle::Named {
                name: "StyleA".into()
            },
        }
    );
    assert!(!drawing
        .report
        .diagnostics
        .iter()
        .any(|d| d.code.starts_with("import.current_plot_style")));
}

#[test]
fn a_dangling_handle_falls_back_to_bylayer_and_the_fallback_round_trips() {
    let dangling = acadrust::Handle::new(0xFFFF_FFFE);
    let doc = synthetic_doc(false, 3, Some(dangling), None);
    let first = import_drawing(dxf_bytes(&doc));
    assert_eq!(
        first.database.plot_style().current,
        cad_db::CurrentPlotStyle::ByLayer
    );
    assert!(first
        .report
        .diagnostics
        .iter()
        .any(|d| d.code == "import.current_plot_style_dangling"));

    // The fallback state (named mode, ByLayer) exports as $CEPSNTYPE 0 +
    // $PSTYLEMODE 0 and re-imports unchanged: the loss was reported once and
    // the exported header is self-consistent.
    let (bytes, _) = crate::export::export(&crate::export::ExportRequest {
        database: &first.database,
        document_id: DocumentId(1),
        space: crate::export::ExportSpace::Model,
        format: crate::export::ExportFormat::DxfText,
        acis_version: crate::export::AcisVersion::default(),
        dxf_target: crate::export::DxfTarget::default(),
        limits: crate::export::ExportLimits::default(),
        units: None,
    })
    .expect("the fallback state exports");
    let second = import_drawing(bytes);
    assert_eq!(
        second.database.plot_style(),
        first.database.plot_style(),
        "the fallback state round-trips as named-mode ByLayer"
    );
    assert!(!second
        .report
        .diagnostics
        .iter()
        .any(|d| d.code.starts_with("import.current_plot_style")));
}
