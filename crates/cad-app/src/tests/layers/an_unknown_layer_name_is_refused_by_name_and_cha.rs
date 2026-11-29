#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn an_unknown_layer_name_is_refused_by_name_and_changes_nothing() {
    let (mut app, mut session) = app_with_entity_on_walls();
    let before = revision(&app);
    let rows = layer_names(&app);

    for payload in [
        CommandPayload::RenameLayer {
            layer: "ROOF".into(),
            name: "TOP".into(),
        },
        CommandPayload::DeleteLayer {
            layer: "ROOF".into(),
        },
    ] {
        let id = match &payload {
            CommandPayload::RenameLayer { .. } => CommandId::RenameLayer,
            _ => CommandId::DeleteLayer,
        };
        let error = execute(&mut app, &mut session, id, payload)
            .expect_err("ROOF does not exist in this drawing");
        let text = error.to_string();
        assert!(text.contains("layer.unknown"), "{text}");
        assert!(text.contains("ROOF"), "the refusal names the layer: {text}");
    }

    assert_eq!(revision(&app), before);
    assert_eq!(layer_names(&app), rows);
}

// ---------------------------------------------------------------------------
// Active (current) layer eligibility
// ---------------------------------------------------------------------------
/// Every eligibility refusal is: a stable code, a sentence naming the layer and an
/// English remedy — and **no** state change at all (no session write, no revision
/// bump, no history entry).
pub(crate) fn assert_not_made_current(
    app: &mut Application,
    session: &mut SessionState,
    code: &str,
    remedy: &str,
) {
    let before = revision(app);
    let error = execute(
        app,
        session,
        CommandId::SetActiveLayer,
        CommandPayload::ActiveLayer(LayerId(3)),
    )
    .expect_err("this layer cannot be the current layer");
    let text = error.to_string();
    assert!(text.contains(code), "stable code missing: {text}");
    assert!(
        text.contains("WALLS"),
        "the refusal names the layer: {text}"
    );
    assert!(
        text.contains(remedy),
        "the refusal says how to proceed: {text}"
    );
    assert_eq!(
        session.active_layer,
        LayerId(0),
        "the active layer is unchanged"
    );
    assert_eq!(revision(app), before, "a refusal is not a database write");
    assert!(
        !app.can_undo(&DocumentId(1)),
        "a refusal records no history entry"
    );
}
#[test]
pub(crate) fn making_a_locked_layer_current_is_refused() {
    let (mut app, mut session) = app_with_walls_attributes(LayerAttributes {
        locked: true,
        ..LayerAttributes::default()
    });
    assert_not_made_current(
        &mut app,
        &mut session,
        "layer.current_locked",
        "unlock it before making it the current layer",
    );
}
#[test]
pub(crate) fn making_a_frozen_layer_current_is_refused() {
    let (mut app, mut session) = app_with_walls_attributes(LayerAttributes {
        frozen: true,
        ..LayerAttributes::default()
    });
    assert_not_made_current(
        &mut app,
        &mut session,
        "layer.current_frozen",
        "thaw it before making it the current layer",
    );
}
#[test]
pub(crate) fn making_an_off_layer_current_is_refused() {
    // Decision (this build's rule, deliberately not AutoCAD's): an off layer is
    // **invisible** here (`Layer::visible == !(off || frozen)`) and the shared
    // create funnel does not look at visibility, so an off current layer would
    // accept geometry the user can neither see nor pick. AutoCAD lets an off layer
    // be current (it does not turn it on either); copying that would silently
    // hide what the user just drew, so the off case is refused instead.
    let (mut app, mut session) = app_with_walls_attributes(LayerAttributes {
        off: true,
        ..LayerAttributes::default()
    });
    assert_not_made_current(
        &mut app,
        &mut session,
        "layer.current_off",
        "turn it on before making it the current layer",
    );
    assert!(
        !drawing(&app).layer(LayerId(3)).unwrap().visible,
        "the fixture really models an invisible off layer"
    );
}
#[test]
pub(crate) fn the_first_stored_flag_wins_when_a_layer_carries_several() {
    // locked → frozen → off: one deterministic precedence, so the reported reason
    // never depends on attribute iteration order.
    let (mut app, mut session) = app_with_walls_attributes(LayerAttributes {
        locked: true,
        frozen: true,
        off: true,
        ..LayerAttributes::default()
    });
    assert_not_made_current(
        &mut app,
        &mut session,
        "layer.current_locked",
        "unlock it before making it the current layer",
    );
}
#[test]
pub(crate) fn an_on_thawed_unlocked_layer_still_becomes_current_with_no_database_write() {
    let (mut app, mut session) = app_with_walls_and_doors(LayerAttributes::default());
    let before = revision(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SetActiveLayer,
        CommandPayload::ActiveLayer(LayerId(5)),
    )
    .expect("DOORS is on, thawed and unlocked");

    assert_eq!(session.active_layer, LayerId(5));
    assert_eq!(revision(&app), before, "session state only, no DB write");
    assert!(
        !app.can_undo(&DocumentId(1)),
        "session state only, no history entry"
    );
    assert_eq!(outcome.diagnostics[0].code, "drawing.active_layer");
    assert!(outcome.changes.is_none(), "no ChangeSet is published");
}
#[test]
pub(crate) fn a_refused_current_layer_leaves_the_previous_layer_fully_usable() {
    let (mut app, mut session) = app_with_walls_attributes(LayerAttributes {
        locked: true,
        ..LayerAttributes::default()
    });
    let before = revision(&app);
    let count = drawing(&app).entity_count();

    execute(
        &mut app,
        &mut session,
        CommandId::SetActiveLayer,
        CommandPayload::ActiveLayer(LayerId(3)),
    )
    .expect_err("WALLS is locked");
    assert_eq!(session.active_layer, LayerId(0));

    // The refused transition has no collateral effect: drawing on the layer that
    // is still current works normally (one entity, one revision bump, one undo
    // step) and the locked layer is untouched.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CreateLine,
        CommandPayload::Points(vec![point(0.0, 20.0), point(10.0, 20.0)]),
    )
    .expect("layer 0 is still the current layer and is writable");

    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(drawing(&app).entity_count(), count + 1);
    let db = drawing(&app);
    let created = db
        .model_space()
        .iter()
        .max_by_key(|entity| entity.draw_order)
        .cloned()
        .expect("the new line");
    assert_eq!(
        created.layer,
        LayerId(0),
        "it landed on the unchanged layer"
    );
    assert_eq!(outcome.objects, vec![ObjectId(created.id.0)]);
    assert!(app.can_undo(&DocumentId(1)), "one undo step was recorded");
    assert_eq!(
        drawing(&app)
            .entity(EntityId(1))
            .expect("the WALLS line")
            .layer,
        LayerId(3),
        "the locked layer's entity is untouched"
    );
}
#[test]
pub(crate) fn a_layer_can_still_be_locked_or_frozen_while_it_is_not_current() {
    // The panel's chip toggles stay available: only *becoming current* is refused,
    // so the layer-table write that freezes/locks a non-current layer still works.
    let (mut app, mut session) = app_with_walls_attributes(LayerAttributes::default());
    let before = revision(&app);

    for (key, value) in [("locked", "true"), ("frozen", "true")] {
        execute(
            &mut app,
            &mut session,
            CommandId::SetLayerProperty,
            CommandPayload::SetLayerProperty {
                layer: "WALLS".into(),
                key: key.into(),
                value: value.into(),
            },
        )
        .unwrap_or_else(|error| {
            panic!("'{key}' must stay writable on a non-current layer: {error}")
        });
    }

    let attributes = drawing(&app).layer_attributes(LayerId(3));
    assert!(attributes.locked && attributes.frozen);
    assert!(
        !drawing(&app).layer(LayerId(3)).unwrap().visible,
        "the frozen layer is hidden through the existing visibility path"
    );
    assert_eq!(
        session.active_layer,
        LayerId(0),
        "a layer-table write never moves the current layer"
    );
    assert!(revision(&app).0 > before.0, "the writes are real changes");
    assert_eq!(
        undo_depth(&app),
        2,
        "each SetLayerProperty write records one undo step"
    );
}

// ---------------------------------------------------------------------------
// Command layer
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn the_layer_table_commands_are_work_only() {
    for id in [
        CommandId::CreateLayer,
        CommandId::RenameLayer,
        CommandId::DeleteLayer,
    ] {
        assert!(id.requires_work_mode(), "{id:?} must be Work-only");
    }

    let (mut app, mut session) = app_with_entity_on_walls();
    session.switch_mode(AppMode::Viewer).expect("switch mode");
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::CreateLayer,
        CommandPayload::CreateLayer("DOORS".into()),
    )
    .expect_err("Viewer mode refuses a database write");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(revision(&app), before);
}
