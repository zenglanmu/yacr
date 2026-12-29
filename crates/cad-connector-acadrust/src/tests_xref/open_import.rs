use cad_db::{
    BlockRow, DrawingDatabase, DrawingDatabaseBuilder, LayerColor, LayerRow, XrefReplacePlan,
};

fn source_layer_doc(
    layer: &str,
    color: acadrust::Color,
    off: bool,
    frozen: bool,
    locked: bool,
) -> acadrust::CadDocument {
    let mut document = acadrust::CadDocument::new();
    add_layer(&mut document, layer, color);
    {
        let entry = document.layers.get_mut(layer).expect("source layer");
        entry.flags.off = off;
        entry.flags.frozen = frozen;
        entry.flags.locked = locked;
    }
    add_model_line(
        &mut document,
        layer,
        acadrust::types::Vector3::new(0.0, 0.0, 0.0),
        acadrust::types::Vector3::new(1.0, 0.0, 0.0),
    );
    document
}

fn with_new_layer(mut document: acadrust::CadDocument) -> acadrust::CadDocument {
    add_layer(&mut document, "NEW", acadrust::Color::Index(4));
    document
}

fn add_override_layer(document: &mut acadrust::CadDocument, name: &str, color: acadrust::Color) {
    add_layer(document, name, color);
    document
        .layers
        .get_mut(name)
        .expect("host override layer")
        .flags
        .xref_dependent = true;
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

/// Host with layers `0`, `SITE|WALLS` (id 5), `WALLS` (id 6), a `SITE` xref
/// block whose old member 10 sits on `SITE|WALLS`, a surviving model line 11
/// on `SITE|WALLS`, and the placement INSERT 1.
fn merge_host_builder(
    xref_layer_dependent: bool,
    share_xref_layer: bool,
) -> DrawingDatabaseBuilder {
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
            visible: true,
        })
        .unwrap();
    let mut xref_attributes = LayerAttributes::default();
    xref_attributes.xref_dependent = xref_layer_dependent;
    xref_attributes.color = LayerColor {
        aci: Some(1),
        rgb: [255, 0, 0],
    };
    builder
        .set_layer_attributes(LayerId(5), xref_attributes)
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(6),
            name: "WALLS".into(),
            visible: true,
        })
        .unwrap();
    let mut local_attributes = LayerAttributes::default();
    local_attributes.color = LayerColor {
        aci: Some(5),
        rgb: [0, 0, 255],
    };
    builder
        .set_layer_attributes(LayerId(6), local_attributes)
        .unwrap();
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
    if share_xref_layer {
        builder
            .insert_entity(line_entity(11, 5, SpaceId::Model, 2))
            .unwrap();
    }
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
    builder
}

fn source_with_walls() -> (acadrust::CadDocument, ImportedDrawing) {
    let source_doc = with_new_layer(source_layer_doc(
        "WALLS",
        acadrust::Color::Index(3),
        false,
        false,
        false,
    ));
    let drawing = run_import(&source_doc, None).expect("source imports");
    (source_doc, drawing)
}

fn reload_job(host: &DrawingDatabase, drawing: ImportedDrawing, visretain: bool) -> XrefMergeJob {
    XrefMergeJob {
        replace: host
            .plan_xref_replace("SITE", "reload")
            .expect("replace plan"),
        drawing,
        new_raw_path: "site.dxf".into(),
        resolved_path: "/drawings/site.dxf".into(),
        path_type: None,
        visretain,
        visretain_mode: 0,
        xref_override: false,
    }
}

#[test]
pub(crate) fn open_import_visretain_one_keeps_host_xref_layer_and_adds_new_source_layers() {
    let mut host = host_with_xref(
        "SITE",
        XrefSpec {
            path: "site.dxf",
            ..XrefSpec::default()
        },
        acadrust::types::Vector3::ZERO,
    );
    add_override_layer(&mut host, "SITE|WALLS", acadrust::Color::Index(1));
    add_layer(&mut host, "WALLS", acadrust::Color::Index(5));
    let source = Arc::new(MemorySource::new(&[(
        "site.dxf",
        dxf_bytes(&with_new_layer(source_layer_doc(
            "WALLS",
            acadrust::Color::Index(3),
            false,
            false,
            false,
        ))),
    )]));
    let drawing = run_import(&host, Some(Arc::new(options(source)))).expect("import succeeds");

    let rows: Vec<_> = drawing
        .database
        .layers()
        .filter(|layer| layer.name == "SITE|WALLS")
        .collect();
    assert_eq!(rows.len(), 1, "the host row is reused, never duplicated");
    let attributes = drawing.database.layer_attributes(rows[0].id);
    assert!(attributes.xref_dependent);
    assert_eq!(attributes.color.rgb, [255, 0, 0], "host override is kept");
    assert!(attributes.is_visible());

    let new_layer = drawing
        .database
        .layers()
        .find(|layer| layer.name == "SITE|NEW")
        .expect("new source layer added under the namespace");
    assert!(
        drawing
            .database
            .layer_attributes(new_layer.id)
            .xref_dependent
    );

    let local = drawing
        .database
        .layers()
        .find(|layer| layer.name == "WALLS")
        .expect("local layer is untouched");
    assert!(!drawing.database.layer_attributes(local.id).xref_dependent);
    assert_eq!(
        drawing.database.layer_attributes(local.id).color.aci,
        Some(5)
    );

    let block = block_named(&drawing, "SITE");
    assert_eq!(block.entities.len(), 1);
    assert_eq!(entity(&drawing, block.entities[0]).layer, rows[0].id);
    assert!(has_diagnostic(&drawing, "import.xref_layer_collision"));
    assert!(!has_diagnostic(&drawing, "import.xref_layer_replaced"));
}

#[test]
pub(crate) fn open_import_visretain_zero_replaces_host_xref_layer_in_place() {
    let mut host = host_with_xref(
        "SITE",
        XrefSpec {
            path: "site.dxf",
            ..XrefSpec::default()
        },
        acadrust::types::Vector3::ZERO,
    );
    add_override_layer(&mut host, "SITE|WALLS", acadrust::Color::Index(1));
    add_layer(&mut host, "WALLS", acadrust::Color::Index(5));
    host.header.retain_xref_visibility = false;
    let source = Arc::new(MemorySource::new(&[(
        "site.dxf",
        dxf_bytes(&with_new_layer(source_layer_doc(
            "WALLS",
            acadrust::Color::Index(3),
            true,
            true,
            true,
        ))),
    )]));
    let drawing = run_import(&host, Some(Arc::new(options(source)))).expect("import succeeds");

    let rows: Vec<_> = drawing
        .database
        .layers()
        .filter(|layer| layer.name == "SITE|WALLS")
        .collect();
    assert_eq!(rows.len(), 1, "the row is updated, not duplicated");
    let attributes = drawing.database.layer_attributes(rows[0].id);
    assert!(attributes.xref_dependent);
    assert_eq!(attributes.color.rgb, [0, 255, 0], "source colour wins");
    assert_eq!(attributes.color.aci, Some(3));
    assert!(attributes.off);
    assert!(attributes.frozen);
    assert!(attributes.locked);
    assert!(
        !rows[0].visible,
        "layer visibility follows the source flags"
    );

    let local = drawing
        .database
        .layers()
        .find(|layer| layer.name == "WALLS")
        .expect("local layer is untouched");
    assert!(!drawing.database.layer_attributes(local.id).xref_dependent);
    assert_eq!(
        drawing.database.layer_attributes(local.id).color.aci,
        Some(5)
    );
    assert!(drawing.database.layer_attributes(local.id).is_visible());

    let block = block_named(&drawing, "SITE");
    assert_eq!(entity(&drawing, block.entities[0]).layer, rows[0].id);
    assert!(has_diagnostic(&drawing, "import.xref_layer_replaced"));
    assert!(!has_diagnostic(&drawing, "import.xref_layer_collision"));
}

#[test]
pub(crate) fn open_import_visretain_modes_never_overwrite_a_non_xref_target_layer() {
    for visretain in [true, false] {
        let mut host = host_with_xref(
            "SITE",
            XrefSpec {
                path: "site.dxf",
                ..XrefSpec::default()
            },
            acadrust::types::Vector3::ZERO,
        );
        add_layer(&mut host, "SITE|WALLS", acadrust::Color::Index(1));
        host.header.retain_xref_visibility = visretain;
        let source = Arc::new(MemorySource::new(&[(
            "site.dxf",
            dxf_bytes(&source_layer_doc(
                "WALLS",
                acadrust::Color::Index(3),
                false,
                false,
                false,
            )),
        )]));
        let drawing = run_import(&host, Some(Arc::new(options(source)))).expect("import succeeds");
        let rows: Vec<_> = drawing
            .database
            .layers()
            .filter(|layer| layer.name == "SITE|WALLS")
            .collect();
        assert_eq!(rows.len(), 1, "never two rows with the same name");
        let attributes = drawing.database.layer_attributes(rows[0].id);
        assert!(!attributes.xref_dependent, "the non-xref host row stays");
        assert_eq!(attributes.color.rgb, [255, 0, 0], "host attributes win");
        assert!(has_diagnostic(&drawing, "import.xref_layer_collision"));
        assert!(!has_diagnostic(&drawing, "import.xref_layer_replaced"));
    }
}

#[test]
pub(crate) fn nested_xref_layer_override_follows_the_host_visretain() {
    let inner = with_new_layer(source_layer_doc(
        "WALLS",
        acadrust::Color::Index(3),
        false,
        false,
        false,
    ));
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
    for visretain in [true, false] {
        let mut host = host_with_xref(
            "OUTER",
            XrefSpec {
                path: "outer.dxf",
                ..XrefSpec::default()
            },
            acadrust::types::Vector3::ZERO,
        );
        add_override_layer(&mut host, "OUTER|INNER|WALLS", acadrust::Color::Index(1));
        host.header.retain_xref_visibility = visretain;
        let source = Arc::new(MemorySource::new(&[
            ("outer.dxf", dxf_bytes(&outer)),
            ("inner.dxf", dxf_bytes(&inner)),
        ]));
        let drawing = run_import(&host, Some(Arc::new(options(source)))).expect("import succeeds");
        let layer = drawing
            .database
            .layers()
            .find(|layer| layer.name == "OUTER|INNER|WALLS")
            .expect("nested namespaced layer");
        let attributes = drawing.database.layer_attributes(layer.id);
        assert!(attributes.xref_dependent);
        if visretain {
            assert_eq!(attributes.color.rgb, [255, 0, 0]);
            assert!(!has_diagnostic(&drawing, "import.xref_layer_replaced"));
        } else {
            assert_eq!(attributes.color.rgb, [0, 255, 0]);
            assert!(has_diagnostic(&drawing, "import.xref_layer_replaced"));
        }
    }
}

#[test]
pub(crate) fn runtime_merge_visretain_one_keeps_the_shared_xref_layer() {
    let host = merge_host_builder(true, true).finish().expect("host");
    let (_source_doc, drawing) = source_with_walls();
    let outcome =
        plan_xref_merge(&host, "reload", &[reload_job(&host, drawing, true)]).expect("merge plan");
    assert!(outcome.updated_layers.is_empty());
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "import.xref_layer_collision"));
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "import.xref_layer_replaced"));
    let member = outcome
        .entity_rows
        .iter()
        .find(|entity| entity.space == SpaceId::Block(BlockId(1)))
        .expect("new member entity");
    assert_eq!(member.layer, LayerId(5), "existing layer id is reused");
    assert!(outcome
        .new_layers
        .iter()
        .any(|row| row.layer.name == "SITE|NEW"));
    assert!(outcome
        .new_layers
        .iter()
        .all(|row| row.layer.name != "WALLS"));
    assert_eq!(host.layer_attributes(LayerId(5)).color.rgb, [255, 0, 0]);
    assert_eq!(host.layer_attributes(LayerId(6)).color.rgb, [0, 0, 255]);
}

#[test]
pub(crate) fn runtime_merge_visretain_zero_updates_the_shared_xref_layer_in_place() {
    let host = merge_host_builder(true, true).finish().expect("host");
    let (_source_doc, drawing) = source_with_walls();
    let outcome =
        plan_xref_merge(&host, "reload", &[reload_job(&host, drawing, false)]).expect("merge plan");
    let updated: Vec<_> = outcome
        .updated_layers
        .iter()
        .filter(|(id, _, _)| *id == LayerId(5))
        .collect();
    assert_eq!(updated.len(), 1, "one in-place update for SITE|WALLS");
    let (id, before, after) = updated[0];
    assert_eq!(*id, LayerId(5), "the host layer id is preserved");
    assert_eq!(before.attributes.color.rgb, [255, 0, 0]);
    assert_eq!(before.layer.name, "SITE|WALLS");
    assert_eq!(after.attributes.color.rgb, [0, 255, 0]);
    assert!(after.attributes.xref_dependent);
    assert_eq!(after.layer.id, LayerId(5));
    assert_eq!(after.layer.name, "SITE|WALLS");
    assert!(after.layer.visible);
    let member = outcome
        .entity_rows
        .iter()
        .find(|entity| entity.space == SpaceId::Block(BlockId(1)))
        .expect("new member entity");
    assert_eq!(member.layer, LayerId(5), "member references the same id");
    assert!(outcome
        .new_layers
        .iter()
        .all(|row| row.layer.name != "WALLS" && row.layer.name != "SITE|WALLS"));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "import.xref_layer_replaced"));
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "import.xref_layer_collision"));
    assert_eq!(host.layer_attributes(LayerId(5)).color.rgb, [255, 0, 0]);
    assert_eq!(host.layer_attributes(LayerId(6)).color.rgb, [0, 0, 255]);
}
