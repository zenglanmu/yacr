//! `VISRETAINMODE` contracts for the open-time splice and the runtime merge
//! plan.
//!
//! With `VISRETAIN = 1`, each set bit of the `VISRETAINMODE` bitcode reloads
//! that one xref-dependent layer property from the referenced drawing while
//! every unset bit keeps the host value; `0` keeps every override. With
//! `VISRETAIN = 0` the mask is ignored and the whole row takes the referenced
//! values. The host `LayerId` and name always stay, non-xref host layers are
//! untouched, new source layers are still added, and locked/stale behavior is
//! unchanged. Bit `1024` (Description) is accepted in the mask but this
//! database has no layer description field, so it changes nothing.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::{plan_xref_attach, plan_xref_merge, XrefAttachJob, XrefMergeJob};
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

#[test]
pub(crate) fn runtime_merge_visretain_mode_keeps_non_xref_and_stale_behavior() {
    // A non-xref host target layer is still refused, with or without a mask.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(8));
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
            visible: true,
        })
        .unwrap();
    let mut local = host_layer_attributes();
    local.xref_dependent = false;
    builder.set_layer_attributes(LayerId(5), local).unwrap();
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
    let host = builder.finish().expect("host");
    let drawing = run_import(&full_source_doc(), None).expect("source");
    let error = match plan_xref_merge(
        &host,
        "reload",
        &[reload_job(&host, drawing, true, VISRETAINMODE_COLOR)],
    ) {
        Err(error) => error,
        Ok(_) => panic!("a non-xref target layer is refused"),
    };
    assert!(error.to_string().contains("xref.reload_layer_collision"));
    assert_eq!(host.layer_attributes(LayerId(5)).color.rgb, [255, 0, 0]);

    // A locked xref-dependent layer still refuses the reload before any merge,
    // even with a mask that would only reload the color.
    let mut locked = host_layer_attributes();
    locked.locked = true;
    let host = runtime_host(locked);
    let drawing = run_import(&full_source_doc(), None).expect("source");
    let error = match plan_xref_merge(
        &host,
        "reload",
        &[reload_job(&host, drawing, true, VISRETAINMODE_COLOR)],
    ) {
        Err(error) => error,
        Ok(_) => panic!("a locked xref-dependent layer is refused"),
    };
    assert!(error.to_string().contains("xref.reload_locked"));
    assert_eq!(host.layer_attributes(LayerId(5)).color.rgb, [255, 0, 0]);

    // Stale layers: an unreferenced old row is scheduled for removal and a
    // host-referenced one is retained, exactly as with mode 0.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(9));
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
            visible: true,
        })
        .unwrap();
    builder
        .set_layer_attributes(LayerId(5), host_layer_attributes())
        .unwrap();
    for (id, name) in [(7u128, "SITE|OLD"), (8u128, "SITE|GONE")] {
        builder
            .insert_layer(Layer {
                id: LayerId(id),
                name: name.into(),
                visible: true,
            })
            .unwrap();
        let mut attributes = LayerAttributes::default();
        attributes.xref_dependent = true;
        builder
            .set_layer_attributes(LayerId(id), attributes)
            .unwrap();
    }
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
    builder
        .insert_entity(line_entity(12, 7, SpaceId::Model, 3))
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
    let host = builder.finish().expect("host");
    let drawing = run_import(&source_layer_only_doc(), None).expect("source");
    let outcome = plan_xref_merge(
        &host,
        "reload",
        &[reload_job(&host, drawing, true, VISRETAINMODE_COLOR)],
    )
    .expect("merge plan");
    assert!(outcome
        .removed_layers
        .iter()
        .any(|(id, _)| *id == LayerId(8)));
    assert!(!outcome
        .removed_layers
        .iter()
        .any(|(id, _)| *id == LayerId(7)));
    // The surviving stale row has no source layer to reload from and is not
    // rewritten by the mask; the shared SITE|WALLS row still gets the color.
    assert!(outcome
        .updated_layers
        .iter()
        .all(|(id, _, _)| *id != LayerId(7)));
    let updated = outcome
        .updated_layers
        .iter()
        .find(|(id, _, _)| *id == LayerId(5))
        .expect("the shared SITE|WALLS row gets the color reload");
    assert_eq!(updated.2.attributes.color.rgb, [0, 255, 0]);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "xref.layer_stale_removed"));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "xref.layer_stale_retained"));
}

fn source_layer_only_doc() -> acadrust::CadDocument {
    let mut document = acadrust::CadDocument::new();
    add_layer(&mut document, "WALLS", acadrust::Color::Index(3));
    add_model_line(
        &mut document,
        "WALLS",
        acadrust::types::Vector3::new(0.0, 0.0, 0.0),
        acadrust::types::Vector3::new(1.0, 0.0, 0.0),
    );
    document
}

fn open_host(mask: u16, visretain: bool, source_doc: acadrust::CadDocument) -> ImportedDrawing {
    let mut host = host_with_xref(
        "SITE",
        XrefSpec {
            path: "site.dxf",
            ..XrefSpec::default()
        },
        acadrust::types::Vector3::ZERO,
    );
    add_layer(&mut host, "SITE|WALLS", acadrust::Color::Index(1));
    add_layer(&mut host, "WALLS", acadrust::Color::Index(5));
    {
        let entry = host.layers.get_mut("SITE|WALLS").expect("host xref layer");
        entry.flags.xref_dependent = true;
        entry.flags.off = true;
        entry.flags.frozen = false;
        entry.flags.locked = false;
        entry.line_type = "Continuous".into();
    }
    host.header.retain_xref_visibility = visretain;
    let source = Arc::new(MemorySource::new(&[("site.dxf", dxf_bytes(&source_doc))]));
    let options = options(source).with_visretain_mode(mask);
    run_import(&host, Some(Arc::new(options))).expect("import succeeds")
}

#[test]
pub(crate) fn open_import_visretain_mode_reloads_selected_properties() {
    let layer = |drawing: &ImportedDrawing| {
        let row = drawing
            .database
            .layers()
            .find(|layer| layer.name == "SITE|WALLS")
            .expect("xref layer");
        (
            row.id,
            row.visible,
            drawing.database.layer_attributes(row.id),
        )
    };

    // Color bit only: green from the source, host off/linetype kept.
    let drawing = open_host(VISRETAINMODE_COLOR, true, full_source_doc());
    let (_, visible, attributes) = layer(&drawing);
    assert!(attributes.xref_dependent);
    assert_eq!(attributes.color.rgb, [0, 255, 0]);
    assert!(attributes.off, "host off is kept");
    assert!(!attributes.frozen, "host freeze is kept");
    assert_eq!(attributes.linetype, "Continuous");
    assert!(!visible);
    assert!(has_diagnostic(&drawing, "import.xref_layer_reloaded"));
    assert!(!has_diagnostic(&drawing, "import.xref_layer_collision"));
    assert!(!has_diagnostic(&drawing, "import.xref_layer_replaced"));

    // On/Off bit: the source off=false makes the layer visible; color stays red.
    let drawing = open_host(VISRETAINMODE_ON_OFF, true, full_source_doc());
    let (_, visible, attributes) = layer(&drawing);
    assert!(!attributes.off);
    assert!(!attributes.frozen, "host frozen=false is kept");
    assert_eq!(attributes.color.rgb, [255, 0, 0]);
    assert!(visible);

    // Freeze bit only: source frozen=true; host off remains.
    let drawing = open_host(VISRETAINMODE_FREEZE_THAW, true, full_source_doc());
    let (_, visible, attributes) = layer(&drawing);
    assert!(attributes.off, "host off is kept");
    assert!(attributes.frozen);
    assert!(!visible);
    assert_eq!(attributes.color.rgb, [255, 0, 0]);

    // Combined On/Off + Freeze keeps the host lineage visible=false because the
    // source freeze wins.
    let drawing = open_host(
        VISRETAINMODE_ON_OFF | VISRETAINMODE_FREEZE_THAW,
        true,
        full_source_doc(),
    );
    let (_, visible, attributes) = layer(&drawing);
    assert!(!attributes.off);
    assert!(attributes.frozen);
    assert!(!visible);

    // Mode 0 keeps every host override (round51 behavior).
    let drawing = open_host(0, true, full_source_doc());
    let (_, visible, attributes) = layer(&drawing);
    assert_eq!(attributes.color.rgb, [255, 0, 0]);
    assert!(attributes.off);
    assert!(!attributes.frozen);
    assert!(!visible);
    assert!(has_diagnostic(&drawing, "import.xref_layer_collision"));

    // VISRETAIN=0 ignores any mask.
    for mask in [0, VISRETAINMODE_COLOR, 2047] {
        let drawing = open_host(mask, false, full_source_doc());
        let (_, visible, attributes) = layer(&drawing);
        assert_eq!(attributes.color.rgb, [0, 255, 0], "mask {mask}");
        assert!(!attributes.off);
        assert!(attributes.frozen);
        assert_eq!(attributes.linetype, "DASHED");
        assert!(!visible);
        assert!(has_diagnostic(&drawing, "import.xref_layer_replaced"));
    }
}

#[test]
pub(crate) fn open_import_visretain_mode_keeps_local_layers_and_adds_new_ones() {
    let drawing = open_host(VISRETAINMODE_COLOR, true, with_new_layer(full_source_doc()));
    let local = drawing
        .database
        .layers()
        .find(|layer| layer.name == "WALLS")
        .expect("local layer");
    assert!(!drawing.database.layer_attributes(local.id).xref_dependent);
    assert_eq!(
        drawing.database.layer_attributes(local.id).color.rgb,
        [0, 0, 255]
    );
    let new_layer = drawing
        .database
        .layers()
        .find(|layer| layer.name == "SITE|NEW")
        .expect("new source layer is added");
    assert!(
        drawing
            .database
            .layer_attributes(new_layer.id)
            .xref_dependent
    );
}

#[test]
pub(crate) fn open_import_visretain_mode_applies_to_nested_xref_layers() {
    let inner = with_new_layer(source_layer_only_doc());
    let mut outer = acadrust::CadDocument::new();
    add_xref_block(
        &mut outer,
        "INNER",
        XrefSpec {
            path: "inner.dxf",
            ..XrefSpec::default()
        },
    );
    add_model_insert(&mut outer, "INNER", acadrust::types::Vector3::ZERO);
    let mut host = host_with_xref(
        "OUTER",
        XrefSpec {
            path: "outer.dxf",
            ..XrefSpec::default()
        },
        acadrust::types::Vector3::ZERO,
    );
    add_layer(&mut host, "OUTER|INNER|WALLS", acadrust::Color::Index(1));
    host.layers
        .get_mut("OUTER|INNER|WALLS")
        .expect("nested host layer")
        .flags
        .xref_dependent = true;
    host.header.retain_xref_visibility = true;
    let source = Arc::new(MemorySource::new(&[
        ("outer.dxf", dxf_bytes(&outer)),
        ("inner.dxf", dxf_bytes(&inner)),
    ]));
    let options = options(source).with_visretain_mode(VISRETAINMODE_COLOR);
    let drawing = run_import(&host, Some(Arc::new(options))).expect("import succeeds");
    let nested = drawing
        .database
        .layers()
        .find(|layer| layer.name == "OUTER|INNER|WALLS")
        .expect("nested namespaced layer");
    let attributes = drawing.database.layer_attributes(nested.id);
    assert!(attributes.xref_dependent);
    assert_eq!(
        attributes.color.rgb,
        [0, 255, 0],
        "the nested source color is reloaded through the mask"
    );
    assert!(has_diagnostic(&drawing, "import.xref_layer_reloaded"));
}

#[test]
pub(crate) fn runtime_reload_with_visretain_mode_stays_one_merge_plan() {
    // The plan reports one updated row for the shared xref-dependent layer and
    // never touches the local same-name layer; this is the exact outcome the
    // application applies as one transaction/undo step.
    let host = runtime_host(host_layer_attributes());
    let drawing = run_import(&with_new_layer(full_source_doc()), None).expect("source");
    let outcome = plan_xref_merge(
        &host,
        "reload",
        &[reload_job(
            &host,
            drawing,
            true,
            VISRETAINMODE_COLOR | VISRETAINMODE_PLOT,
        )],
    )
    .expect("merge plan");
    assert_eq!(outcome.updated_layers.len(), 1);
    let (id, before, after) = &outcome.updated_layers[0];
    assert_eq!(*id, LayerId(5));
    assert_eq!(before.attributes.color.rgb, [255, 0, 0]);
    assert_eq!(after.attributes.color.rgb, [0, 255, 0]);
    assert!(!after.attributes.plottable);
    assert!(
        !after.attributes.locked,
        "the Lock bit is clear so the host lock stays false"
    );
    assert_eq!(host.layer_attributes(LayerId(4)).color.rgb, [0, 0, 255]);
    let member = outcome
        .entity_rows
        .iter()
        .find(|entity| entity.space == SpaceId::Block(BlockId(1)))
        .expect("new member");
    assert_eq!(member.layer, LayerId(5));
    assert!(outcome
        .new_layers
        .iter()
        .any(|row| row.layer.name == "SITE|NEW"));
}

#[test]
pub(crate) fn runtime_attach_with_visretain_mode_reloads_selected_property() {
    // Attaching a new reference that reuses an existing orphan xref-dependent
    // row follows the same mask: color reloads, the host On/Off override stays.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(11));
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
            visible: false,
        })
        .unwrap();
    builder
        .set_layer_attributes(LayerId(5), host_layer_attributes())
        .unwrap();
    let host = builder.finish().expect("host");
    let drawing = run_import(&full_source_doc(), None).expect("source");
    let job = XrefAttachJob {
        name: "SITE".into(),
        overlay: false,
        new_raw_path: "site.dxf".into(),
        resolved_path: "/drawings/site.dxf".into(),
        path_type: None,
        visretain: true,
        visretain_mode: VISRETAINMODE_COLOR,
        drawing,
        placement_layer: LayerId(0),
        placement_transform: Transform3::identity(),
    };
    let outcome = plan_xref_attach(&host, "attach", &[job]).expect("attach plan");
    assert_eq!(outcome.updated_layers.len(), 1);
    let (id, before, after) = &outcome.updated_layers[0];
    assert_eq!(*id, LayerId(5));
    assert_eq!(before.attributes.color.rgb, [255, 0, 0]);
    assert_eq!(after.attributes.color.rgb, [0, 255, 0], "color reloads");
    assert!(after.attributes.off, "host On/Off is kept");
    assert!(!after.attributes.frozen);
    assert!(!after.layer.visible);
    assert_eq!(after.layer.name, "SITE|WALLS");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "import.xref_layer_reloaded"));
}
