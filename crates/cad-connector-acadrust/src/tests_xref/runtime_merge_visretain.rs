use cad_db::{
    DrawingDatabase, DrawingDatabaseBuilder, LayerColor, LayerLineWeight, LayerRow,
    VISRETAINMODE_COLOR, VISRETAINMODE_DESCRIPTION, VISRETAINMODE_FREEZE_THAW,
    VISRETAINMODE_LINETYPE, VISRETAINMODE_LINEWEIGHT, VISRETAINMODE_LOCK_UNLOCK,
    VISRETAINMODE_NEW_VP_FREEZE, VISRETAINMODE_ON_OFF, VISRETAINMODE_PLOT,
    VISRETAINMODE_PLOT_STYLE, VISRETAINMODE_TRANSPARENCY,
};

fn host_layer_attributes() -> LayerAttributes {
    LayerAttributes {
        off: true,
        frozen: false,
        frozen_in_new_viewport: false,
        locked: false,
        xref_dependent: true,
        plottable: true,
        color: LayerColor {
            aci: Some(1),
            rgb: [255, 0, 0],
        },
        linetype: "Continuous".into(),
        lineweight: LayerLineWeight::Hundredths(25),
        opacity: 1.0,
        plot_style: Some("HostStyle".into()),
    }
}

fn source_layer_attributes() -> LayerAttributes {
    LayerAttributes {
        off: false,
        frozen: true,
        frozen_in_new_viewport: true,
        locked: true,
        xref_dependent: false,
        plottable: false,
        color: LayerColor {
            aci: Some(3),
            rgb: [0, 255, 0],
        },
        linetype: "DASHED".into(),
        lineweight: LayerLineWeight::Hundredths(50),
        opacity: 0.0,
        plot_style: Some("SourceStyle".into()),
    }
}

/// One acadrust source document whose `WALLS` layer carries every property
/// with a value distinct from the host fixture above.
fn full_source_doc() -> acadrust::CadDocument {
    let mut document = acadrust::CadDocument::new();
    add_layer(&mut document, "WALLS", acadrust::Color::Index(3));
    add_linetype(&mut document, "DASHED");
    {
        let entry = document.layers.get_mut("WALLS").expect("source layer");
        entry.flags.off = false;
        entry.flags.frozen = true;
        entry.flags.locked = true;
        entry.flags.frozen_in_new_viewport = true;
        entry.is_plottable = false;
        entry.line_type = "DASHED".into();
        entry.line_weight = acadrust::types::LineWeight::Value(50);
        entry.transparency = acadrust::Transparency::new(255);
        entry.plot_style = "SourceStyle".into();
    }
    add_model_line(
        &mut document,
        "WALLS",
        acadrust::types::Vector3::new(0.0, 0.0, 0.0),
        acadrust::types::Vector3::new(1.0, 0.0, 0.0),
    );
    document
}

fn add_linetype(document: &mut acadrust::CadDocument, name: &str) {
    if document.line_types.get(name).is_some() {
        return;
    }
    let mut linetype = acadrust::tables::LineType::new(name);
    linetype.handle = document.allocate_handle();
    linetype.elements = vec![acadrust::tables::LineTypeElement {
        length: 0.5,
        complex: None,
    }];
    linetype.pattern_length = 0.5;
    document.line_types.add_or_replace(linetype);
}

fn with_new_layer(mut document: acadrust::CadDocument) -> acadrust::CadDocument {
    add_layer(&mut document, "NEW", acadrust::Color::Index(4));
    document
}

fn line_entity(id: u128, layer: u128, space: SpaceId, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(layer),
        space,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: order,
    }
}

fn insert_entity(id: u128, block: u128, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Insert {
            block: BlockId(block),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
        draw_order: order,
    }
}

/// Host with layer `0`, xref-dependent `SITE|WALLS` (id 5, full host
/// overrides) shared by a surviving model line 11, local `WALLS` (id 6, blue),
/// `SITE` xref block 1 with member 10, placement INSERT 1 and the `SITE` row.
fn runtime_host(attributes: LayerAttributes) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(7));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .set_layer_attributes(LayerId(0), LayerAttributes::default())
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(5),
            name: "SITE|WALLS".into(),
            visible: !attributes.off && !attributes.frozen,
        })
        .unwrap();
    builder
        .set_layer_attributes(LayerId(5), attributes)
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(4),
            name: "WALLS".into(),
            visible: true,
        })
        .unwrap();
    let mut local = LayerAttributes::default();
    local.color = LayerColor {
        aci: Some(5),
        rgb: [0, 0, 255],
    };
    builder.set_layer_attributes(LayerId(4), local).unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(10)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(1), "SITE", Point3::default())
        .unwrap();
    builder
        .insert_entity(line_entity(10, 5, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(line_entity(11, 5, SpaceId::Model, 2))
        .unwrap();
    builder.insert_entity(insert_entity(1, 1, 1)).unwrap();
    builder
        .insert_external_reference(ExternalReference {
            name: "SITE".into(),
            raw_path: "site.dxf".into(),
            resolved_path: Some("/drawings/site.dxf".into()),
            block: Some(BlockId(1)),
            overlay: false,
            depth: 0,
            status: ExternalReferenceStatus::Loaded,
            reason: None,
            path_type: None,
        })
        .unwrap();
    builder.finish().expect("host")
}

fn reload_job(
    host: &DrawingDatabase,
    drawing: ImportedDrawing,
    visretain: bool,
    visretain_mode: u16,
) -> XrefMergeJob {
    XrefMergeJob {
        replace: host
            .plan_xref_replace("SITE", "reload")
            .expect("replace plan"),
        drawing,
        new_raw_path: "site.dxf".into(),
        resolved_path: "/drawings/site.dxf".into(),
        path_type: None,
        visretain,
        visretain_mode,
        xref_override: false,
    }
}

fn merged_after(visretain: bool, visretain_mode: u16) -> (LayerRow, Vec<cad_domain::Diagnostic>) {
    let host = runtime_host(host_layer_attributes());
    let drawing = run_import(&with_new_layer(full_source_doc()), None).expect("source imports");
    let outcome = plan_xref_merge(
        &host,
        "reload",
        &[reload_job(&host, drawing, visretain, visretain_mode)],
    )
    .expect("merge plan");
    let row = match outcome.updated_layers.first() {
        Some((id, _, after)) => {
            assert_eq!(*id, LayerId(5));
            after.clone()
        }
        None => LayerRow {
            layer: host.layer(LayerId(5)).cloned().expect("host layer"),
            attributes: host.layer_attributes(LayerId(5)),
        },
    };
    let updated_count = outcome.updated_layers.len();
    assert!(updated_count <= 1, "one row is updated at most");
    (row, outcome.diagnostics)
}

fn assert_only_reloaded(
    row: &LayerRow,
    host: &LayerAttributes,
    source: &LayerAttributes,
    bit: u16,
) {
    let mut expected = host.clone();
    match bit {
        VISRETAINMODE_ON_OFF => expected.off = source.off,
        VISRETAINMODE_FREEZE_THAW => expected.frozen = source.frozen,
        VISRETAINMODE_LOCK_UNLOCK => expected.locked = source.locked,
        VISRETAINMODE_PLOT => expected.plottable = source.plottable,
        VISRETAINMODE_COLOR => expected.color = source.color.clone(),
        VISRETAINMODE_LINETYPE => expected.linetype = source.linetype.clone(),
        VISRETAINMODE_LINEWEIGHT => expected.lineweight = source.lineweight,
        VISRETAINMODE_TRANSPARENCY => expected.opacity = source.opacity,
        VISRETAINMODE_PLOT_STYLE => expected.plot_style = source.plot_style.clone(),
        VISRETAINMODE_NEW_VP_FREEZE => {
            expected.frozen_in_new_viewport = source.frozen_in_new_viewport
        }
        other => panic!("unexpected single bit {other}"),
    }
    expected.xref_dependent = true;
    assert_eq!(
        row.attributes, expected,
        "bit {bit} reloads only its property"
    );
    assert_eq!(row.layer.id, LayerId(5), "the host layer id is kept");
    assert_eq!(row.layer.name, "SITE|WALLS", "the host layer name is kept");
    if bit == VISRETAINMODE_ON_OFF {
        assert!(
            row.layer.visible,
            "reloading On/Off makes the layer visible"
        );
    } else {
        assert!(
            !row.layer.visible,
            "host off=true is kept when the On/Off bit is clear"
        );
    }
}

#[test]
pub(crate) fn runtime_merge_visretain_mode_reloads_one_property_per_bit() {
    let host = host_layer_attributes();
    let source = source_layer_attributes();
    for bit in [
        VISRETAINMODE_ON_OFF,
        VISRETAINMODE_FREEZE_THAW,
        VISRETAINMODE_LOCK_UNLOCK,
        VISRETAINMODE_PLOT,
        VISRETAINMODE_COLOR,
        VISRETAINMODE_LINETYPE,
        VISRETAINMODE_LINEWEIGHT,
        VISRETAINMODE_TRANSPARENCY,
        VISRETAINMODE_PLOT_STYLE,
        VISRETAINMODE_NEW_VP_FREEZE,
    ] {
        let (row, diagnostics) = merged_after(true, bit);
        assert_only_reloaded(&row, &host, &source, bit);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "import.xref_layer_reloaded"),
            "bit {bit} emits the reloaded diagnostic"
        );
        assert!(
            !diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "import.xref_layer_replaced"),
            "bit {bit} never claims a VISRETAIN=0 full replacement"
        );
        // On/Off reload makes the layer visible again; Freeze keeps it hidden
        // through the host off flag.
        let visible = bit == VISRETAINMODE_ON_OFF;
        assert_eq!(row.layer.visible, visible, "bit {bit} visibility");
    }
}

#[test]
pub(crate) fn runtime_merge_visretain_mode_combines_bits_and_ignores_description() {
    let host = host_layer_attributes();
    let source = source_layer_attributes();
    let (row, diagnostics) = merged_after(
        true,
        VISRETAINMODE_COLOR | VISRETAINMODE_LINETYPE | VISRETAINMODE_TRANSPARENCY,
    );
    let mut expected = host.clone();
    expected.color = source.color.clone();
    expected.linetype = source.linetype.clone();
    expected.opacity = source.opacity;
    expected.xref_dependent = true;
    assert_eq!(row.attributes, expected);
    assert_eq!(row.layer.id, LayerId(5));
    assert!(!row.layer.visible);
    assert!(diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "import.xref_layer_reloaded"));

    // Description has no layer field: only the source color reloads.
    let (row, _) = merged_after(true, VISRETAINMODE_DESCRIPTION | VISRETAINMODE_COLOR);
    let mut expected = host.clone();
    expected.color = source.color.clone();
    assert_eq!(row.attributes, expected, "bit 1024 changes nothing");
    let (row, _) = merged_after(true, VISRETAINMODE_DESCRIPTION);
    assert_eq!(
        row.attributes, host,
        "a description-only mask keeps the host row"
    );
}

#[test]
pub(crate) fn runtime_merge_visretain_mode_zero_and_visretain_zero() {
    let host_attrs = host_layer_attributes();
    let mut source_attrs = source_layer_attributes();
    source_attrs.xref_dependent = true;

    // VISRETAIN=1 + mode 0: every host override is kept (round51 behavior).
    let (row, diagnostics) = merged_after(true, 0);
    assert_eq!(row.attributes, host_attrs);
    assert!(diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "import.xref_layer_collision"));
    assert!(!diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "import.xref_layer_reloaded"));

    // VISRETAIN=0 ignores any VISRETAINMODE mask: full source replacement.
    for mode in [0, VISRETAINMODE_COLOR, 2047] {
        let (row, diagnostics) = merged_after(false, mode);
        assert_eq!(row.attributes, source_attrs, "mode {mode} is ignored");
        assert!(!row.layer.visible, "source frozen=true hides the row");
        assert_eq!(row.layer.id, LayerId(5));
        assert_eq!(row.layer.name, "SITE|WALLS");
        assert!(diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "import.xref_layer_replaced"));
        assert!(!diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "import.xref_layer_reloaded"));
    }
}
