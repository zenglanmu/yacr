//! Non-block `ADCINSERT` source extraction contracts.
//!
//! Fixtures are synthetic drawings written by acadrust's own writer (or built
//! through `DrawingDatabaseBuilder`), so the rows are real definitions. The
//! tests pin the selected layer/linetype/text-style extraction, the layer
//! linetype dependency, the `definition_missing`/`definition_unsupported`
//! refusals and the supported kind aliases.

use super::*;
use crate::design_center_definition::{
    extract_definition_from_database, extract_design_center_definition,
    DesignCenterDefinitionKind, ADCINSERT_DEFINITION_MISSING,
    ADCINSERT_DEFINITION_UNSUPPORTED,
};
use cad_db::{
    DrawingDatabaseBuilder, Layer, LayerAttributes, LayerColor, LineType, LinetypePattern, Style,
    StyleAttributes,
};
use cad_domain::{DatabaseId, LayerId, LinetypeId, StyleId};

/// Synthetic source drawing carrying:
/// * linetype `DASHED` (0.5 dash, 0.25 gap, cycle 0.75);
/// * layer `WALLS` (off, ACI 1 red, linetype `DASHED`);
/// * text style `NOTES` (`txt.shx`).
fn source_document() -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();

    let mut dashed = acadrust::tables::LineType::new("DASHED");
    dashed.add_element(acadrust::tables::LineTypeElement::dash(0.5));
    dashed.add_element(acadrust::tables::LineTypeElement::space(0.25));
    dashed.pattern_length = 0.75;
    doc.line_types.add_or_replace(dashed);

    let mut walls = acadrust::tables::Layer::new("WALLS");
    walls.flags.off = true;
    walls.color = acadrust::Color::Index(1);
    walls.line_type = "DASHED".to_string();
    doc.layers.add_or_replace(walls);

    let mut notes = acadrust::tables::TextStyle::new("NOTES");
    notes.handle = doc.allocate_handle();
    notes.font_file = "txt.shx".to_string();
    doc.text_styles.add_or_replace(notes);
    doc
}

fn dxf_bytes() -> Vec<u8> {
    acadrust::DxfWriter::new(&source_document())
        .write_to_vec()
        .expect("write synthetic DXF")
}

#[test]
fn a_layer_extracts_with_its_source_linetype_dependency() {
    let bundle = extract_design_center_definition(
        "plan.dxf",
        &dxf_bytes(),
        DesignCenterDefinitionKind::Layer,
        "WALLS",
    )
    .expect("extract WALLS");
    assert_eq!(bundle.kind, DesignCenterDefinitionKind::Layer);
    assert_eq!(bundle.name, "WALLS");
    assert_eq!(bundle.layers.len(), 1);
    assert!(bundle.text_styles.is_empty());

    let row = &bundle.layers[0];
    assert_eq!(row.layer.name, "WALLS");
    assert!(row.attributes.off, "the off flag is copied from the source");
    assert!(!row.layer.visible, "visibility follows off/frozen");
    assert_eq!(row.attributes.linetype, "DASHED");
    assert_eq!(row.attributes.color.aci, Some(1));
    assert_eq!(
        row.attributes.color.rgb,
        {
            let (r, g, b) = acadrust::Color::Index(1).rgb().expect("ACI 1 resolves");
            [r, g, b]
        },
        "the resolved colour comes from the source"
    );

    let dashed = bundle
        .linetypes
        .iter()
        .find(|row| row.name == "DASHED")
        .expect("the layer linetype dependency is included");
    assert_eq!(dashed.pattern.elements, vec![0.5, -0.25]);
    assert!((dashed.pattern.cycle - 0.75).abs() < 1e-9);
    assert!(!dashed.complex);

    // Trimmed and case-insensitive selection keeps the stored source name.
    let lower = extract_design_center_definition(
        "plan.dxf",
        &dxf_bytes(),
        DesignCenterDefinitionKind::Layer,
        "  walls  ",
    )
    .expect("case-insensitive layer lookup");
    assert_eq!(lower.name, "WALLS");
}

#[test]
fn a_linetype_extracts_its_pattern_without_other_categories() {
    let bundle = extract_design_center_definition(
        "plan.dxf",
        &dxf_bytes(),
        DesignCenterDefinitionKind::Linetype,
        "dashed",
    )
    .expect("extract DASHED");
    assert_eq!(bundle.kind, DesignCenterDefinitionKind::Linetype);
    assert_eq!(bundle.name, "DASHED");
    assert!(bundle.layers.is_empty());
    assert!(bundle.text_styles.is_empty());
    assert_eq!(bundle.linetypes.len(), 1);
    let row = &bundle.linetypes[0];
    assert_eq!(row.name, "DASHED");
    assert_eq!(row.pattern.elements, vec![0.5, -0.25]);
    assert!((row.pattern.cycle - 0.75).abs() < 1e-9);
    assert!(!row.complex);
}

#[test]
fn a_text_style_extracts_its_font_tokens_and_null_attributes() {
    let bundle = extract_design_center_definition(
        "plan.dxf",
        &dxf_bytes(),
        DesignCenterDefinitionKind::TextStyle,
        "notes",
    )
    .expect("extract NOTES");
    assert_eq!(bundle.kind, DesignCenterDefinitionKind::TextStyle);
    assert_eq!(bundle.name, "NOTES");
    assert!(bundle.layers.is_empty());
    assert!(bundle.linetypes.is_empty());
    assert_eq!(bundle.text_styles.len(), 1);
    let copy = &bundle.text_styles[0];
    assert_eq!(copy.style.name, "NOTES");
    assert_eq!(copy.style.resource_keys, vec!["txt.shx".to_string()]);
    assert_eq!(
        copy.attributes, None,
        "the importer stores no attribute row; nothing is fabricated"
    );
}

#[test]
fn a_text_style_with_an_attribute_row_copies_it_verbatim() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_style(Style {
            id: StyleId(2),
            name: "Notes".into(),
            resource_keys: vec!["arial.ttf".into()],
        })
        .unwrap();
    let attributes = StyleAttributes {
        font_name: Some("arial.ttf".into()),
        height: 2.5,
        width_factor: 0.8,
        oblique_angle: 15.0,
        vertical: true,
        annotative: true,
        ..Default::default()
    };
    builder
        .set_style_attributes(StyleId(2), attributes.clone())
        .unwrap();
    let db = builder.finish().expect("valid fixture");

    let bundle =
        extract_definition_from_database(&db, DesignCenterDefinitionKind::TextStyle, "notes")
            .expect("extract Notes");
    assert_eq!(bundle.name, "Notes");
    assert_eq!(bundle.text_styles.len(), 1);
    assert_eq!(bundle.text_styles[0].style.id, StyleId(2));
    assert_eq!(
        bundle.text_styles[0].style.resource_keys,
        vec!["arial.ttf".to_string()]
    );
    assert_eq!(bundle.text_styles[0].attributes, Some(attributes));
}

#[test]
fn a_layer_with_a_missing_source_linetype_still_returns_the_layer_row_alone() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(1),
            name: "BROKEN".into(),
            visible: true,
        })
        .unwrap();
    builder
        .set_layer_attributes(
            LayerId(1),
            LayerAttributes {
                linetype: "GHOST".into(),
                ..Default::default()
            },
        )
        .unwrap();
    let db = builder.finish().expect("valid fixture");

    let bundle =
        extract_definition_from_database(&db, DesignCenterDefinitionKind::Layer, "BROKEN")
            .expect("the layer row is available");
    assert_eq!(bundle.layers.len(), 1);
    assert_eq!(bundle.layers[0].attributes.linetype, "GHOST");
    assert!(
        bundle.linetypes.is_empty(),
        "a missing source linetype is not invented; the merge path refuses it"
    );
}

#[test]
fn an_xref_dependent_layer_is_refused_as_unsupported() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "XREF|WALLS".into(),
            visible: true,
        })
        .unwrap();
    builder
        .set_layer_attributes(
            LayerId(0),
            LayerAttributes {
                xref_dependent: true,
                ..Default::default()
            },
        )
        .unwrap();
    let db = builder.finish().expect("valid fixture");

    let error =
        extract_definition_from_database(&db, DesignCenterDefinitionKind::Layer, "XREF|WALLS")
            .expect_err("xref-dependent layer must refuse");
    assert!(
        error.starts_with(ADCINSERT_DEFINITION_UNSUPPORTED),
        "{error}"
    );
    assert!(error.contains("xref-dependent"), "{error}");
}

#[test]
fn a_layer_color_fixture_uses_the_source_index_and_rgb() {
    // Guard the fixture's explicit colour so a future acadrust default change
    // cannot silently weaken the extraction assertions above.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "WALLS".into(),
            visible: true,
        })
        .unwrap();
    let attributes = LayerAttributes {
        color: LayerColor {
            aci: Some(3),
            rgb: [0, 255, 0],
        },
        linetype: "DASHED".into(),
        ..Default::default()
    };
    builder
        .set_layer_attributes(LayerId(0), attributes.clone())
        .unwrap();
    builder
        .insert_linetype(LineType {
            id: LinetypeId(0),
            name: "DASHED".into(),
            pattern: LinetypePattern::from_elements([0.5, -0.25]),
            complex: true,
        })
        .unwrap();
    let db = builder.finish().expect("valid fixture");

    let bundle =
        extract_definition_from_database(&db, DesignCenterDefinitionKind::Layer, "WALLS")
            .expect("extract WALLS");
    assert_eq!(bundle.layers[0].attributes, attributes);
    assert_eq!(bundle.linetypes[0].pattern.elements, vec![0.5, -0.25]);
    assert!(bundle.linetypes[0].complex);
}

#[test]
fn missing_definitions_refuse_with_the_stable_code() {
    let bytes = dxf_bytes();
    for (kind, name) in [
        (DesignCenterDefinitionKind::Layer, "NOPE"),
        (DesignCenterDefinitionKind::Linetype, "NOPE"),
        (DesignCenterDefinitionKind::TextStyle, "NOPE"),
    ] {
        let error = extract_design_center_definition("plan.dxf", &bytes, kind, name)
            .expect_err("unknown definition must refuse");
        assert!(error.starts_with(ADCINSERT_DEFINITION_MISSING), "{error}");
        assert!(error.contains("NOPE"), "{error}");
    }
}

#[test]
fn empty_and_multiline_names_refuse_with_invalid_name() {
    let bytes = dxf_bytes();
    for name in ["", "   ", "WALLS\nEXTRA", "WALLS\rEXTRA"] {
        let error = extract_design_center_definition(
            "plan.dxf",
            &bytes,
            DesignCenterDefinitionKind::Layer,
            name,
        )
        .expect_err("invalid name must refuse");
        assert!(error.starts_with("adcinsert.invalid_name"), "{error}");
    }
}

#[test]
fn kind_parsing_accepts_case_aliases_and_keeps_unsupported_tokens_out() {
    assert_eq!(
        DesignCenterDefinitionKind::parse("layer"),
        Some(DesignCenterDefinitionKind::Layer)
    );
    assert_eq!(
        DesignCenterDefinitionKind::parse(" Linetype "),
        Some(DesignCenterDefinitionKind::Linetype)
    );
    for alias in ["STYLE", "style", "TextStyle", "TEXT_STYLE", "Text Style"] {
        assert_eq!(
            DesignCenterDefinitionKind::parse(alias),
            Some(DesignCenterDefinitionKind::TextStyle),
            "{alias}"
        );
    }
    for unsupported in ["BLOCK", "DIMSTYLE", "DIM_STYLE", "", "  "] {
        assert_eq!(
            DesignCenterDefinitionKind::parse(unsupported),
            None,
            "{unsupported:?} stays outside the non-block definition kinds"
        );
    }
}

#[test]
fn wrong_extensions_and_empty_bytes_refuse_with_stable_codes() {
    let error = extract_design_center_definition(
        "notes.txt",
        b"0\nSECTION\n",
        DesignCenterDefinitionKind::Layer,
        "WALLS",
    )
    .expect_err("not a drawing name");
    assert!(error.starts_with("adcinsert.unsupported_format"), "{error}");
    let error = extract_design_center_definition(
        "plan.dxf",
        &[],
        DesignCenterDefinitionKind::Linetype,
        "DASHED",
    )
    .expect_err("empty bytes");
    assert!(error.starts_with("adcinsert.invalid_drawing"), "{error}");
    let error = extract_design_center_definition(
        "plan.dwg",
        b"not a drawing at all",
        DesignCenterDefinitionKind::TextStyle,
        "NOTES",
    )
    .expect_err("invalid bytes");
    assert!(error.starts_with("adcinsert.invalid_drawing"), "{error}");
}
