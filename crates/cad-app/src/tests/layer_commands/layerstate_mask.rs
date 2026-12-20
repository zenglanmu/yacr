//! Mask-aware `LAYERSTATE RESTORE`: only checked restore-mask properties are
//! applied, unchecked properties keep their current values, missing saved rows
//! are skipped and reported, and the active layer follows the saved state only
//! when it still exists and stays visible.

use super::*;
use cad_db::{DrawingDatabaseBuilder, LayerColor, LayerLineWeight};

fn saved_walls() -> LayerAttributes {
    LayerAttributes {
        off: true,
        frozen: false,
        frozen_in_new_viewport: true,
        locked: true,
        xref_dependent: true,
        plottable: false,
        color: LayerColor {
            aci: Some(1),
            rgb: [255, 0, 0],
        },
        linetype: "Continuous".into(),
        lineweight: LayerLineWeight::Hundredths(35),
        opacity: 0.5,
        plot_style: Some("Style A".into()),
    }
}

fn live_walls() -> LayerAttributes {
    LayerAttributes {
        off: false,
        frozen: true,
        frozen_in_new_viewport: false,
        locked: false,
        xref_dependent: false,
        plottable: true,
        color: LayerColor {
            aci: Some(4),
            rgb: [0, 255, 0],
        },
        linetype: "DASHED".into(),
        lineweight: LayerLineWeight::ByLayer,
        opacity: 1.0,
        plot_style: None,
    }
}

fn base_layers(walls: LayerAttributes) -> Vec<(LayerId, &'static str, LayerAttributes)> {
    vec![
        (LayerId(0), "0", LayerAttributes::default()),
        (LayerId(3), "WALLS", walls),
        (LayerId(5), "DOORS", LayerAttributes::default()),
    ]
}

/// Replace the open drawing with a fresh database holding `layers`, keeping the
/// session (and its saved layer states) intact.
fn swap_drawing(app: &mut Application, layers: Vec<(LayerId, &'static str, LayerAttributes)>) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name, attributes) in layers {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: attributes.is_visible(),
            })
            .unwrap();
        builder.set_layer_attributes(id, attributes).unwrap();
    }
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(builder.finish().unwrap());
}

fn save_mask(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
    restore_mask: i32,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::LayerState,
        CommandPayload::LayerState(LayerStateCommand::SaveWithMetadata {
            name: name.into(),
            description: Some("mask test".into()),
            restore_mask: Some(restore_mask),
        }),
    )
}

fn restore(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::LayerState,
        CommandPayload::LayerState(LayerStateCommand::Restore(name.into())),
    )
}

fn restore_with_mask(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
    restore_mask: i32,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::LayerState,
        CommandPayload::LayerState(LayerStateCommand::RestoreWithMask {
            name: name.into(),
            restore_mask,
        }),
    )
}

#[test]
fn layerstate_restore_single_color_bit_keeps_every_unchecked_property() {
    let saved = saved_walls();
    let live = live_walls();
    let (mut app, mut session) = app_with(base_layers(saved.clone()), Vec::new());
    save_mask(&mut app, &mut session, "S", cad_db::LAYER_STATE_MASK_COLOR).expect("SAVE");
    swap_drawing(&mut app, base_layers(live.clone()));

    let outcome = restore(&mut app, &mut session, "S").expect("RESTORE");
    assert_eq!(diagnostic_codes(&outcome), vec!["layerstate.restored"]);
    assert!(outcome.diagnostics[0]
        .message
        .contains("restore mask 32 (stored)"));
    assert!(!outcome.diagnostics[0]
        .message
        .contains("current-viewport visibility bit ignored"));
    let after = layer_attributes(&app, LayerId(3));
    assert_eq!(
        after.color, saved.color,
        "only the checked color bit applied"
    );
    assert_eq!(after.off, live.off);
    assert_eq!(after.frozen, live.frozen);
    assert_eq!(after.frozen_in_new_viewport, live.frozen_in_new_viewport);
    assert_eq!(after.locked, live.locked);
    assert_eq!(after.plottable, live.plottable);
    assert_eq!(after.linetype, live.linetype);
    assert_eq!(after.lineweight, live.lineweight);
    assert_eq!(after.opacity, live.opacity);
    assert_eq!(after.plot_style, live.plot_style);
    assert_eq!(after.xref_dependent, live.xref_dependent);
    assert_eq!(outcome.diagnostics[0].code, "layerstate.restored");
}

#[test]
fn layerstate_restore_combination_mask_applies_exactly_the_checked_bits() {
    let saved = saved_walls();
    let live = live_walls();
    let mask = cad_db::LAYER_STATE_MASK_COLOR | cad_db::LAYER_STATE_MASK_LOCKED;
    let (mut app, mut session) = app_with(base_layers(saved.clone()), Vec::new());
    save_mask(&mut app, &mut session, "Combo", mask).expect("SAVE");
    swap_drawing(&mut app, base_layers(live.clone()));
    let before = state(&app);

    let outcome = restore(&mut app, &mut session, "Combo").expect("RESTORE");
    assert_eq!(diagnostic_codes(&outcome), vec!["layerstate.restored"]);
    let after = layer_attributes(&app, LayerId(3));
    assert_eq!(after.color, saved.color);
    assert_eq!(after.locked, saved.locked);
    assert_eq!(after.off, live.off, "On/Off is unchecked");
    assert_eq!(after.frozen, live.frozen, "Frozen is unchecked");
    assert_eq!(after.plottable, live.plottable, "Plot is unchecked");
    assert_eq!(after.linetype, live.linetype, "Linetype is unchecked");
    assert_eq!(after.lineweight, live.lineweight, "Lineweight is unchecked");
    assert_eq!(after.opacity, live.opacity, "Transparency is unchecked");
    assert_eq!(after.plot_style, live.plot_style, "Plot style is unchecked");
    assert_eq!(
        after.frozen_in_new_viewport, live.frozen_in_new_viewport,
        "New VP frozen is unchecked"
    );
    assert_eq!(undo_depth(&app), before.1 + 1);
}

#[test]
fn layerstate_restore_full_mask_applies_mapped_properties_but_not_xref() {
    let saved = saved_walls();
    let live = live_walls();
    let (mut app, mut session) = app_with(base_layers(saved.clone()), Vec::new());
    save_mask(
        &mut app,
        &mut session,
        "Full",
        cad_db::LAYER_STATE_RESTORE_MASK_ALL,
    )
    .expect("SAVE");
    swap_drawing(&mut app, base_layers(live.clone()));
    let before = state(&app);

    let outcome = restore(&mut app, &mut session, "Full").expect("RESTORE");
    assert_eq!(diagnostic_codes(&outcome), vec!["layerstate.restored"]);
    let message = &outcome.diagnostics[0].message;
    assert!(
        message.contains("current-viewport visibility bit ignored"),
        "{message}"
    );
    let after = layer_attributes(&app, LayerId(3));
    assert_eq!(after.off, saved.off);
    assert_eq!(after.frozen, saved.frozen);
    assert_eq!(after.frozen_in_new_viewport, saved.frozen_in_new_viewport);
    assert_eq!(after.locked, saved.locked);
    assert_eq!(after.plottable, saved.plottable);
    assert_eq!(after.color, saved.color);
    assert_eq!(after.linetype, saved.linetype);
    assert_eq!(after.lineweight, saved.lineweight);
    assert_eq!(after.opacity, saved.opacity);
    assert_eq!(after.plot_style, saved.plot_style);
    assert_eq!(
        after.xref_dependent, live.xref_dependent,
        "xref_dependent has no restore-mask bit and keeps the current value"
    );
    assert_eq!(
        undo_depth(&app),
        before.1 + 1,
        "all changed rows are one undo step"
    );
}

#[test]
fn layerstate_restore_zero_mask_changes_no_row_but_restores_visible_active_layer() {
    let (mut app, mut session) = app_with(base_layers(saved_walls()), Vec::new());
    session.active_layer = LayerId(0);
    save_mask(&mut app, &mut session, "Zero", 0).expect("SAVE");
    let mut visible_live = live_walls();
    visible_live.frozen = false;
    let live_layers = vec![
        (LayerId(0), "0", LayerAttributes::default()),
        (LayerId(3), "WALLS", visible_live),
        (LayerId(5), "DOORS", LayerAttributes::default()),
    ];
    swap_drawing(&mut app, live_layers);
    session.active_layer = LayerId(3);
    let before = state(&app);
    let before_attr = layer_attributes(&app, LayerId(3));

    let outcome = restore(&mut app, &mut session, "Zero").expect("RESTORE");
    assert_eq!(diagnostic_codes(&outcome), vec!["layerstate.restored"]);
    assert!(outcome.changes.is_none());
    assert!(outcome.diagnostics[0]
        .message
        .contains("0 layer row(s) changed"));
    assert_eq!(
        state(&app),
        before,
        "mask 0 writes no layer row or undo step"
    );
    assert_eq!(layer_attributes(&app, LayerId(3)), before_attr);
    assert_eq!(
        session.active_layer,
        LayerId(0),
        "the saved active layer is restored independently of the property mask"
    );
}

#[test]
fn layerstate_restore_ignores_unknown_mask_bits_and_keeps_them_stored() {
    let unknown = 0x4000_0000_i32;
    let mask = cad_db::LAYER_STATE_MASK_COLOR | unknown;
    let saved = saved_walls();
    let live = live_walls();
    let (mut app, mut session) = app_with(base_layers(saved.clone()), Vec::new());
    save_mask(&mut app, &mut session, "Unknown", mask).expect("SAVE");
    swap_drawing(&mut app, base_layers(live.clone()));
    let before = state(&app);

    let outcome = restore(&mut app, &mut session, "Unknown").expect("RESTORE");
    assert_eq!(diagnostic_codes(&outcome), vec!["layerstate.restored"]);
    let message = &outcome.diagnostics[0].message;
    assert!(
        message.contains("unknown mask bits 0x40000000 ignored"),
        "{message}"
    );
    assert!(message.contains("kept in the stored mask"), "{message}");
    let after = layer_attributes(&app, LayerId(3));
    assert_eq!(after.color, saved.color);
    assert_eq!(after.locked, live.locked, "unknown bits gate no property");
    assert_eq!(
        session
            .layer_states
            .resolve("Unknown")
            .expect("state")
            .restore_mask,
        mask,
        "the stored raw mask is kept verbatim"
    );
    assert_eq!(undo_depth(&app), before.1 + 1);
}

#[test]
fn layerstate_restore_with_mask_override_applies_it_and_saves_it_preserving_unknown_bits() {
    let unknown = 0x0000_0800_i32;
    let stored_mask = cad_db::LAYER_STATE_MASK_COLOR | unknown;
    let saved = saved_walls();
    let live = live_walls();
    let (mut app, mut session) = app_with(base_layers(saved.clone()), Vec::new());
    save_mask(&mut app, &mut session, "Override", stored_mask).expect("SAVE");
    swap_drawing(&mut app, base_layers(live.clone()));

    let outcome = restore_with_mask(
        &mut app,
        &mut session,
        "Override",
        cad_db::LAYER_STATE_MASK_LOCKED,
    )
    .expect("RESTORE MASK");
    assert_eq!(diagnostic_codes(&outcome), vec!["layerstate.restored"]);
    let message = &outcome.diagnostics[0].message;
    assert!(message.contains("supplied"), "{message}");
    assert!(
        message.contains("the supplied mask was saved on the state"),
        "{message}"
    );
    let after = layer_attributes(&app, LayerId(3));
    assert_eq!(
        after.locked, saved.locked,
        "the supplied locked bit applied"
    );
    assert_eq!(
        after.color, live.color,
        "the stored color bit was replaced by the supplied mask"
    );
    assert_eq!(
        session
            .layer_states
            .resolve("Override")
            .expect("state")
            .restore_mask,
        cad_db::LAYER_STATE_MASK_LOCKED | unknown,
        "the supplied mask is written back and the stored unknown bit survives"
    );

    // A later plain restore uses the mask that was written back.
    swap_drawing(&mut app, base_layers(live.clone()));
    let outcome = restore(&mut app, &mut session, "Override").expect("RESTORE");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("restore mask 2052 (stored)"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert!(outcome.diagnostics[0]
        .message
        .contains("unknown mask bits 0x800 ignored"));
    let after = layer_attributes(&app, LayerId(3));
    assert_eq!(after.locked, saved.locked);
    assert_eq!(
        after.color, live.color,
        "color stays unchecked for the saved mask"
    );
}

#[test]
fn layerstate_restore_skips_missing_rows_and_keeps_current_layer_when_saved_active_is_gone() {
    let (mut app, mut session) = app_with(base_layers(LayerAttributes::default()), Vec::new());
    session.active_layer = LayerId(3);
    save_mask(
        &mut app,
        &mut session,
        "Missing",
        cad_db::LAYER_STATE_RESTORE_MASK_ALL,
    )
    .expect("SAVE");

    // Layer 3 (the saved active layer) is gone; layer 5 exists and changed.
    let live_doors = LayerAttributes {
        locked: true,
        ..LayerAttributes::default()
    };
    swap_drawing(
        &mut app,
        vec![
            (LayerId(0), "0", LayerAttributes::default()),
            (LayerId(5), "DOORS", live_doors),
        ],
    );
    session.active_layer = LayerId(0);
    let outcome = restore(&mut app, &mut session, "Missing").expect("RESTORE");
    assert_eq!(diagnostic_codes(&outcome), vec!["layerstate.restored"]);
    let message = &outcome.diagnostics[0].message;
    assert!(
        message.contains("1 missing saved layer row(s) skipped"),
        "{message}"
    );
    assert!(message.contains("layer ids [3]"), "{message}");
    assert!(
        message.contains("saved active layer 3 is missing; current layer unchanged"),
        "{message}"
    );
    assert_eq!(
        session.active_layer,
        LayerId(0),
        "a deleted saved active layer never changes the current layer"
    );
    assert!(
        !layer_attributes(&app, LayerId(5)).locked,
        "the surviving layer row is still restored"
    );
}

#[test]
fn layerstate_restore_does_not_make_a_hidden_saved_active_layer_current() {
    let (mut app, mut session) = app_with(base_layers(LayerAttributes::default()), Vec::new());
    session.active_layer = LayerId(3);
    save_mask(
        &mut app,
        &mut session,
        "Active",
        cad_db::LAYER_STATE_MASK_LOCKED,
    )
    .expect("SAVE");

    // The saved active layer 3 is now off in the drawing; the mask does not
    // include On/Off, so the masked merge leaves it off.
    let live_walls = LayerAttributes {
        off: true,
        ..LayerAttributes::default()
    };
    swap_drawing(&mut app, base_layers(live_walls));
    session.active_layer = LayerId(0);
    let outcome = restore(&mut app, &mut session, "Active").expect("RESTORE");
    let message = &outcome.diagnostics[0].message;
    assert!(
        message.contains("saved active layer 3 would be off or frozen; current layer unchanged"),
        "{message}"
    );
    assert_eq!(session.active_layer, LayerId(0));
    assert!(layer_attributes(&app, LayerId(3)).off);

    // With the On/Off bit supplied, the saved On state applies and the now
    // visible saved active layer becomes current.
    let outcome = restore_with_mask(
        &mut app,
        &mut session,
        "Active",
        cad_db::LAYER_STATE_MASK_ON_OFF,
    )
    .expect("RESTORE MASK");
    let message = &outcome.diagnostics[0].message;
    assert!(message.contains("active layer 3"), "{message}");
    assert_eq!(session.active_layer, LayerId(3));
    assert!(!layer_attributes(&app, LayerId(3)).off);
}
