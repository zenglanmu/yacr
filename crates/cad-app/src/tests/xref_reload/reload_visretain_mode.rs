
#[test]
fn reload_with_visretain_and_mode_reloads_only_selected_properties() {
    // VISRETAIN=1 + VISRETAINMODE color bit: the source colour wins (green)
    // while the host on/thawed state stays. Same LayerId; one undo step.
    let (mut app, mut session) = layer_fixture(true, true);
    session
        .set_vis_retain_mode(cad_db::VISRETAINMODE_COLOR)
        .expect("VISRETAINMODE 16");
    let before_layer = db_of(&app)
        .layer_id_by_name("REF|WALLS")
        .expect("host xref layer");
    let outcome = reload(
        &mut app,
        &mut session,
        &["REF"],
        &[("base.dxf", referenced_walls_dxf(-3, 1))],
        Some("/drawings/host.dxf"),
    )
    .expect("reload succeeds");
    let drawing = db_of(&app);
    let after_layer = drawing
        .layer_id_by_name("REF|WALLS")
        .expect("xref layer kept");
    assert_eq!(after_layer, before_layer, "the host layer id is kept");
    let attributes = drawing.layer_attributes(after_layer);
    assert!(attributes.xref_dependent);
    assert_eq!(
        attributes.color.rgb,
        [0, 255, 0],
        "color reloads from source"
    );
    assert!(!attributes.off, "host On/Off is kept");
    assert!(!attributes.frozen, "host Freeze/Thaw is kept");
    assert!(drawing.layer(after_layer).expect("layer row").visible);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "import.xref_layer_reloaded"));
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "import.xref_layer_replaced"));

    // Undo restores the host override in the same one-step record.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let restored = db_of(&app)
        .layer_id_by_name("REF|WALLS")
        .expect("xref layer restored");
    assert_eq!(
        db_of(&app).layer_attributes(restored).color.rgb,
        [255, 0, 0]
    );
    assert!(!db_of(&app).layer_attributes(restored).off);
}

#[test]
fn reload_with_visretain_and_mode_on_off_keeps_the_host_color() {
    // VISRETAIN=1 + On/Off bit: the source off flag is reloaded (the source is
    // off) while the host red colour stays; the row becomes invisible.
    let (mut app, mut session) = layer_fixture(true, true);
    session
        .set_vis_retain_mode(cad_db::VISRETAINMODE_ON_OFF)
        .expect("VISRETAINMODE 1");
    let outcome = reload(
        &mut app,
        &mut session,
        &["REF"],
        &[("base.dxf", referenced_walls_dxf(-3, 1))],
        Some("/drawings/host.dxf"),
    )
    .expect("reload succeeds");
    let drawing = db_of(&app);
    let layer = drawing
        .layer_id_by_name("REF|WALLS")
        .expect("xref layer kept");
    let attributes = drawing.layer_attributes(layer);
    assert!(attributes.off, "source On/Off is reloaded");
    assert_eq!(attributes.color.rgb, [255, 0, 0], "host colour is kept");
    assert!(!attributes.frozen, "host Freeze/Thaw is kept");
    assert!(!drawing.layer(layer).expect("layer row").visible);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "import.xref_layer_reloaded"));
}

#[test]
fn reload_with_visretain_zero_ignores_the_mode_mask() {
    // VISRETAIN=0 replaces the whole row regardless of VISRETAINMODE.
    let (mut app, mut session) = layer_fixture(true, true);
    session.set_visretain(false);
    session
        .set_vis_retain_mode(2047)
        .expect("VISRETAINMODE 2047");
    let outcome = reload(
        &mut app,
        &mut session,
        &["REF"],
        &[("base.dxf", referenced_walls_dxf(-3, 1))],
        Some("/drawings/host.dxf"),
    )
    .expect("reload succeeds");
    let drawing = db_of(&app);
    let layer = drawing
        .layer_id_by_name("REF|WALLS")
        .expect("xref layer kept");
    let attributes = drawing.layer_attributes(layer);
    assert_eq!(attributes.color.rgb, [0, 255, 0], "source colour wins");
    assert!(attributes.off, "source off wins");
    assert!(attributes.frozen, "source frozen wins");
    assert!(!drawing.layer(layer).expect("layer row").visible);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "import.xref_layer_replaced"));
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "import.xref_layer_reloaded"));
}

#[test]
fn reload_with_visretain_mode_still_refuses_locked_layers() {
    // A locked xref-dependent row refuses the reload before any merge.
    let (mut app, mut session) = layer_fixture(true, false);
    {
        let document = app
            .workspace
            .documents
            .get_mut(&DocumentId(1))
            .expect("document");
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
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
                name: "REF|WALLS".into(),
                visible: true,
            })
            .unwrap();
        let mut locked = LayerAttributes::default();
        locked.xref_dependent = true;
        locked.locked = true;
        locked.color = LayerColor {
            aci: Some(1),
            rgb: [255, 0, 0],
        };
        builder.set_layer_attributes(LayerId(5), locked).unwrap();
        block(&mut builder, 1, "REF", &[10]);
        builder
            .insert_entity(line(10, 5, SpaceId::Block(BlockId(1)), 0))
            .unwrap();
        builder
            .insert_entity(insert(1, 1, SpaceId::Model, 1))
            .unwrap();
        builder
            .insert_external_reference(reference(
                "REF",
                "base.dxf",
                1,
                ExternalReferenceStatus::Loaded,
            ))
            .unwrap();
        document.drawing = Arc::new(builder.finish().expect("fixture"));
    }
    session
        .set_vis_retain_mode(cad_db::VISRETAINMODE_COLOR)
        .expect("VISRETAINMODE 16");
    let before = revision(&app);
    let error = reload(
        &mut app,
        &mut session,
        &["REF"],
        &[("base.dxf", referenced_walls_dxf(3, 0))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("a locked xref-dependent layer refuses the reload");
    assert!(error.to_string().contains("xref.reload_locked"), "{error}");
    assert_eq!(revision(&app), before, "refusal writes nothing");
    assert_eq!(
        db_of(&app).layer_attributes(LayerId(5)).color.rgb,
        [255, 0, 0]
    );
}
