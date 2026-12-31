//! Named layer-state (`ACAD_LAYERSTATES` dictionary) import.
//!
//! acadrust exposes the native layer states as semantic data; this build maps
//! the properties its `DocumentLayerStates` rows can express and skips (with a
//! named `import.layer_state_*` finding) any state that would need a guess, a
//! truncation or an approximation.

use super::*;
use cad_db::{
    DocumentLayerStates, LayerAttributes, LayerColor, LayerLineWeight, NamedLayerStateRecord,
    LAYER_STATE_SPACE_MODEL,
};
use std::collections::BTreeMap;

/// A source drawing with layers `0` and `Walls` and one captured state.
///
/// `Walls` carries non-default flags, an ACI colour, a concrete lineweight, a
/// plot-style name and an explicit alpha. Layer `0` stays at the document's
/// default (`LineWeight::Default`, empty plot style → `Color_7` at capture).
fn source_document() -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();
    let mut walls = acadrust::tables::Layer::new("Walls");
    walls.handle = doc.allocate_handle();
    walls.flags.off = true;
    walls.flags.frozen = true;
    walls.flags.frozen_in_new_viewport = true;
    walls.flags.locked = true;
    walls.is_plottable = false;
    walls.color = acadrust::Color::Index(1);
    walls.line_type = "Continuous".into();
    walls.line_weight = acadrust::LineWeight::Value(35);
    walls.plot_style = "Normal".into();
    walls.transparency = acadrust::Transparency::Explicit(51);
    doc.layers.add(walls).unwrap();
    let walls_handle = doc.layers.get("Walls").unwrap().handle;
    doc.header.current_layer_handle = walls_handle;
    doc.header.current_layer_name = "Walls".into();
    doc.capture_layer_state("Plan A", "imported state");
    doc
}

/// The stored row attributes the captured state maps onto.
fn expected_attributes() -> BTreeMap<LayerId, LayerAttributes> {
    BTreeMap::from([
        (
            LayerId(0),
            LayerAttributes {
                lineweight: LayerLineWeight::Default,
                plot_style: Some("Color_7".into()),
                ..LayerAttributes::default()
            },
        ),
        (
            LayerId(1),
            LayerAttributes {
                off: true,
                frozen: true,
                frozen_in_new_viewport: true,
                locked: true,
                plottable: false,
                color: LayerColor {
                    aci: Some(1),
                    rgb: [255, 0, 0],
                },
                linetype: "Continuous".into(),
                lineweight: LayerLineWeight::Hundredths(35),
                opacity: crate::style::dwg_transparency_to_opacity(51),
                plot_style: Some("Normal".into()),
                ..LayerAttributes::default()
            },
        ),
    ])
}

#[test]
fn native_layer_states_import_through_dxf_and_dwg() {
    let doc = source_document();
    let expected = DocumentLayerStates::new(vec![NamedLayerStateRecord {
        name: "Plan A".into(),
        description: "imported state".into(),
        // `capture_layer_state` stores `LayerStateMask::SUPPORTED` (0x5FF: the
        // ten supported bits, without CURRENT_VIEWPORT).
        restore_mask: 0x5FF,
        space_raw: LAYER_STATE_SPACE_MODEL,
        attributes: expected_attributes(),
        active_layer: LayerId(1),
        overrides: BTreeMap::new(),
    }])
    .unwrap();
    let dxf = acadrust::DxfWriter::new(&doc)
        .write_to_vec()
        .expect("write DXF");
    let dwg = acadrust::DwgWriter::write_to_vec(&doc).expect("write DWG");
    for (label, bytes) in [("dxf", dxf), ("dwg", dwg)] {
        let imported = AcadrustImporter::new()
            .import(&request(bytes), &|| false)
            .expect("synthetic drawing imports");
        assert_eq!(imported.database.layer_states(), &expected, "{label}");
        assert!(
            imported
                .database
                .layer_states()
                .states()
                .iter()
                .all(|state| state.overrides.is_empty()),
            "{label}: a native layer state carries no session overrides"
        );
        assert!(
            !imported
                .report
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code.starts_with("import.layer_state")),
            "{label}: a representable state imports cleanly: {:?}",
            imported.report.diagnostics
        );
    }
}

#[test]
fn a_layer_state_with_an_unmodelled_property_is_skipped_and_reported() {
    let mut doc = acadrust::CadDocument::new();
    let mut branded = acadrust::tables::Layer::new("Branded");
    branded.handle = doc.allocate_handle();
    branded.color = acadrust::Color::Rgb {
        r: 12,
        g: 34,
        b: 56,
    };
    branded.color_name = Some("Accent".into());
    branded.book_name = Some("Brand colors".into());
    doc.layers.add(branded).unwrap();
    doc.capture_layer_state("Branded State", "");
    // Drop the colour-book identity so the second state is representable; the
    // first state already captured it in its own XRecord rows.
    let layer = doc.layers.get_mut("Branded").unwrap();
    layer.color_name = None;
    layer.book_name = None;
    doc.capture_layer_state("Plain", "");

    let bytes = acadrust::DxfWriter::new(&doc)
        .write_to_vec()
        .expect("write DXF");
    let imported = AcadrustImporter::new()
        .import(&request(bytes), &|| false)
        .expect("synthetic drawing imports");
    let names: Vec<&str> = imported
        .database
        .layer_states()
        .states()
        .iter()
        .map(|state| state.name.as_str())
        .collect();
    assert_eq!(
        names,
        vec!["Plain"],
        "the unrepresentable state is skipped, the representable one kept"
    );
    let finding = imported
        .report
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "import.layer_state_unsupported")
        .expect("the skipped state yields an explicit Unsupported finding");
    assert!(
        finding.message.contains("Branded State"),
        "{}",
        finding.message
    );
    assert!(
        finding.message.contains("Accent") || finding.message.contains("Brand colors"),
        "{}",
        finding.message
    );
    assert!(matches!(
        imported.report.completeness,
        Completeness::Partial(_)
    ));
}

#[test]
fn more_than_the_cap_keeps_the_first_32_and_reports_the_rest() {
    let mut doc = acadrust::CadDocument::new();
    for index in 0..=cad_db::LAYER_STATE_CAP {
        doc.capture_layer_state(format!("State {index:02}"), "");
    }
    let bytes = acadrust::DxfWriter::new(&doc)
        .write_to_vec()
        .expect("write DXF");
    let imported = AcadrustImporter::new()
        .import(&request(bytes), &|| false)
        .expect("synthetic drawing imports");
    let states = imported.database.layer_states().states();
    assert_eq!(states.len(), cad_db::LAYER_STATE_CAP);
    assert_eq!(states[0].name, "State 00");
    assert_eq!(
        states[cad_db::LAYER_STATE_CAP - 1].name,
        format!("State {:02}", cad_db::LAYER_STATE_CAP - 1)
    );
    let finding = imported
        .report
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "import.layer_state_capacity")
        .expect("the excess beyond the cap is reported");
    assert!(
        finding.message.contains("State 32"),
        "the first skipped state is named: {}",
        finding.message
    );
    assert!(matches!(
        imported.report.completeness,
        Completeness::Partial(_)
    ));
}

/// One native row for `layer_handle`, with concrete values that map onto the
/// stored row model (so only the name/handle under test can make it skip).
fn native_row(layer_handle: acadrust::Handle, layer_name: &str) -> acadrust::LayerStateLayer {
    acadrust::LayerStateLayer {
        layer_handle,
        layer_name: layer_name.into(),
        off: false,
        frozen: false,
        locked: false,
        plottable: true,
        new_viewport_frozen: false,
        color: acadrust::Color::Index(7),
        color_name: None,
        book_name: None,
        line_type: "Continuous".into(),
        line_weight: acadrust::LineWeight::ByLayer,
        plot_style: "Color_7".into(),
        transparency: Some(acadrust::Transparency::Explicit(0)),
    }
}

#[test]
fn an_invalid_layer_state_name_is_skipped_and_reported() {
    let mut doc = acadrust::CadDocument::new();
    let layer0 = doc.layers.get("0").unwrap().handle;
    doc.store_layer_state(acadrust::LayerState {
        name: " Bad".into(),
        description: String::new(),
        mask: acadrust::LayerStateMask::SUPPORTED,
        hidden: false,
        current_layer: "0".into(),
        layers: vec![native_row(layer0, "0")],
    });
    let bytes = acadrust::DxfWriter::new(&doc)
        .write_to_vec()
        .expect("write DXF");
    let imported = AcadrustImporter::new()
        .import(&request(bytes), &|| false)
        .expect("synthetic drawing imports");
    assert!(
        imported.database.layer_states().is_empty(),
        "a state whose name is not trimmed is not stored"
    );
    let finding = imported
        .report
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "import.layer_state_name_invalid")
        .expect("the invalid name is reported");
    assert!(finding.message.contains(" Bad"), "{}", finding.message);
    assert!(matches!(
        imported.report.completeness,
        Completeness::Partial(_)
    ));
}

#[test]
fn a_state_row_naming_a_missing_layer_is_skipped_with_a_named_finding() {
    let mut doc = acadrust::CadDocument::new();
    let layer0 = doc.layers.get("0").unwrap().handle;
    doc.store_layer_state(acadrust::LayerState {
        name: "Ghost State".into(),
        description: String::new(),
        mask: acadrust::LayerStateMask::SUPPORTED,
        hidden: false,
        current_layer: "0".into(),
        layers: vec![
            native_row(layer0, "0"),
            native_row(acadrust::Handle::new(0xDEAD), "Ghost"),
        ],
    });
    let bytes = acadrust::DxfWriter::new(&doc)
        .write_to_vec()
        .expect("write DXF");
    let imported = AcadrustImporter::new()
        .import(&request(bytes), &|| false)
        .expect("synthetic drawing imports");
    assert!(
        imported.database.layer_states().is_empty(),
        "a state with a row outside the layer table is not stored"
    );
    let finding = imported
        .report
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "import.layer_state_layer_missing")
        .expect("the missing layer row is reported");
    assert!(
        finding.message.contains("Ghost State"),
        "{}",
        finding.message
    );
    assert!(finding.message.contains("DEAD"), "{}", finding.message);
    assert!(matches!(
        imported.report.completeness,
        Completeness::Partial(_)
    ));
}
