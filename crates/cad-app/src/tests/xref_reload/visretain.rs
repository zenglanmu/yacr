//! `VISRETAIN` reload contracts.
//!
//! Reload keeps an existing xref-dependent layer row's host overrides when
//! `VISRETAIN` is 1 and replaces that same row's attributes and visibility
//! from the referenced drawing when it is 0, preserving the host `LayerId` so
//! host entities and viewport layer overrides keep referencing it. A non-xref
//! host layer with the target name still refuses the reload instead of being
//! overwritten. Old xref-dependent layers that the source no longer defines
//! are reported: rows still referenced by host content are retained,
//! unreferenced rows are removed.

use super::*;
use cad_db::{BlockDefinition, LayerColor};

/// Minimal AC1015 referenced drawing: layer `0` and `WALLS`, one model-space
/// LINE on `WALLS`. A negative `color` encodes an off layer (group 62); the
/// group 70 flags carry freeze (`1`) and lock (`4`).
fn referenced_walls_dxf(color: i16, flags: u16) -> String {
    format!(
        "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n0\nENDSEC\n\
         0\nSECTION\n2\nTABLES\n\
         0\nTABLE\n2\nLAYER\n5\n2\n100\nAcDbSymbolTable\n70\n2\n\
         0\nLAYER\n5\n10\n100\nAcDbSymbolTableRecord\n100\nAcDbLayerTableRecord\n2\n0\n70\n0\n62\n7\n6\nContinuous\n\
         0\nLAYER\n5\n11\n100\nAcDbSymbolTableRecord\n100\nAcDbLayerTableRecord\n2\nWALLS\n70\n{flags}\n62\n{color}\n6\nContinuous\n\
         0\nENDTAB\n\
         0\nENDSEC\n\
         0\nSECTION\n2\nBLOCKS\n0\nENDSEC\n\
         0\nSECTION\n2\nENTITIES\n\
         0\nLINE\n5\n20\n100\nAcDbEntity\n8\nWALLS\n100\nAcDbLine\n10\n0.0\n20\n0.0\n30\n0.0\n11\n2.0\n21\n0.0\n31\n0.0\n\
         0\nENDSEC\n0\nEOF\n"
    )
}

fn merge_layers(builder: &mut DrawingDatabaseBuilder) {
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
    // Local layer with the same name as the referenced layer: never touched.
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
    // Existing xref-dependent layer with a host override (red).
    builder
        .insert_layer(Layer {
            id: LayerId(5),
            name: "REF|WALLS".into(),
            visible: true,
        })
        .unwrap();
    let mut xref = LayerAttributes::default();
    xref.xref_dependent = true;
    xref.color = LayerColor {
        aci: Some(1),
        rgb: [255, 0, 0],
    };
    builder.set_layer_attributes(LayerId(5), xref).unwrap();
}

/// Host with `REF|WALLS` referenced by both the old xref member and a
/// surviving host model line, a local `WALLS`, and the `REF` xref row.
fn layer_fixture(visretain: bool, share_xref_layer: bool) -> (Application, SessionState) {
    let (mut app, mut session) = application_with_document();
    session.set_visretain(visretain);
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    merge_layers(&mut builder);
    block(&mut builder, 1, "REF", &[10]);
    builder
        .insert_entity(line(10, 5, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    if share_xref_layer {
        builder
            .insert_entity(line(11, 5, SpaceId::Model, 2))
            .unwrap();
    }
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
    publish(&mut app, builder);
    (app, session)
}

#[test]
fn reload_with_visretain_one_keeps_host_xref_layer_overrides() {
    let (mut app, mut session) = layer_fixture(true, true);
    let before_layer = db_of(&app)
        .layer_id_by_name("REF|WALLS")
        .expect("host xref layer");
    let outcome = reload(
        &mut app,
        &mut session,
        &["REF"],
        &[("base.dxf", referenced_walls_dxf(3, 0))],
        Some("/drawings/host.dxf"),
    )
    .expect("reload succeeds");
    let drawing = db_of(&app);
    let after_layer = drawing
        .layer_id_by_name("REF|WALLS")
        .expect("xref layer kept");
    assert_eq!(after_layer, before_layer, "the host layer id is unchanged");
    let attributes = drawing.layer_attributes(after_layer);
    assert!(attributes.xref_dependent);
    assert_eq!(attributes.color.rgb, [255, 0, 0], "host override is kept");
    assert_eq!(attributes.color.aci, Some(1));
    assert!(drawing.layer(after_layer).expect("layer row").visible);
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "import.xref_layer_replaced"));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "import.xref_layer_collision"));
    // The referenced members remap onto the kept host row.
    let members = drawing.block(BlockId(1)).expect("block").entities.clone();
    assert!(!members.is_empty());
    assert!(members
        .iter()
        .all(|id| drawing.entity(*id).expect("member").layer == after_layer));
    // The local same-name layer is untouched.
    let local = drawing.layer_id_by_name("WALLS").expect("local layer");
    assert!(!drawing.layer_attributes(local).xref_dependent);
    assert_eq!(drawing.layer_attributes(local).color.rgb, [0, 0, 255]);
    // A new source layer is still added under the namespace.
    assert!(drawing.layer_id_by_name("REF|0").is_some());
}

#[test]
fn reload_with_visretain_zero_overwrites_host_xref_layer_and_keeps_references() {
    let (mut app, mut session) = layer_fixture(true, true);
    // The SETVAR payload is the live owner of VISRETAIN; the reload reads it.
    app.execute(
        &mut session,
        command(
            CommandId::SetVar,
            CommandPayload::LayerSettings(crate::LayerSettingsWrite::Visretain(false)),
        ),
    )
    .expect("SETVAR VISRETAIN 0");
    assert!(!session.visretain());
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
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "import.xref_layer_replaced"));
    let drawing = db_of(&app);
    let after_layer = drawing
        .layer_id_by_name("REF|WALLS")
        .expect("xref layer kept");
    assert_eq!(
        after_layer, before_layer,
        "the host layer id is preserved, not reallocated"
    );
    let attributes = drawing.layer_attributes(after_layer);
    assert!(attributes.xref_dependent);
    assert_eq!(attributes.color.rgb, [0, 255, 0], "source colour wins");
    assert_eq!(attributes.color.aci, Some(3));
    assert!(attributes.off);
    assert!(attributes.frozen);
    assert!(!drawing.layer(after_layer).expect("layer row").visible);
    // The referenced members remap onto the same host row.
    let members = drawing.block(BlockId(1)).expect("block").entities.clone();
    assert!(!members.is_empty());
    assert!(members
        .iter()
        .all(|id| drawing.entity(*id).expect("member").layer == after_layer));
    // The surviving host line still references the same row.
    assert_eq!(
        drawing.entity(EntityId(11)).expect("surviving line").layer,
        after_layer
    );
    // The local same-name layer is untouched.
    let local = drawing.layer_id_by_name("WALLS").expect("local layer");
    assert!(!drawing.layer_attributes(local).xref_dependent);
    assert_eq!(drawing.layer_attributes(local).color.rgb, [0, 0, 255]);
    assert!(drawing.layer(local).expect("local row").visible);

    // The in-place layer update is part of the same one-step undo record.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let drawing = db_of(&app);
    let restored = drawing
        .layer_id_by_name("REF|WALLS")
        .expect("xref layer restored");
    assert_eq!(restored, before_layer);
    assert_eq!(
        drawing.layer_attributes(restored).color.rgb,
        [255, 0, 0],
        "undo restores the host override"
    );
    assert!(drawing.layer(restored).expect("layer row").visible);
}

#[test]
fn reload_with_visretain_one_keeps_overrides_on_an_xref_only_layer() {
    // No surviving host entity references REF|WALLS: the old row is only used
    // by the xref's own members, which reload replaces. VISRETAIN=1 must still
    // keep the host row and its override instead of recreating it from source.
    let (mut app, mut session) = layer_fixture(true, false);
    let before_layer = db_of(&app)
        .layer_id_by_name("REF|WALLS")
        .expect("host xref layer");
    let outcome = reload(
        &mut app,
        &mut session,
        &["REF"],
        &[("base.dxf", referenced_walls_dxf(3, 0))],
        Some("/drawings/host.dxf"),
    )
    .expect("reload succeeds");
    let drawing = db_of(&app);
    let after_layer = drawing
        .layer_id_by_name("REF|WALLS")
        .expect("xref layer kept");
    assert_eq!(
        after_layer, before_layer,
        "the old xref-only layer id is reused, not reallocated"
    );
    let attributes = drawing.layer_attributes(after_layer);
    assert!(attributes.xref_dependent);
    assert_eq!(attributes.color.rgb, [255, 0, 0], "host override is kept");
    assert!(drawing.layer(after_layer).expect("layer row").visible);
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "import.xref_layer_replaced"));
    let members = drawing.block(BlockId(1)).expect("block").entities.clone();
    assert!(!members.is_empty());
    assert!(members
        .iter()
        .all(|id| drawing.entity(*id).expect("member").layer == after_layer));
}

#[test]
fn reload_never_overwrites_a_non_xref_host_layer_in_either_mode() {
    for visretain in [true, false] {
        let (mut app, mut session) = application_with_document();
        session.set_visretain(visretain);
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
        let mut host_layer = LayerAttributes::default();
        host_layer.color = LayerColor {
            aci: Some(1),
            rgb: [255, 0, 0],
        };
        builder
            .set_layer_attributes(LayerId(5), host_layer)
            .unwrap();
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
        publish(&mut app, builder);
        let before = revision(&app);
        let error = reload(
            &mut app,
            &mut session,
            &["REF"],
            &[("base.dxf", referenced_walls_dxf(3, 0))],
            Some("/drawings/host.dxf"),
        )
        .expect_err("a non-xref host target layer refuses the reload");
        assert!(
            error.to_string().contains("xref.reload_layer_collision"),
            "visretain={visretain}: {error}"
        );
        assert_eq!(revision(&app), before, "refusal writes nothing");
        assert_eq!(undo_depth(&app), 0);
        let drawing = db_of(&app);
        let layer = drawing
            .layer_id_by_name("REF|WALLS")
            .expect("host layer kept");
        assert!(!drawing.layer_attributes(layer).xref_dependent);
        assert_eq!(drawing.layer_attributes(layer).color.rgb, [255, 0, 0]);
    }
}

#[test]
fn reload_reports_stale_xref_layers_and_never_drops_referenced_rows() {
    let (mut app, mut session) = application_with_document();
    session.set_visretain(false);
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    merge_layers(&mut builder);
    // Shared stale layer: the surviving model line 12 still references it.
    builder
        .insert_layer(Layer {
            id: LayerId(6),
            name: "REF|OLD".into(),
            visible: true,
        })
        .unwrap();
    let mut old = LayerAttributes::default();
    old.xref_dependent = true;
    old.color = LayerColor {
        aci: Some(4),
        rgb: [0, 255, 255],
    };
    builder.set_layer_attributes(LayerId(6), old).unwrap();
    // Unreferenced stale layer: safe to remove on reload.
    builder
        .insert_layer(Layer {
            id: LayerId(7),
            name: "REF|GONE".into(),
            visible: true,
        })
        .unwrap();
    let mut gone = LayerAttributes::default();
    gone.xref_dependent = true;
    builder.set_layer_attributes(LayerId(7), gone).unwrap();
    block(&mut builder, 1, "REF", &[10]);
    builder
        .insert_entity(line(10, 5, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(line(11, 5, SpaceId::Model, 2))
        .unwrap();
    builder
        .insert_entity(line(12, 6, SpaceId::Model, 3))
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
    publish(&mut app, builder);
    let old_layer = db_of(&app)
        .layer_id_by_name("REF|OLD")
        .expect("shared stale layer");
    let outcome = reload(
        &mut app,
        &mut session,
        &["REF"],
        &[("base.dxf", referenced_walls_dxf(3, 0))],
        Some("/drawings/host.dxf"),
    )
    .expect("reload succeeds");
    let drawing = db_of(&app);
    assert!(
        drawing.layer_id_by_name("REF|GONE").is_none(),
        "an unreferenced stale xref layer is removed"
    );
    let kept = drawing
        .layer_id_by_name("REF|OLD")
        .expect("a hosted stale layer is retained");
    assert_eq!(kept, old_layer, "the referenced row keeps its id");
    assert_eq!(drawing.layer_attributes(kept).color.rgb, [0, 255, 255]);
    assert_eq!(
        drawing.entity(EntityId(12)).expect("surviving line").layer,
        kept
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "xref.layer_stale_retained"
            && diagnostic.message.contains("REF|OLD")));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "xref.layer_stale_removed"
            && diagnostic.message.contains("REF|GONE")));
}

#[test]
fn visretain_zero_survives_save_reopen_and_reload_replaces_layers() {
    let (mut app, mut session) = layer_fixture(true, true);
    app.execute(
        &mut session,
        command(
            CommandId::SetVar,
            CommandPayload::LayerSettings(crate::LayerSettingsWrite::Visretain(false)),
        ),
    )
    .expect("SETVAR VISRETAIN 0");
    let saved_settings = session.persisted_file_settings();
    assert!(!saved_settings.visretain);
    let mut snapshot = snapshot_of(&app);
    snapshot
        .set_file_settings(&saved_settings)
        .expect("persist file settings in the snapshot");
    let reopened = DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    assert!(!reopened.file_settings().visretain);
    let mut reopened_session = SessionState::new(DocumentId(1), AppMode::Work);
    reopened_session.restore_file_settings(reopened.file_settings());
    assert!(
        !reopened_session.visretain(),
        "reopening restores VISRETAIN = 0"
    );
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .expect("document")
        .drawing = Arc::new(reopened);
    let before_layer = db_of(&app)
        .layer_id_by_name("REF|WALLS")
        .expect("host xref layer");
    let outcome = reload(
        &mut app,
        &mut reopened_session,
        &["REF"],
        &[("base.dxf", referenced_walls_dxf(3, 0))],
        Some("/drawings/host.dxf"),
    )
    .expect("reload after reopen");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "import.xref_layer_replaced"));
    let drawing = db_of(&app);
    let after_layer = drawing
        .layer_id_by_name("REF|WALLS")
        .expect("xref layer kept");
    assert_eq!(after_layer, before_layer);
    assert_eq!(drawing.layer_attributes(after_layer).color.rgb, [0, 255, 0]);
}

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
