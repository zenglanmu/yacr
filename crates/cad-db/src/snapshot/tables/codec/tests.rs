#![allow(unused_imports, unused_macros)]
use super::*;

use crate::entity::{DbEntity, DbObject};
use crate::DrawingDatabaseBuilder;
use cad_domain::ymodel::{IdKind, SEQ_BITS};
use cad_domain::{DatabaseId, ObjectId, Revision, SemanticGeometry, SpaceId};

fn point(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

fn fixture() -> DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(1),
        name: "Walls".into(),
        visible: false,
    })
    .unwrap();
    b.set_layer_attributes(
        LayerId(1),
        LayerAttributes {
            off: true,
            frozen: true,
            color: LayerColor {
                aci: Some(1),
                rgb: [255, 0, 0],
            },
            linetype: "DASHED".into(),
            lineweight: LayerLineWeight::Hundredths(35),
            opacity: 0.5,
            ..LayerAttributes::default()
        },
    )
    .unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(1),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(1),
        layer: LayerId(1),
        space: SpaceId::Block(BlockId(1)),
        geometry: SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(10.0, 0.0),
        },
        draw_order: 0,
    })
    .unwrap();
    for id in [BlockId(1), BlockId(2)] {
        b.insert_block(BlockDefinition {
            id,
            entities: vec![EntityId(1)],
            dynamic_visibility: None,
        })
        .unwrap();
    }
    // Registered out of id order: last-duplicate-wins depends on it.
    b.set_block_metadata(BlockId(2), "Window", point(0.0, 0.0))
        .unwrap();
    b.set_block_metadata(BlockId(1), "Door", point(1.5, 2.5))
        .unwrap();
    b.set_block_source_handle(BlockId(1), 42);
    b.insert_layout(Layout {
        id: LayoutId(0),
        name: "Model".into(),
        viewports: vec![],
    })
    .unwrap();
    let viewport = |overrides: BTreeMap<LayerId, bool>| PaperViewport {
        clip: vec![
            point(0.0, 0.0),
            point(100.0, 0.0),
            point(100.0, 50.0),
            point(0.0, 50.0),
        ],
        model_to_paper: Transform3::translation(point(5.0, 7.0)),
        completeness: Completeness::Partial(vec!["viewport.clip_partial".into()]),
        layer_overrides: overrides,
        frame: None,
        source_handle: None,
        locked: false,
        hide_plot: false,
        off: false,
    };
    b.insert_layout(Layout {
        id: LayoutId(1),
        name: "Sheet".into(),
        viewports: vec![
            viewport(BTreeMap::new()),
            viewport(BTreeMap::from([(LayerId(1), true)])),
        ],
    })
    .unwrap();
    b.set_plot_settings(PlotSettingsRecord {
        layout: LayoutId(1),
        paper_size_name: "ISO_A3".into(),
        paper_width: 297.0,
        paper_height: 420.0,
        margins: PlotMargins::uniform(12.0),
        rotation: PlotRotation::Degrees90,
        scale_numerator: 1.0,
        scale_denominator: 100.0,
        plot_type: PlotType::Layout,
        paper_units: PlotPaperUnits::Millimeters,
        device_name: None,
        plot_style_sheet: None,
        page_setup_name: None,
        provenance: PlotProvenance::DefaultPage {
            reason: "plot.default_page".into(),
        },
    })
    .unwrap();
    b.insert_style(Style {
        id: StyleId(1),
        name: "Notes".into(),
        resource_keys: vec!["arial.ttf".into()],
    })
    .unwrap();
    let mut dim = DimStyle::standard_metric(DimStyleId(3));
    dim.name = "Fancy".into();
    dim.text_height = 3.5;
    // Non-default extended variables exercise the additive row fields.
    dim.dim_line_linetype = "DASHED".into();
    dim.dim_line_lineweight = "0.35".into();
    dim.ext_line_lineweight = "ByLayer".into();
    dim.text_fraction_scale = 1.5;
    dim.fraction_format = 2;
    dim.arc_length_symbol = 1;
    dim.arrow_block_1 = "Door".into();
    dim.arrow_block_2 = "Window".into();
    dim.leader_arrow_block = "Window".into();
    b.insert_dim_style(dim).unwrap();
    let mut mleader = MLeaderStyle::standard_metric(MLeaderStyleId(4));
    mleader.name = "Callout".into();
    mleader.left_attachment = 3;
    b.insert_mleader_style(mleader).unwrap();
    b.insert_linetype(LineType {
        id: LinetypeId(1),
        name: "DASHED".into(),
        pattern: LinetypePattern::from_elements([0.5, -0.25]),
        complex: false,
    })
    .unwrap();
    b.insert_scale(Scale {
        id: ScaleId(1),
        name: "1:100".into(),
        paper_units: 1.0,
        drawing_units: 100.0,
    })
    .unwrap();
    b.insert_external_reference(ExternalReference {
        name: "Site".into(),
        raw_path: "site.dwg".into(),
        resolved_path: Some("site.dwg".into()),
        block: Some(BlockId(2)),
        overlay: false,
        depth: 0,
        status: ExternalReferenceStatus::Missing,
        reason: Some("xref.missing".into()),
        path_type: None,
    })
    .unwrap();
    b.finish().unwrap()
}

#[test]
fn round_trip_preserves_every_table_row() {
    let db = fixture();
    let decoded = decode(&encode(&db).unwrap()).unwrap();
    assert_eq!(decoded.layers, db.layers);
    assert_eq!(decoded.layer_attributes, db.layer_attributes);
    assert_eq!(decoded.blocks, db.blocks);
    assert_eq!(decoded.block_metadata, db.block_metadata);
    assert_eq!(decoded.block_source_handles, db.block_source_handles);
    assert_eq!(
        decoded.block_name_order,
        vec![("Window".into(), BlockId(2)), ("Door".into(), BlockId(1))]
    );
    let mut layouts = db.layouts.clone();
    layouts.remove(&LayoutId(0));
    assert_eq!(decoded.layouts, layouts, "id 0 is synthetic model space");
    assert_eq!(decoded.plot_settings, db.plot_settings);
    assert_eq!(decoded.styles, db.styles);
    assert_eq!(decoded.dim_styles, db.dim_styles);
    assert_eq!(decoded.mleader_styles, db.mleader_styles);
    assert_eq!(decoded.linetypes, db.linetypes);
    assert_eq!(decoded.scales, db.scales);
    assert_eq!(decoded.external_references, db.external_references);
}

#[test]
fn non_finite_f64_survives_bit_exactly() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(9));
    b.insert_layout(Layout {
        id: LayoutId(1),
        name: "S".into(),
        viewports: vec![],
    })
    .unwrap();
    b.set_plot_settings(PlotSettingsRecord {
        layout: LayoutId(1),
        paper_size_name: "CUSTOM".into(),
        paper_width: f64::NAN,
        paper_height: 1.0,
        margins: PlotMargins {
            left: f64::NEG_INFINITY,
            ..PlotMargins::default()
        },
        rotation: PlotRotation::None,
        scale_numerator: 1.0,
        scale_denominator: f64::NAN,
        plot_type: PlotType::Window,
        paper_units: PlotPaperUnits::Millimeters,
        device_name: None,
        plot_style_sheet: None,
        page_setup_name: None,
        provenance: PlotProvenance::Authored,
    })
    .unwrap();
    let tables = encode(&b.finish().unwrap()).unwrap();
    let text = serde_json::to_string(tables.get(TableKind::PlotSettings).unwrap()).unwrap();
    assert!(text.contains("$f64") && !text.contains("null"), "{text}");
    let decoded = decode(&tables).unwrap();
    let plot = &decoded.plot_settings[&LayoutId(1)];
    assert_eq!(plot.paper_width.to_bits(), f64::NAN.to_bits());
    assert_eq!(plot.margins.left.to_bits(), f64::NEG_INFINITY.to_bits());
    assert_eq!(plot.scale_denominator.to_bits(), f64::NAN.to_bits());
}

#[test]
fn plot_rotation_quarter_turns_round_trip_through_the_table_codec() {
    use crate::tables::{
        PlotMargins, PlotPaperUnits, PlotProvenance, PlotRotation, PlotSettingsRecord, PlotType,
    };
    for (rotation, tag) in [
        (PlotRotation::None, "none"),
        (PlotRotation::Degrees90, "degrees-90"),
        (PlotRotation::Degrees180, "degrees-180"),
        (PlotRotation::Degrees270, "degrees-270"),
    ] {
        let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
        b.insert_layout(Layout {
            id: LayoutId(1),
            name: "S".into(),
            viewports: vec![],
        })
        .unwrap();
        b.set_plot_settings(PlotSettingsRecord {
            layout: LayoutId(1),
            paper_size_name: "ISO_A4".into(),
            paper_width: 210.0,
            paper_height: 297.0,
            margins: PlotMargins::default(),
            rotation,
            scale_numerator: 1.0,
            scale_denominator: 1.0,
            plot_type: PlotType::Layout,
            paper_units: PlotPaperUnits::Millimeters,
            device_name: None,
            plot_style_sheet: None,
            page_setup_name: None,
            provenance: PlotProvenance::Authored,
        })
        .unwrap();
        let tables = encode(&b.finish().unwrap()).unwrap();
        let text = serde_json::to_string(tables.get(TableKind::PlotSettings).unwrap()).unwrap();
        assert!(
            text.contains(&format!("\"kind\":\"{tag}\"")),
            "rotation {rotation:?} must write the {tag:?} tag: {text}"
        );
        let decoded = decode(&tables).unwrap();
        assert_eq!(
            decoded.plot_settings[&LayoutId(1)].rotation,
            rotation,
            "rotation {rotation:?} must decode back unchanged"
        );
    }
}

#[test]
fn malformed_rows_are_refused_with_table_and_id() {
    let mutate = |kind: TableKind, edit: &dyn Fn(&mut Map<String, Value>)| {
        let mut tables = encode(&fixture()).unwrap();
        let mut rows = tables.get(kind).expect("the table is written").to_vec();
        edit(rows[0].as_object_mut().expect("a row object"));
        tables.set(kind, rows);
        decode(&tables).expect_err("the row must be refused")
    };
    let extra = mutate(TableKind::Layers, &|row| {
        row.insert("visible".into(), Value::Bool(true));
    });
    assert_eq!(extra.marker, cad_domain::ymodel::markers::INVALID_DOCUMENT);
    assert!(
        extra.detail.contains("tables/layers.json"),
        "{}",
        extra.detail
    );
    assert!(extra.detail.contains("unknown field"), "{}", extra.detail);
    let missing = mutate(TableKind::Styles, &|row| {
        row.remove("id");
    });
    assert!(
        missing.detail.contains("tables/styles.json"),
        "{}",
        missing.detail
    );
    assert!(
        missing.detail.contains("required field `id`"),
        "{}",
        missing.detail
    );
    let wrong = mutate(TableKind::Layers, &|row| {
        row.insert("id".into(), Value::from(EntityId(1).persistent().raw()));
    });
    assert!(
        wrong.detail.contains("expected a Layer id"),
        "{}",
        wrong.detail
    );
    let tag = mutate(TableKind::PlotSettings, &|row| {
        row.insert("rotation".into(), serde_json::json!({ "kind": "sideways" }));
    });
    assert!(
        tag.detail.contains("rotation") && tag.detail.contains("sideways"),
        "{}",
        tag.detail
    );
}

fn assert_id(row: &Value, field: &str, kind: IdKind) {
    let raw = row[field].as_i64().expect("a JSON integer id");
    assert!(raw >= 1i64 << SEQ_BITS, "{field} is a bare sequence: {raw}");
    assert_eq!(
        PersistentId::from_raw(raw).expect("a persistent id").kind(),
        kind
    );
}

#[test]
fn every_encoded_identifier_is_a_persistent_composite() {
    let tables = encode(&fixture()).unwrap();
    let rows_of = |kind| tables.get(kind).expect("the table is written");
    rows_of(TableKind::Layers)
        .iter()
        .for_each(|r| assert_id(r, "id", IdKind::Layer));
    for row in rows_of(TableKind::Blocks) {
        assert_id(row, "id", IdKind::Block);
        for entity in row["entities"].as_array().expect("member ids") {
            let raw = entity.as_i64().expect("a JSON integer id");
            assert_eq!(
                PersistentId::from_raw(raw).expect("an id").kind(),
                IdKind::Entity
            );
        }
    }
    for row in rows_of(TableKind::Layouts) {
        assert_id(row, "id", IdKind::Layout);
        for viewport in row["viewports"].as_array().expect("viewports") {
            let overrides = viewport["layer_overrides"].as_array().expect("overrides");
            overrides
                .iter()
                .for_each(|e| assert_id(e, "layer", IdKind::Layer));
        }
    }
    rows_of(TableKind::PlotSettings)
        .iter()
        .for_each(|r| assert_id(r, "layout", IdKind::Layout));
    for (kind, family) in [
        (TableKind::Styles, IdKind::Style),
        (TableKind::DimStyles, IdKind::DimStyle),
        (TableKind::MLeaderStyles, IdKind::MLeaderStyle),
        (TableKind::Linetypes, IdKind::Linetype),
        (TableKind::Scales, IdKind::Scale),
    ] {
        rows_of(kind)
            .iter()
            .for_each(|row| assert_id(row, "id", family));
    }
    for row in rows_of(TableKind::ExternalReferences) {
        if !row["block"].is_null() {
            assert_id(row, "block", IdKind::Block)
        }
    }
}

#[test]
fn absent_tables_decode_to_empty_maps() {
    assert_eq!(
        decode(&TableSnapshot::default()).unwrap(),
        DecodedTables::default()
    );
}

/// The extended DIMSTYLE variables are an additive row shape: a default row
/// keeps the pre-extension byte shape, and a row written before the keys
/// existed still decodes to the pinned defaults.
#[test]
fn dim_style_extended_variables_are_additive_row_fields() {
    const EXTENDED: [&str; 9] = [
        "dim_line_linetype",
        "dim_line_lineweight",
        "ext_line_lineweight",
        "text_fraction_scale",
        "fraction_format",
        "arc_length_symbol",
        "arrow_block_1",
        "arrow_block_2",
        "leader_arrow_block",
    ];
    let tables = encode(&fixture()).unwrap();
    let rows = tables.get(TableKind::DimStyles).expect("dimstyle rows");
    let row_named = |name: &str| {
        rows.iter()
            .find(|row| row["name"] == name)
            .expect("the named dimstyle row")
            .as_object()
            .expect("a row object")
    };

    // `Fancy` carries every extended value, so every key is written.
    let fancy = row_named("Fancy");
    for key in EXTENDED {
        assert!(fancy.contains_key(key), "{key} is written for a non-default row");
    }
    assert_eq!(fancy["dim_line_linetype"], Value::from("DASHED"));
    assert_eq!(fancy["text_fraction_scale"], Value::from(1.5));

    // The untouched `Standard` row keeps the older shape.
    let standard = row_named("Standard");
    for key in EXTENDED {
        assert!(!standard.contains_key(key), "{key} is omitted at its default");
    }

    // Removing the keys (an archive written before they existed) decodes to the
    // documented defaults while the required fields stay authoritative.
    let mut older = tables.clone();
    let mut older_rows = older.get(TableKind::DimStyles).expect("rows").to_vec();
    for row in &mut older_rows {
        if row["name"] == "Fancy" {
            let object = row.as_object_mut().expect("a row object");
            for key in EXTENDED {
                object.remove(key);
            }
        }
    }
    older.set(TableKind::DimStyles, older_rows);
    let decoded = decode(&older).expect("an older row decodes");
    let fancy = decoded.dim_styles.get(&DimStyleId(3)).expect("Fancy");
    assert_eq!(fancy.text_height, 3.5, "the required fields survive");
    assert_eq!(fancy.dim_line_linetype(), "ByBlock");
    assert_eq!(fancy.dim_line_lineweight(), "ByBlock");
    assert_eq!(fancy.ext_line_lineweight(), "ByBlock");
    assert_eq!(fancy.text_fraction_scale(), 1.0);
    assert_eq!(fancy.fraction_format(), 0);
    assert_eq!(fancy.arc_length_symbol(), 0);
    assert_eq!(fancy.arrow_block_1(), "");
    assert_eq!(fancy.arrow_block_2(), "");
    assert_eq!(fancy.leader_arrow_block(), "");

    // A present key still has to carry the field's own type.
    let mut broken = tables.clone();
    let mut broken_rows = broken.get(TableKind::DimStyles).expect("rows").to_vec();
    broken_rows
        .iter_mut()
        .find(|row| row["name"] == "Fancy")
        .expect("the Fancy row")
        .as_object_mut()
        .expect("a row object")
        .insert("text_fraction_scale".into(), Value::from("1.5"));
    broken.set(TableKind::DimStyles, broken_rows);
    let error = decode(&broken).expect_err("a mistyped extended field is refused");
    assert!(
        error.detail.contains("text_fraction_scale"),
        "{}",
        error.detail
    );
}

/// The Batch A3 DIMSTYLE fields (minor 75) are additive row keys: a default row
/// omits them, a pre-75 row decodes to the pinned defaults, and a present value
/// is strictly validated (positive finite factors, sane linetype tokens and
/// suffixes) instead of being laundered into range.
#[test]
fn dim_style_batch_a3_fields_are_additive_and_strictly_validated() {
    const A3: [&str; 7] = [
        "annotative",
        "ext_line1_linetype",
        "ext_line2_linetype",
        "sub_units_factor",
        "sub_unit_suffix",
        "alt_sub_units_factor",
        "alt_sub_unit_suffix",
    ];
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(9));
    let mut style = DimStyle::standard_metric(DimStyleId(1));
    style.name = "A3".into();
    style.annotative = true;
    style.ext_line1_linetype = "DASHED".into();
    style.ext_line2_linetype = "CENTER".into();
    style.sub_units_factor = 10.0;
    style.sub_unit_suffix = "cm".into();
    style.alt_sub_units_factor = 25.4;
    style.alt_sub_unit_suffix = "in".into();
    b.insert_dim_style(style).unwrap();
    let db = b.finish().unwrap();
    let tables = encode(&db).unwrap();
    let rows = tables.get(TableKind::DimStyles).expect("dimstyle rows");
    let row_named = |name: &str| {
        rows.iter()
            .find(|row| row["name"] == name)
            .expect("the named dimstyle row")
            .as_object()
            .expect("a row object")
    };
    let row_a3 = row_named("A3");
    for key in A3 {
        assert!(row_a3.contains_key(key), "{key} is written for a non-default row");
    }
    let row_standard = row_named("Standard");
    for key in A3 {
        assert!(!row_standard.contains_key(key), "{key} is omitted at its default");
    }
    let decoded = decode(&tables).unwrap();
    let back = decoded.dim_styles.get(&DimStyleId(1)).expect("A3");
    assert!(back.annotative);
    assert_eq!(back.ext_line1_linetype, "DASHED");
    assert_eq!(back.ext_line2_linetype, "CENTER");
    assert_eq!(back.sub_units_factor, 10.0);
    assert_eq!(back.sub_unit_suffix, "cm");
    assert_eq!(back.alt_sub_units_factor, 25.4);
    assert_eq!(back.alt_sub_unit_suffix, "in");

    // An archive written before the A3 keys existed decodes to the defaults.
    let mut older = tables.clone();
    let mut older_rows = older.get(TableKind::DimStyles).expect("rows").to_vec();
    for row in &mut older_rows {
        let object = row.as_object_mut().expect("a row object");
        if object.get("name").and_then(Value::as_str) == Some("A3") {
            for key in A3 {
                object.remove(key);
            }
        }
    }
    older.set(TableKind::DimStyles, older_rows);
    let decoded = decode(&older).expect("a pre-75 row decodes");
    let back = decoded.dim_styles.get(&DimStyleId(1)).expect("A3");
    assert!(!back.annotative);
    assert_eq!(back.ext_line1_linetype, "ByBlock");
    assert_eq!(back.ext_line2_linetype, "ByBlock");
    assert_eq!(back.sub_units_factor, 100.0);
    assert_eq!(back.sub_unit_suffix, "");
    assert_eq!(back.alt_sub_units_factor, 100.0);
    assert_eq!(back.alt_sub_unit_suffix, "");

    // A present A3 value must satisfy the stored range/grammar.
    for (key, bad, needle) in [
        ("sub_units_factor", Value::from(0.0), "sub_units_factor"),
        ("sub_units_factor", Value::from(-1.0), "sub_units_factor"),
        (
            "sub_units_factor",
            serde_json::json!({"$f64": "nan"}),
            "sub_units_factor",
        ),
        (
            "alt_sub_units_factor",
            Value::from(0.0),
            "alt_sub_units_factor",
        ),
        ("ext_line1_linetype", Value::from(""), "ext_line1_linetype"),
        (
            "ext_line1_linetype",
            Value::from(" ByBlock"),
            "ext_line1_linetype",
        ),
        (
            "ext_line2_linetype",
            Value::from("line\nbreak"),
            "ext_line2_linetype",
        ),
        ("sub_unit_suffix", Value::from("cm\t"), "sub_unit_suffix"),
    ] {
        let mut broken = tables.clone();
        let mut broken_rows = broken.get(TableKind::DimStyles).expect("rows").to_vec();
        broken_rows
            .iter_mut()
            .find(|row| row["name"] == "A3")
            .expect("the A3 row")
            .as_object_mut()
            .expect("a row object")
            .insert(key.to_string(), bad);
        broken.set(TableKind::DimStyles, broken_rows);
        let error = decode(&broken).expect_err("an invalid A3 value is refused");
        assert!(error.detail.contains(needle), "{}", error.detail);
    }
}

#[test]
fn plot_device_and_style_names_are_sparse_optional_row_fields() {
    let record = |device: Option<&str>, style: Option<&str>| PlotSettingsRecord {
        layout: LayoutId(1),
        paper_size_name: "ISO_A4".into(),
        paper_width: 210.0,
        paper_height: 297.0,
        margins: PlotMargins::default(),
        rotation: PlotRotation::None,
        scale_numerator: 1.0,
        scale_denominator: 1.0,
        plot_type: PlotType::Layout,
        paper_units: PlotPaperUnits::Millimeters,
        device_name: device.map(str::to_string),
        plot_style_sheet: style.map(str::to_string),
        page_setup_name: None,
        provenance: PlotProvenance::Imported,
    };
    let encode_one = |record: PlotSettingsRecord| {
        let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
        b.insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet".into(),
            viewports: vec![],
        })
        .unwrap();
        b.set_plot_settings(record).unwrap();
        encode(&b.finish().unwrap()).unwrap()
    };

    // Non-default names are written and round-trip verbatim.
    let tables = encode_one(record(Some("DWG To PDF.pc3"), Some("monochrome.ctb")));
    let rows = tables.get(TableKind::PlotSettings).unwrap();
    assert_eq!(rows[0]["device_name"], "DWG To PDF.pc3");
    assert_eq!(rows[0]["plot_style_sheet"], "monochrome.ctb");
    let decoded = decode(&tables).unwrap();
    let plot = &decoded.plot_settings[&LayoutId(1)];
    assert_eq!(plot.device_name.as_deref(), Some("DWG To PDF.pc3"));
    assert_eq!(plot.plot_style_sheet.as_deref(), Some("monochrome.ctb"));

    // One name alone writes only its own key.
    let tables = encode_one(record(None, Some("acad.ctb")));
    let rows = tables.get(TableKind::PlotSettings).unwrap();
    assert!(rows[0].get("device_name").is_none());
    assert_eq!(rows[0]["plot_style_sheet"], "acad.ctb");

    // Defaults omit both keys (a pre-66 row decodes to None, never a guess).
    let tables = encode_one(record(None, None));
    let rows = tables.get(TableKind::PlotSettings).unwrap();
    assert!(rows[0].get("device_name").is_none());
    assert!(rows[0].get("plot_style_sheet").is_none());
    let decoded = decode(&tables).unwrap();
    let plot = &decoded.plot_settings[&LayoutId(1)];
    assert_eq!(plot.device_name, None);
    assert_eq!(plot.plot_style_sheet, None);

    // A present name must be a non-empty string: an empty one and a non-string
    // are malformed rows, refused instead of silently dropped.
    for (key, value) in [("device_name", Value::from("")), ("plot_style_sheet", Value::from("  "))] {
        let mut bad = tables.clone();
        let mut rows = bad.get(TableKind::PlotSettings).unwrap().to_vec();
        rows[0].as_object_mut().unwrap().insert(key.into(), value);
        bad.set(TableKind::PlotSettings, rows);
        decode(&bad).expect_err("empty plot name must be refused");
    }
    for (key, value) in [("device_name", Value::from(7)), ("plot_style_sheet", Value::Bool(true))] {
        let mut bad = tables.clone();
        let mut rows = bad.get(TableKind::PlotSettings).unwrap().to_vec();
        rows[0].as_object_mut().unwrap().insert(key.into(), value);
        bad.set(TableKind::PlotSettings, rows);
        decode(&bad).expect_err("non-string plot name must be refused");
    }
}

#[test]
fn the_page_setup_binding_is_a_sparse_strictly_validated_plot_row_field() {
    let record = |bound: Option<&str>| PlotSettingsRecord {
        layout: LayoutId(1),
        paper_size_name: "ISO_A4".into(),
        paper_width: 210.0,
        paper_height: 297.0,
        margins: PlotMargins::default(),
        rotation: PlotRotation::None,
        scale_numerator: 1.0,
        scale_denominator: 1.0,
        plot_type: PlotType::Layout,
        paper_units: PlotPaperUnits::Millimeters,
        device_name: None,
        plot_style_sheet: None,
        page_setup_name: bound.map(str::to_string),
        provenance: PlotProvenance::Imported,
    };
    let encode_one = |record: PlotSettingsRecord| {
        let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
        b.insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet".into(),
            viewports: vec![],
        })
        .unwrap();
        b.set_plot_settings(record).unwrap();
        encode(&b.finish().unwrap()).unwrap()
    };

    // A binding is written and round-trips verbatim.
    let tables = encode_one(record(Some("Plot A3")));
    let rows = tables.get(TableKind::PlotSettings).unwrap();
    assert_eq!(rows[0]["page_setup_name"], "Plot A3");
    let decoded = decode(&tables).unwrap();
    assert_eq!(
        decoded.plot_settings[&LayoutId(1)].page_setup_name.as_deref(),
        Some("Plot A3")
    );

    // Default omits the key (a pre-75 row decodes to no binding).
    let tables = encode_one(record(None));
    let rows = tables.get(TableKind::PlotSettings).unwrap();
    assert!(rows[0].get("page_setup_name").is_none());
    let decoded = decode(&tables).unwrap();
    assert_eq!(decoded.plot_settings[&LayoutId(1)].page_setup_name, None);

    // Empty, untrimmed, control-bearing and non-string values are refused.
    for value in [
        Value::from(""),
        Value::from("  "),
        Value::from(" Plot A3"),
        Value::from("Plot\tA3"),
        Value::from(7),
    ] {
        let mut bad = tables.clone();
        let mut rows = bad.get(TableKind::PlotSettings).unwrap().to_vec();
        rows[0]
            .as_object_mut()
            .unwrap()
            .insert("page_setup_name".into(), value);
        bad.set(TableKind::PlotSettings, rows);
        decode(&bad).expect_err("a malformed page_setup_name is refused");
    }
}
