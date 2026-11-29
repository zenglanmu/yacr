#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn layerp_takes_no_payload() {
    // A payload is refused rather than silently ignored: LAYERP's only input is the
    // session's own layer-override history.
    let (mut app, mut session) = app_three_layers();
    set_visible(&mut app, &mut session, LayerId(3), false).expect("hide WALLS");
    let error = execute(
        &mut app,
        &mut session,
        CommandId::LayerPrevious,
        CommandPayload::Layer(LayerId(3), true),
    )
    .expect_err("a payload is refused");
    assert!(
        error
            .to_string()
            .contains("layers.previous.invalid_payload"),
        "{error}"
    );
    // The refusal changed nothing, including the history.
    assert_eq!(session.layer_overrides.get(LayerId(3)), Some(false));
    assert_eq!(session.layer_history_len(), 1);
}
#[test]
pub(crate) fn layerp_reports_a_consumed_identical_snapshot_as_a_named_noop() {
    let (mut app, mut session) = app_three_layers();
    select(&mut app, &mut session, 1);
    execute(
        &mut app,
        &mut session,
        CommandId::LayFrz,
        CommandPayload::None,
    )
    .expect("LAYFRZ");
    // Undo the table write without touching the LAYERP stack: the recorded
    // pre-change state now equals the current state.
    undo(&mut app, &mut session).expect("undo LAYFRZ");
    assert!(!attributes(&app, LayerId(3)).frozen);

    let before = (revision(&app), undo_depth(&app));
    let outcome = layerp(&mut app, &mut session).expect("LAYERP consumes the step");
    assert_eq!(
        digest_codes(&outcome),
        vec!["layers.previous.unchanged"],
        "nothing to change is a named no-op, not a fake restore"
    );
    assert_eq!(revision(&app), before.0);
    assert_eq!(undo_depth(&app), before.1);
    assert_eq!(session.layer_history_len(), 0, "the step is consumed");
}
#[test]
pub(crate) fn the_layer_previous_history_type_is_a_bounded_ring_buffer() {
    // Unit-level contract for the container itself: the cap rule and the eviction
    // order are the type's, so they hold for every push site.
    let mut history = LayerOverrideHistory::new();
    assert!(history.is_empty());
    assert_eq!(history.cap(), LAYER_OVERRIDE_HISTORY_CAP);
    assert_eq!(history.pop(), None);

    for index in 0..LAYER_OVERRIDE_HISTORY_CAP + 4 {
        let mut snapshot = LayerOverrideSet::new();
        snapshot.set(LayerId(index as u128), false);
        history.push(LayerPreviousState::new(snapshot));
    }
    assert_eq!(history.len(), LAYER_OVERRIDE_HISTORY_CAP);
    // Newest first on pop; the oldest four were dropped.
    let newest = history.pop().expect("a retained snapshot");
    assert_eq!(newest.overrides.get(LayerId(19)), Some(false));
    let mut remaining = 0;
    while let Some(snapshot) = history.pop() {
        assert!(
            snapshot.overrides.get(LayerId(0)).is_none(),
            "the oldest were evicted"
        );
        remaining += 1;
    }
    assert_eq!(remaining, LAYER_OVERRIDE_HISTORY_CAP - 1);
}
#[test]
pub(crate) fn layerp_restores_a_frozen_layer_in_one_undo_step() {
    let (mut app, mut session) = app_three_layers();
    select(&mut app, &mut session, 1);

    execute(
        &mut app,
        &mut session,
        CommandId::LayFrz,
        CommandPayload::None,
    )
    .expect("LAYFRZ freezes WALLS");
    assert!(attributes(&app, LayerId(3)).frozen, "LAYFRZ writes frozen");
    let frozenrevision = revision(&app);
    assert_eq!(undo_depth(&app), 1, "LAYFRZ is one undo step");
    assert_eq!(session.layer_history_len(), 1, "LAYFRZ is one LAYERP step");

    layerp(&mut app, &mut session).expect("LAYERP thaws it again");
    assert!(!attributes(&app, LayerId(3)).frozen);
    assert_eq!(
        undo_depth(&app),
        2,
        "the attribute restore is one undo step, not one per row"
    );
    assert!(
        revision(&app) > frozenrevision,
        "the restore bumped the revision"
    );

    undo(&mut app, &mut session).expect("undo the LAYERP");
    assert!(
        attributes(&app, LayerId(3)).frozen,
        "undo restores the pre-LAYERP frozen state"
    );
    redo(&mut app, &mut session).expect("redo the LAYERP");
    assert!(!attributes(&app, LayerId(3)).frozen);
}
#[test]
pub(crate) fn layerp_restores_a_locked_layer() {
    let (mut app, mut session) = app_three_layers();
    select(&mut app, &mut session, 1);

    execute(
        &mut app,
        &mut session,
        CommandId::LayLck,
        CommandPayload::None,
    )
    .expect("LAYLCK locks WALLS");
    assert!(attributes(&app, LayerId(3)).locked);

    layerp(&mut app, &mut session).expect("LAYERP unlocks it again");
    assert!(!attributes(&app, LayerId(3)).locked);
    assert_eq!(session.layer_history_len(), 0);
}
#[test]
pub(crate) fn layerp_round_trips_every_recorded_layer_property() {
    let (mut app, mut session) = app_three_layers();
    for (key, value) in [
        ("color", "aci:5"),
        ("lineweight", "50"),
        ("transparency", "40"),
        ("plottable", "false"),
        ("locked", "true"),
        ("off", "true"),
        ("frozen", "true"),
        ("linetype", "DASHED"),
    ] {
        let before = attributes(&app, LayerId(3));
        set_property(&mut app, &mut session, "WALLS", key, value)
            .unwrap_or_else(|error| panic!("{key} must write: {error:?}"));
        assert_ne!(
            attributes(&app, LayerId(3)),
            before,
            "the {key} write must really change the row"
        );
        assert_eq!(
            session.layer_history_len(),
            1,
            "one write is one LAYERP step"
        );
        layerp(&mut app, &mut session).expect("LAYERP");
        assert_eq!(
            attributes(&app, LayerId(3)),
            before,
            "LAYERP restores the pre-{key} attribute set"
        );
        assert_eq!(session.layer_history_len(), 0);
    }
}
#[test]
pub(crate) fn layerp_round_trips_the_typed_dash_layer_attribute_forms() {
    let (mut app, mut session) = app_three_layers();
    let names = || vec!["WALLS".to_string()];
    for op in [
        DashLayerOps::Off(names()),
        DashLayerOps::Freeze(names()),
        DashLayerOps::Lock(names()),
        DashLayerOps::Color {
            value: "aci:4".into(),
            layers: names(),
        },
        DashLayerOps::Linetype {
            name: "DASHED".into(),
            layers: names(),
        },
        DashLayerOps::Lineweight {
            value: "25".into(),
            layers: names(),
        },
        DashLayerOps::Plot {
            plottable: false,
            layers: names(),
        },
    ] {
        let before = attributes(&app, LayerId(3));
        dash(&mut app, &mut session, op).expect("-LAYER writes");
        assert_ne!(
            attributes(&app, LayerId(3)),
            before,
            "the -LAYER form must really change the row"
        );
        assert_eq!(session.layer_history_len(), 1);
        layerp(&mut app, &mut session).expect("LAYERP");
        assert_eq!(attributes(&app, LayerId(3)), before);
    }
}
#[test]
pub(crate) fn layerp_restores_the_pre_laythw_frozen_rows() {
    let (mut app, mut session) = app_three_layers();
    select(&mut app, &mut session, 1);
    execute(
        &mut app,
        &mut session,
        CommandId::LayFrz,
        CommandPayload::None,
    )
    .expect("LAYFRZ");
    assert!(attributes(&app, LayerId(3)).frozen);

    execute(
        &mut app,
        &mut session,
        CommandId::LayThw,
        CommandPayload::None,
    )
    .expect("LAYTHW");
    assert!(!attributes(&app, LayerId(3)).frozen);
    assert_eq!(session.layer_history_len(), 2, "LAYTHW is one LAYERP step");

    layerp(&mut app, &mut session).expect("LAYERP re-freezes the row");
    assert!(attributes(&app, LayerId(3)).frozen);
}
#[test]
pub(crate) fn layerp_restores_the_pre_layerstate_restore_attributes() {
    let (mut app, mut session) = app_three_layers();
    execute(
        &mut app,
        &mut session,
        CommandId::LayerState,
        CommandPayload::LayerState(crate::command_payload::LayerStateCommand::Save("S1".into())),
    )
    .expect("LAYERSTATE SAVE");
    set_property(&mut app, &mut session, "WALLS", "locked", "true").expect("lock WALLS");
    assert!(attributes(&app, LayerId(3)).locked);

    execute(
        &mut app,
        &mut session,
        CommandId::LayerState,
        CommandPayload::LayerState(crate::command_payload::LayerStateCommand::Restore(
            "S1".into(),
        )),
    )
    .expect("LAYERSTATE RESTORE");
    assert!(!attributes(&app, LayerId(3)).locked);
    assert_eq!(
        session.layer_history_len(),
        2,
        "the restore records one LAYERP step on top of the lock write"
    );

    layerp(&mut app, &mut session).expect("LAYERP");
    assert!(
        attributes(&app, LayerId(3)).locked,
        "LAYERP restores the pre-restore locked row"
    );
}
#[test]
pub(crate) fn layerp_refuses_a_snapshot_whose_layer_row_is_gone_without_writing() {
    let (mut app, mut session) = app_three_layers();
    // DIMS has no entity, so it can be deleted after the snapshot.
    set_property(&mut app, &mut session, "DIMS", "locked", "true").expect("lock DIMS");
    execute(
        &mut app,
        &mut session,
        CommandId::DeleteLayer,
        CommandPayload::DeleteLayer {
            layer: "DIMS".into(),
        },
    )
    .expect("delete the empty layer");

    let before = (revision(&app), undo_depth(&app));
    let error = layerp(&mut app, &mut session).expect_err("dangling layer");
    assert!(refusal(error).starts_with("layers.previous.dangling_layer:"));
    assert_eq!(revision(&app), before.0, "the refusal writes nothing");
    assert_eq!(
        undo_depth(&app),
        before.1,
        "the refusal records no undo step"
    );
    assert_eq!(
        session.layer_history_len(),
        1,
        "the refused snapshot stays on the stack"
    );
}
