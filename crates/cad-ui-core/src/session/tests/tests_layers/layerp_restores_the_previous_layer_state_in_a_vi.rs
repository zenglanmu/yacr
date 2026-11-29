#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn layerp_restores_the_previous_layer_state_in_a_viewer_session() {
    // `LAYERP` reads/writes session view state only, so a **Viewer** session must
    // be able to run it through the real selector funnel.
    let session = fresh_session();
    session
        .core
        .controller
        .borrow_mut()
        .set_mode(cad_app::AppMode::Viewer)
        .expect("switch to Viewer");

    // An empty history is a no-op, not an error, and changes nothing.
    let before = session.layers().expect("layers");
    session
        .command("LAYERP")
        .expect("LAYERP is admitted in Viewer");
    assert_eq!(session.layers().expect("layers"), before);

    // Two real overrides, then LAYERP steps back to the state before the **last**
    // change (layer 0's hide is undone; WALLS stays hidden) — not clear everything.
    session
        .set_layer_visibility("WALLS", false)
        .expect("WALLS exists");
    session
        .set_layer_visibility("0", false)
        .expect("layer 0 exists");
    let layers = session.layers().expect("layers");
    assert_eq!(layers.overridden, 2);

    session.command("LAYERP").expect("LAYERP in Viewer");
    let layers = session.layers().expect("layers");
    assert!(
        !row(&layers, "WALLS").visible,
        "the previous state still had WALLS hidden"
    );
    assert!(row(&layers, "0").visible, "layer 0's hide was undone");
    assert_eq!(
        layers.overridden, 1,
        "one step back, not a clear-all restore"
    );

    // ...and one more step back reaches the original, fully restored state.
    session.command("layerp").expect("case-insensitive");
    let layers = session.layers().expect("layers");
    assert_eq!(layers.overridden, 0);
    assert!(layers.layers.iter().all(|row| row.visible));

    // Exhausted history: another LAYERP is a no-op (no ping-pong) and the layers
    // are unchanged.
    session
        .command("LAYERP")
        .expect("an empty history is not an error");
    assert_eq!(session.layers().expect("layers"), layers);
}
#[test]
pub(crate) fn layerp_and_restore_layers_are_different_commands() {
    // `RESTORELAYERS`/`LAYUNISO`/`LAYON` clear every override; `LAYERP` steps back
    // one recorded state. Both must work through the selector funnel, and they must
    // not be the same name.
    assert_eq!(normalize_command("LAYERP"), Some(CommandId::LayerPrevious));
    assert_eq!(
        normalize_command("LAYUNISO"),
        Some(CommandId::RestoreLayers)
    );

    let session = fresh_session();
    session
        .set_layer_visibility("WALLS", false)
        .expect("WALLS exists");
    session
        .set_layer_visibility("0", false)
        .expect("layer 0 exists");

    // RESTORELAYERS clears both overrides (and records one LAYERP step).
    session.command("LAYUNISO").expect("LAYUNISO clears");
    assert_eq!(session.layers().expect("layers").overridden, 0);

    // LAYERP brings the cleared pair *back*: that is the previous state. The typed
    // panel entrance and the selector reach the same command.
    session.layer_previous().expect("LAYERP restores");
    assert_eq!(
        session.layers().expect("layers").overridden,
        2,
        "LAYERP is not an alias of the clear-all restore"
    );
}

// ---------------------------------------------------------------------------
// Layer table structural writes: create / rename / delete
// ---------------------------------------------------------------------------
pub(crate) fn revision(session: &CadSession) -> cad_domain::Revision {
    session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("the demo drawing")
        .revision()
}
pub(crate) fn can_undo(session: &CadSession) -> bool {
    let controller = session.core.controller.borrow();
    controller.application.can_undo(&controller.document_id)
}
pub(crate) fn undo_depth(session: &CadSession) -> usize {
    let controller = session.core.controller.borrow();
    controller
        .application
        .history
        .get(&controller.document_id)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
#[test]
pub(crate) fn create_layer_adds_a_row_in_one_revision_bump_and_one_undo_entry() {
    let session = fresh_session();
    let before_rows = session.layers().expect("layers").layers.len();
    let before_revision = revision(&session);

    session.create_layer("DOORS").expect("a fresh legal name");

    let layers = session.layers().expect("layers");
    assert_eq!(layers.layers.len(), before_rows + 1);
    let doors = row(&layers, "DOORS");
    assert!(doors.visible, "a new layer is stored visible");
    assert!(doors.database_visible);
    assert!(!doors.overridden, "a create adds no temporary override");
    // A real database write: exactly one revision bump and exactly one undo
    // step (the layer row is recorded as a layer patch).
    assert_eq!(
        revision(&session),
        cad_domain::Revision(before_revision.0 + 1)
    );
    assert_eq!(undo_depth(&session), 1, "a layer create is one undo step");

    // UNDO removes the row again in exactly one revision; REDO restores it.
    session
        .command("UNDO")
        .expect("the recorded layer patch applies");
    let layers = session.layers().expect("layers");
    assert_eq!(layers.layers.len(), before_rows);
    assert!(layers.layers.iter().all(|row| row.name != "DOORS"));
    assert_eq!(
        revision(&session),
        cad_domain::Revision(before_revision.0 + 2)
    );
    assert!(!can_undo(&session));

    session.command("REDO").expect("the redo side applies");
    let layers = session.layers().expect("layers");
    assert_eq!(layers.layers.len(), before_rows + 1);
    row(&layers, "DOORS");
    assert_eq!(
        revision(&session),
        cad_domain::Revision(before_revision.0 + 3)
    );
}
#[test]
pub(crate) fn create_layer_refuses_a_duplicate_and_an_illegal_name() {
    let session = fresh_session();
    let before = session.layers().expect("layers");
    let before_revision = revision(&session);

    let error = session
        .create_layer("walls")
        .expect_err("WALLS exists; names are case-insensitive");
    assert!(error.contains("layer.duplicate_name"), "{error}");

    let error = session
        .create_layer("A*B")
        .expect_err("'*' is not legal in a layer name");
    assert!(error.contains("layer.name_illegal_char"), "{error}");

    assert_eq!(
        session.layers().expect("layers"),
        before,
        "a refused create changes no row"
    );
    assert_eq!(revision(&session), before_revision);
}
#[test]
pub(crate) fn rename_layer_resolves_under_the_new_name_and_not_the_old_one() {
    let session = fresh_session();

    session
        .rename_layer("WALLS", "PARTITIONS")
        .expect("WALLS exists and PARTITIONS is free");

    let layers = session.layers().expect("layers");
    row(&layers, "PARTITIONS");
    assert!(
        layers.layers.iter().all(|row| row.name != "WALLS"),
        "the old name is gone from the table"
    );

    // The old name no longer resolves; the new one resolves case-insensitively.
    let error = session
        .set_layer_visibility("WALLS", false)
        .expect_err("WALLS no longer exists");
    assert!(error.contains("layer.unknown"), "{error}");
    session
        .set_layer_visibility("partitions", false)
        .expect("the new name resolves");
    assert!(!row(&session.layers().expect("layers"), "PARTITIONS").visible);
}
#[test]
pub(crate) fn delete_layer_in_use_is_refused_without_changing_the_projection() {
    let session = fresh_session();
    let before = session.layers().expect("layers");
    let before_revision = revision(&session);

    // The demo drawing's WALLS layer carries the room-outline entities.
    let error = session
        .delete_layer("WALLS")
        .expect_err("WALLS is referenced by entities");
    let text = error;
    assert!(text.contains("layer.in_use"), "{text}");
    assert!(text.contains('4'), "the refusal names the count: {text}");

    assert_eq!(session.layers().expect("layers"), before);
    assert_eq!(revision(&session), before_revision);
}
#[test]
pub(crate) fn deleting_the_active_layer_makes_zero_current_again() {
    let session = fresh_session();
    session.create_layer("DOORS").expect("a fresh legal name");
    session
        .set_active_layer("DOORS")
        .expect("the new layer can be made current");
    assert_eq!(
        session.layers().expect("layers").active.as_deref(),
        Some("DOORS")
    );

    session
        .delete_layer("DOORS")
        .expect("nothing references DOORS");

    let layers = session.layers().expect("layers");
    assert_eq!(
        layers.active.as_deref(),
        Some("0"),
        "the session never keeps a dangling active layer"
    );
    assert!(row(&layers, "0").current);
    assert!(layers.layers.iter().all(|row| row.name != "DOORS"));
}
#[test]
pub(crate) fn delete_of_the_default_layer_is_refused() {
    let session = fresh_session();
    let before = session.layers().expect("layers");

    let error = session
        .delete_layer("0")
        .expect_err("layer 0 is the default layer");
    assert!(error.contains("layer.default_undeletable"), "{error}");
    assert_eq!(session.layers().expect("layers"), before);
}
#[test]
pub(crate) fn the_structural_layer_writes_apply_through_the_same_queue() {
    let session = fresh_session();
    let rows_before = session.layers().expect("layers").layers.len();
    let mut queue = std::collections::VecDeque::from([
        CadLayerWrite::Create {
            name: "DOORS".into(),
        },
        CadLayerWrite::Rename {
            layer: "DOORS".into(),
            name: "WINDOWS".into(),
        },
        // The attribute write rides the **same** queue: no second channel.
        CadLayerWrite::SetProperty {
            layer: "WINDOWS".into(),
            key: "color".into(),
            value: "aci:1".into(),
        },
        CadLayerWrite::Delete {
            layer: "WINDOWS".into(),
        },
    ]);

    let refusals = drain_layer_writes(&mut queue, |write| write.apply(&session));
    assert!(refusals.is_empty(), "{refusals:?}");

    let layers = session.layers().expect("layers");
    assert_eq!(layers.layers.len(), rows_before, "created then deleted");
    assert!(layers.layers.iter().all(|row| row.name != "WINDOWS"));
    assert!(layers.layers.iter().all(|row| row.name != "DOORS"));
}
#[test]
pub(crate) fn the_structural_layer_writes_are_refused_without_a_document() {
    let session = fresh_session();
    let document = session.core.controller.borrow().document_id;
    session
        .core
        .controller
        .borrow_mut()
        .application
        .workspace
        .documents
        .remove(&document);

    for error in [
        session.create_layer("DOORS").unwrap_err(),
        session.rename_layer("WALLS", "PARTITIONS").unwrap_err(),
        session.delete_layer("WALLS").unwrap_err(),
        session
            .set_layer_property("WALLS", "locked", "true")
            .unwrap_err(),
    ] {
        assert!(
            error.contains("layer.no_document"),
            "an accepted write without a drawing would be a fake success: {error}"
        );
    }
}
