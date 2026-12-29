
#[test]
pub(crate) fn runtime_merge_never_overwrites_a_non_xref_target_layer() {
    for visretain in [true, false] {
        let host = merge_host_builder(false, true).finish().expect("host");
        let (_source_doc, drawing) = source_with_walls();
        let error = match plan_xref_merge(&host, "reload", &[reload_job(&host, drawing, visretain)])
        {
            Err(error) => error,
            Ok(_) => panic!("a non-xref host target layer is a collision refusal"),
        };
        let text = error.to_string();
        assert!(
            text.contains("xref.reload_layer_collision"),
            "visretain={visretain}: {text}"
        );
        assert_eq!(host.layer_attributes(LayerId(5)).color.rgb, [255, 0, 0]);
    }
}

#[test]
pub(crate) fn runtime_reload_applies_visretain_to_nested_xref_layers() {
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
                name: "OUTER|INNER|WALLS".into(),
                visible: true,
            })
            .unwrap();
        let mut xref_attributes = LayerAttributes::default();
        xref_attributes.xref_dependent = true;
        xref_attributes.color = LayerColor {
            aci: Some(1),
            rgb: [255, 0, 0],
        };
        builder
            .set_layer_attributes(LayerId(5), xref_attributes)
            .unwrap();
        builder
            .insert_block(BlockDefinition {
                id: BlockId(1),
                entities: vec![EntityId(10)],
                dynamic_visibility: None,
            })
            .unwrap();
        builder
            .set_block_metadata(BlockId(1), "OUTER", Point3::default())
            .unwrap();
        builder
            .insert_entity(line_entity(10, 5, SpaceId::Block(BlockId(1)), 0))
            .unwrap();
        builder.insert_entity(insert_entity(1, 1, 1)).unwrap();
        builder
            .insert_external_reference(ExternalReference {
                name: "OUTER".into(),
                raw_path: "outer.dxf".into(),
                resolved_path: Some("/drawings/outer.dxf".into()),
                block: Some(BlockId(1)),
                overlay: false,
                depth: 0,
                status: ExternalReferenceStatus::Loaded,
                reason: None,
                path_type: None,
            })
            .unwrap();
        let host = builder.finish().expect("host");
        let source = Arc::new(MemorySource::new(&[
            ("outer.dxf", dxf_bytes(&outer)),
            ("inner.dxf", dxf_bytes(&inner)),
        ]));
        let options = Arc::new(options(source));
        let loaded = load_runtime_xref("outer.dxf", Some(&options), None)
            .expect("runtime nested source loads");
        let job = XrefMergeJob {
            replace: host
                .plan_xref_replace("OUTER", "reload")
                .expect("replace plan"),
            drawing: loaded.drawing,
            new_raw_path: "outer.dxf".into(),
            resolved_path: loaded.normalized_path,
            path_type: None,
            visretain,
            visretain_mode: 0,
            xref_override: false,
        };
        let outcome = plan_xref_merge(&host, "reload", &[job]).expect("merge plan");
        assert!(outcome
            .removed_layers
            .iter()
            .all(|(id, _)| *id != LayerId(5)));
        let member = outcome
            .entity_rows
            .iter()
            .find(|entity| {
                matches!(entity.geometry, SemanticGeometry::Line { .. })
                    && entity.layer == LayerId(5)
            })
            .expect("nested member line");
        assert_ne!(
            member.space,
            SpaceId::Block(BlockId(1)),
            "the loaded inner xref member lives in the nested block, not in OUTER itself"
        );
        assert!(outcome.block_rows.iter().any(|(_, _, row)| {
            row.metadata
                .as_ref()
                .is_some_and(|metadata| metadata.name == "OUTER$0$INNER")
        }));
        if visretain {
            assert!(outcome.updated_layers.is_empty());
        } else {
            assert_eq!(outcome.updated_layers.len(), 1);
            assert_eq!(outcome.updated_layers[0].0, LayerId(5));
            assert_eq!(
                outcome.updated_layers[0].2.attributes.color.rgb,
                [0, 255, 0]
            );
        }
    }
}

#[test]
pub(crate) fn runtime_merge_reuses_unshared_old_xref_layers_in_both_modes() {
    for visretain in [true, false] {
        let host = merge_host_builder(true, false).finish().expect("host");
        let replace = host
            .plan_xref_replace("SITE", "reload")
            .expect("replace plan");
        assert!(
            replace
                .layer_rows
                .iter()
                .any(|(id, row)| *id == LayerId(5) && row.layer.name == "SITE|WALLS"),
            "an unshared old xref layer is scheduled for removal"
        );
        let (_source_doc, drawing) = source_with_walls();
        let job = XrefMergeJob {
            replace,
            drawing,
            new_raw_path: "site.dxf".into(),
            resolved_path: "/drawings/site.dxf".into(),
            path_type: None,
            visretain,
            visretain_mode: 0,
            xref_override: false,
        };
        let outcome = plan_xref_merge(&host, "reload", &[job]).expect("merge plan");
        assert!(
            !outcome
                .removed_layers
                .iter()
                .any(|(id, _)| *id == LayerId(5)),
            "visretain={visretain}: the reused row is not deleted"
        );
        let member = outcome
            .entity_rows
            .iter()
            .find(|entity| entity.space == SpaceId::Block(BlockId(1)))
            .expect("new member entity");
        assert_eq!(member.layer, LayerId(5), "the old layer id is reused");
        if visretain {
            assert!(outcome.updated_layers.is_empty());
            assert!(outcome
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "import.xref_layer_collision"));
        } else {
            assert_eq!(outcome.updated_layers.len(), 1);
            let (id, before, after) = &outcome.updated_layers[0];
            assert_eq!(*id, LayerId(5));
            assert_eq!(before.attributes.color.rgb, [255, 0, 0]);
            assert_eq!(after.attributes.color.rgb, [0, 255, 0]);
            assert!(outcome
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "import.xref_layer_replaced"));
        }
    }
}

#[test]
pub(crate) fn runtime_merge_reports_stale_layers_and_keeps_referenced_rows() {
    let mut builder = merge_host_builder(true, true);
    // Shared stale layer: a surviving model line keeps referencing it.
    builder
        .insert_layer(Layer {
            id: LayerId(7),
            name: "SITE|OLD".into(),
            visible: true,
        })
        .unwrap();
    let mut old_attributes = LayerAttributes::default();
    old_attributes.xref_dependent = true;
    old_attributes.color = LayerColor {
        aci: Some(4),
        rgb: [0, 255, 255],
    };
    builder
        .set_layer_attributes(LayerId(7), old_attributes)
        .unwrap();
    builder
        .insert_entity(line_entity(12, 7, SpaceId::Model, 3))
        .unwrap();
    // Unshared stale layer: no surviving entity or viewport uses it.
    builder
        .insert_layer(Layer {
            id: LayerId(8),
            name: "SITE|GONE".into(),
            visible: true,
        })
        .unwrap();
    let mut gone_attributes = LayerAttributes::default();
    gone_attributes.xref_dependent = true;
    builder
        .set_layer_attributes(LayerId(8), gone_attributes)
        .unwrap();
    let host = builder.finish().expect("host");
    let (_source_doc, drawing) = source_with_walls();
    let outcome =
        plan_xref_merge(&host, "reload", &[reload_job(&host, drawing, false)]).expect("merge plan");
    assert!(outcome
        .removed_layers
        .iter()
        .any(|(id, row)| *id == LayerId(8) && row.layer.name == "SITE|GONE"));
    assert!(!outcome
        .removed_layers
        .iter()
        .any(|(id, _)| *id == LayerId(7)));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "xref.layer_stale_retained"
            && diagnostic.message.contains("SITE|OLD")));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "xref.layer_stale_removed"
            && diagnostic.message.contains("SITE|GONE")));
    assert!(outcome
        .updated_layers
        .iter()
        .all(|(id, _, _)| *id != LayerId(7) && *id != LayerId(8)));
}

#[test]
pub(crate) fn runtime_attach_visretain_controls_reused_orphan_xref_layer() {
    let build_host = || {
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
        let mut attributes = LayerAttributes::default();
        attributes.xref_dependent = true;
        attributes.color = LayerColor {
            aci: Some(1),
            rgb: [255, 0, 0],
        };
        builder
            .set_layer_attributes(LayerId(5), attributes)
            .unwrap();
        builder.finish().expect("host")
    };
    let source_doc = with_new_layer(source_layer_doc(
        "WALLS",
        acadrust::Color::Index(3),
        false,
        false,
        false,
    ));
    for visretain in [true, false] {
        let host = build_host();
        let drawing = run_import(&source_doc, None).expect("source imports");
        let job = XrefAttachJob {
            name: "SITE".into(),
            overlay: false,
            new_raw_path: "site.dxf".into(),
            resolved_path: "/drawings/site.dxf".into(),
            path_type: None,
            visretain,
            visretain_mode: 0,
            xref_override: false,
            drawing,
            placement_layer: LayerId(0),
            placement_transform: Transform3::identity(),
        };
        let outcome = plan_xref_attach(&host, "attach", &[job]).expect("attach plan");
        if visretain {
            assert!(outcome.updated_layers.is_empty());
            assert!(outcome
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "import.xref_layer_collision"));
        } else {
            assert_eq!(outcome.updated_layers.len(), 1);
            let (id, _before, after) = &outcome.updated_layers[0];
            assert_eq!(*id, LayerId(5));
            assert_eq!(after.attributes.color.rgb, [0, 255, 0]);
        }
        let member = outcome
            .entity_rows
            .iter()
            .find(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }))
            .expect("merged member line");
        assert_eq!(member.layer, LayerId(5));
    }
}
