#[test]
pub(crate) fn circle_clip_boundary_is_refused_because_chording_would_invent_geometry() {
    let mut circle = acadrust::entities::Circle::new();
    circle.center = acadrust::types::Vector3::new(50.0, 25.0, 0.0);
    circle.radius = 25.0;
    let mut viewport = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    circle.common.handle = acadrust::types::Handle::NULL;
    let mut doc = acadrust::CadDocument::new();
    let handle = doc
        .add_entity(EntityType::Circle(circle))
        .expect("the circle is accepted");
    viewport.clip_boundary_handle = handle;
    let pv = paper_viewport(&viewport, &doc).expect("still a content viewport");
    assert_eq!(refusal_code(&pv), viewport_clip_reason::UNSUPPORTED_ENTITY);
    // The message names the class and says why it is not approximated.
    let Completeness::Partial(reasons) = &pv.completeness else {
        panic!("expected Partial, got {:?}", pv.completeness);
    };
    assert!(reasons[0].contains("AcDbCircle"), "{reasons:?}");
    assert!(reasons[0].contains("chorded"), "{reasons:?}");
    assert_eq!(pv.clip, rectangle(0.0, 0.0, 100.0, 50.0));
}

// ---- DXF 331 VP Freeze import and unmodeled per-viewport state ----

fn layer_with_handle(name: &str, handle: u64) -> acadrust::tables::Layer {
    let mut layer = acadrust::tables::Layer::new(name);
    layer.handle = acadrust::types::Handle::new(handle);
    layer
}

fn layer_id_named(drawing: &ImportedDrawing, name: &str) -> LayerId {
    drawing
        .database
        .layers()
        .find(|layer| layer.name == name)
        .unwrap_or_else(|| panic!("imported layer {name:?} exists"))
        .id
}

fn diagnostic_codes(drawing: &ImportedDrawing) -> Vec<&str> {
    drawing
        .report
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect()
}

fn imported_viewports(drawing: &ImportedDrawing) -> Vec<&cad_db::PaperViewport> {
    drawing
        .database
        .layouts()
        .flat_map(|layout| layout.viewports.iter())
        .collect()
}

#[test]
pub(crate) fn dxf_331_frozen_layers_import_as_per_viewport_overrides_across_viewports_and_layers() {
    let mut doc = acadrust::CadDocument::new();
    let walls = layer_with_handle("WALLS", 0x50);
    let dims = layer_with_handle("DIMS", 0x51);
    let walls_handle = walls.handle;
    let dims_handle = dims.handle;
    doc.layers.add_or_replace(walls);
    doc.layers.add_or_replace(dims);

    let mut frozen_both = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    frozen_both.id = 2;
    frozen_both.frozen_layers = vec![walls_handle, dims_handle];
    let mut frozen_dims = top_viewport((50.0, 75.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    frozen_dims.id = 3;
    frozen_dims.frozen_layers = vec![dims_handle];
    let mut thawed = top_viewport((50.0, 125.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    thawed.id = 4;
    thawed.frozen_layers = Vec::new();

    doc.add_entity_to_layout(EntityType::Viewport(Box::new(frozen_both)), "Layout1")
        .expect("first content viewport");
    doc.add_entity_to_layout(EntityType::Viewport(Box::new(frozen_dims)), "Layout1")
        .expect("second content viewport");
    doc.add_entity_to_layout(EntityType::Viewport(Box::new(thawed)), "Layout1")
        .expect("third content viewport");

    let drawing = import_document(&doc);
    let viewports = imported_viewports(&drawing);
    assert_eq!(viewports.len(), 3);
    let walls_id = layer_id_named(&drawing, "WALLS");
    let dims_id = layer_id_named(&drawing, "DIMS");

    assert_eq!(
        viewports[0].layer_overrides.get(&walls_id),
        Some(&true),
        "DXF 331 freezes WALLS in viewport 0"
    );
    assert_eq!(viewports[0].layer_overrides.get(&dims_id), Some(&true));
    assert_eq!(viewports[0].layer_overrides.len(), 2);

    assert_eq!(viewports[1].layer_overrides.get(&walls_id), None);
    assert_eq!(
        viewports[1].layer_overrides.get(&dims_id),
        Some(&true),
        "the same layer can be frozen in one viewport only"
    );
    assert!(
        viewports[2].layer_overrides.is_empty(),
        "a layer absent from 331 stays at its default (not overridden)"
    );
    for viewport in &viewports {
        assert_eq!(
            viewport.completeness,
            Completeness::Complete,
            "a fully resolved 331 list is real imported state"
        );
    }
    assert!(
        !diagnostic_codes(&drawing)
            .iter()
            .any(|code| code.contains("viewport_frozen")),
        "resolved 331 handles report no viewport loss: {:?}",
        diagnostic_codes(&drawing)
    );
}

#[test]
pub(crate) fn dangling_dxf_331_frozen_layer_handle_keeps_known_overrides_and_is_reported() {
    let mut doc = acadrust::CadDocument::new();
    let walls = layer_with_handle("WALLS", 0x50);
    let walls_handle = walls.handle;
    doc.layers.add_or_replace(walls);

    let mut viewport = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    viewport.id = 2;
    viewport.frozen_layers = vec![walls_handle, acadrust::types::Handle::new(0x999)];
    doc.add_entity_to_layout(EntityType::Viewport(Box::new(viewport)), "Layout1")
        .expect("content viewport");

    let drawing = import_document(&doc);
    let viewport = only_viewport(&drawing);
    let walls_id = layer_id_named(&drawing, "WALLS");
    assert_eq!(
        viewport.layer_overrides.get(&walls_id),
        Some(&true),
        "resolved handles are still imported"
    );
    assert_eq!(
        viewport.layer_overrides.len(),
        1,
        "a dangling handle never invents an override"
    );
    let Completeness::Partial(reasons) = &viewport.completeness else {
        panic!("expected Partial, got {:?}", viewport.completeness);
    };
    assert!(
        reasons
            .iter()
            .any(|reason| reason.contains(viewport_reason::FROZEN_LAYER_UNRESOLVED)),
        "{reasons:?}"
    );
    let codes = diagnostic_codes(&drawing);
    assert!(
        codes.contains(&viewport_reason::FROZEN_LAYER_UNRESOLVED),
        "the dangling layer handle is a stable diagnostic: {codes:?}"
    );
    assert!(matches!(
        drawing.report.completeness,
        Completeness::Partial(_)
    ));
}

#[test]
pub(crate) fn xrecord_layer_property_overrides_are_reported_and_keep_the_vp_freeze() {
    use acadrust::objects::{KnownXRecordKind, XRecordValue};

    let mut doc = acadrust::CadDocument::new();
    let walls = layer_with_handle("WALLS", 0x50);
    let walls_handle = walls.handle;
    doc.layers.add_or_replace(walls);

    let mut viewport = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    viewport.id = 2;
    viewport.frozen_layers = vec![walls_handle];
    let viewport_handle = doc
        .add_entity_to_layout(EntityType::Viewport(Box::new(viewport)), "Layout1")
        .expect("content viewport");

    assert!(doc.set_layer_viewport_override(
        walls_handle,
        KnownXRecordKind::LayerViewportColorOverride,
        viewport_handle,
        XRecordValue::Int32(0x00FF0000),
    ));
    assert!(doc.set_layer_viewport_override(
        walls_handle,
        KnownXRecordKind::LayerViewportLinetypeOverride,
        viewport_handle,
        XRecordValue::Handle(acadrust::types::Handle::new(0x60)),
    ));
    assert!(doc.set_layer_viewport_override(
        walls_handle,
        KnownXRecordKind::LayerViewportLineweightOverride,
        viewport_handle,
        XRecordValue::Int32(35),
    ));
    assert!(doc.set_layer_viewport_override(
        walls_handle,
        KnownXRecordKind::LayerViewportAlphaOverride,
        viewport_handle,
        XRecordValue::Int32(0x33),
    ));

    let drawing = import_document(&doc);
    let viewport = only_viewport(&drawing);
    let walls_id = layer_id_named(&drawing, "WALLS");
    assert_eq!(
        viewport.layer_overrides.get(&walls_id),
        Some(&true),
        "the real 331 freeze is not discarded by the unsupported property overrides"
    );
    let codes = diagnostic_codes(&drawing);
    for expected in [
        viewport_reason::LAYER_COLOR_OVERRIDE_UNSUPPORTED,
        viewport_reason::LAYER_LINETYPE_OVERRIDE_UNSUPPORTED,
        viewport_reason::LAYER_LINEWEIGHT_OVERRIDE_UNSUPPORTED,
        viewport_reason::LAYER_TRANSPARENCY_OVERRIDE_UNSUPPORTED,
    ] {
        assert!(codes.contains(&expected), "missing {expected} in {codes:?}");
    }
    assert!(
        matches!(viewport.completeness, Completeness::Partial(_)),
        "unmodeled overrides make the viewport Partial"
    );
    assert!(matches!(
        drawing.report.completeness,
        Completeness::Partial(_)
    ));
}

#[test]
pub(crate) fn viewport_style_sheet_is_reported_not_applied() {
    let mut viewport = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    viewport.id = 2;
    viewport.style_sheet = "monochrome.ctb".into();
    let doc = document_with_viewport(None, viewport);
    let drawing = import_document(&doc);
    let viewport = only_viewport(&drawing);
    assert_eq!(
        refusal_code(viewport),
        viewport_reason::STYLE_SHEET_UNSUPPORTED,
        "the plot style sheet is named explicitly"
    );
    let codes = diagnostic_codes(&drawing);
    assert!(
        codes.contains(&viewport_reason::STYLE_SHEET_UNSUPPORTED),
        "{codes:?}"
    );
    assert!(matches!(
        drawing.report.completeness,
        Completeness::Partial(_)
    ));
}

#[test]
pub(crate) fn every_viewport_loss_reason_becomes_a_diagnostic() {
    let mut viewport = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    viewport.id = 2;
    viewport.twist_angle = std::f64::consts::FRAC_PI_4;
    viewport.style_sheet = "acad.ctb".into();
    viewport.frozen_layers = vec![acadrust::types::Handle::new(0x777)];
    let doc = document_with_viewport(None, viewport);
    let drawing = import_document(&doc);
    let codes = diagnostic_codes(&drawing);
    for expected in [
        "import.viewport_unsupported",
        viewport_reason::STYLE_SHEET_UNSUPPORTED,
        viewport_reason::FROZEN_LAYER_UNRESOLVED,
    ] {
        assert!(codes.contains(&expected), "missing {expected} in {codes:?}");
    }
}

#[test]
pub(crate) fn dwg_round_trip_reports_the_same_unmodeled_viewport_overrides() {
    use acadrust::objects::{KnownXRecordKind, XRecordValue};

    let mut doc = acadrust::CadDocument::new();
    let walls = layer_with_handle("WALLS", 0x50);
    let walls_handle = walls.handle;
    doc.layers.add_or_replace(walls);

    // DWG keeps no viewport IDs; acadrust numbers the overall paper-space
    // viewport as 1 and the authored viewports after it. A synthetic file needs
    // that overall sheet viewport too, otherwise the lone content viewport is
    // renumbered to 1 on read and the importer rightly treats it as the sheet
    // rather than a model window (leaving its override with no target content
    // viewport, reported as `import.viewport_layer_override_unresolved`).
    let mut sheet = top_viewport((0.0, 0.0), 100.0, 100.0, 100.0, (0.0, 0.0));
    sheet.id = 1;
    doc.add_entity_to_layout(EntityType::Viewport(Box::new(sheet)), "Layout1")
        .expect("overall paper-space viewport");
    let mut viewport = top_viewport((50.0, 25.0), 100.0, 50.0, 5000.0, (10.0, 20.0));
    viewport.id = 2;
    let viewport_handle = doc
        .add_entity_to_layout(EntityType::Viewport(Box::new(viewport)), "Layout1")
        .expect("content viewport");
    assert!(doc.set_layer_viewport_override(
        walls_handle,
        KnownXRecordKind::LayerViewportColorOverride,
        viewport_handle,
        XRecordValue::Int32(0x0000FF00),
    ));

    let bytes = acadrust::DwgWriter::write_to_vec(&doc).expect("write synthetic DWG");
    let drawing = AcadrustImporter::new()
        .import(&request(bytes), &|| false)
        .expect("the synthetic DWG imports");
    let codes: Vec<&str> = drawing
        .report
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert!(
        codes.contains(&viewport_reason::LAYER_COLOR_OVERRIDE_UNSUPPORTED),
        "a DWG carries the same unmodeled override report: {codes:?}"
    );
}
