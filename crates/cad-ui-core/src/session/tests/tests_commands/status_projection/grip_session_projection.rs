//! The additive `cad_status.gripSession` projection.
//!
//! The host owns the live grip session (a clicked handle and its mode); the
//! status carries the readable facts only while one is open, and the capability
//! list (`availableModes`) beside the active mode. These contracts pin that the
//! block is the host's own answer — never a chrome-side guess — and that the wire
//! shape omits it when no handle is hot.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_app::grips::GripMode;

/// The demo document's first model-space LINE, selected, with the pixel of its
/// start handle.
fn select_first_line(session: &CadSession) -> [f64; 2] {
    session
        .core
        .controller
        .borrow_mut()
        .fit()
        .expect("the demo document fits");
    let document = session.core.controller.borrow().document_id;
    let reference = {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("the demo document is open");
        let entity = drawing
            .entities()
            .find(|entity| entity.space == cad_domain::SpaceId::Model)
            .expect("the demo document has a model-space fixture");
        SelectionRef {
            document,
            entity: entity.id,
            instance: InstancePath::default(),
            sub_element: None,
        }
    };
    session
        .core
        .controller
        .borrow_mut()
        .set_selection(vec![reference])
        .expect("the selection");
    screen_of(
        session,
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    )
}

#[test]
pub(crate) fn an_idle_session_omits_the_block_and_a_click_projects_it() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let grip_pixel = select_first_line(&session);

    // Idle: no hot handle, so no block at all — never a fabricated `stretch`.
    let idle = session.snapshot(None, None, 0);
    assert_eq!(idle.grip_session, None);
    let idle_wire = serde_json::to_value(&idle).expect("the idle status serializes");
    assert!(
        idle_wire.get("gripSession").is_none(),
        "an absent block is omitted, never serialized as null: {idle_wire}"
    );

    // A press and release **in place** is the click: the handle becomes hot and
    // the status reports the real session.
    session
        .handle_input(&pointer_at(InputKind::PointerDown, 1, grip_pixel, None))
        .expect("the press on the handle is admitted");
    session
        .handle_input(&pointer_at(InputKind::PointerUp, 1, grip_pixel, None))
        .expect("the release is admitted");
    assert!(
        session.core.grip_session_active(),
        "a click on a handle opens the hot session"
    );

    let hot = session.snapshot(None, None, 0);
    let block = hot
        .grip_session
        .as_ref()
        .expect("the block is present while hot");
    assert_eq!(block.mode, "stretch", "a fresh session starts in Stretch");
    assert_eq!(
        block.available_modes,
        vec![
            "stretch".to_string(),
            "move".to_string(),
            "rotate".to_string(),
            "scale".to_string(),
            "mirror".to_string(),
        ],
        "all five wired modes are advertised, in cycle order"
    );
    assert!(!block.copy);
    assert_eq!(block.base, None, "no picked base point yet");
    assert!(!block.base_picking, "no base-point pick is armed yet");
    assert_eq!(block.hot_count, 1);
    let wire = serde_json::to_value(&hot).expect("the hot status serializes");
    let wire_block = &wire["gripSession"];
    assert_eq!(wire_block["mode"], "stretch");
    assert_eq!(wire_block["copy"], false);
    assert!(wire_block["base"].is_null(), "{wire_block}");
    assert_eq!(wire_block["basePicking"], false, "{wire_block}");
    assert_eq!(wire_block["hotCount"], 1);
    assert_eq!(
        wire_block["availableModes"],
        serde_json::json!(["stretch", "move", "rotate", "scale", "mirror"]),
        "the camelCase capability list must reach the wire: {wire_block}"
    );
}

#[test]
pub(crate) fn the_copy_and_base_options_reach_the_projection() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // The options need a hot session: no session is an explicit refusal, never
    // an invisible success.
    assert!(session.command("GRIPCOPY").is_err());
    assert!(session.command("GRIPBASE").is_err());

    let grip_pixel = select_first_line(&session);
    session
        .handle_input(&pointer_at(InputKind::PointerDown, 1, grip_pixel, None))
        .expect("the press on the handle is admitted");
    session
        .handle_input(&pointer_at(InputKind::PointerUp, 1, grip_pixel, None))
        .expect("the release is admitted");
    let revision_before = session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("a drawing is open")
        .revision();
    {
        let mut controller = session.core.controller.borrow_mut();
        controller.set_snap_enabled(false);
        controller.set_snap_grid_enabled(false);
        controller.set_ortho_enabled(false);
    }

    // Copy: the real selector toggles the session option and writes nothing.
    session
        .command("GRIPCOPY")
        .expect("GRIPCOPY is admitted while a grip is hot");
    let copying = session.snapshot(None, None, 0);
    let block = copying.grip_session.expect("still hot");
    assert!(block.copy, "Copy is on in the projection");
    assert_eq!(block.mode, "stretch", "Copy is not a mode");
    assert_eq!(
        session
            .core
            .controller
            .borrow()
            .drawing()
            .expect("a drawing is open")
            .revision(),
        revision_before,
        "GRIPCOPY writes nothing"
    );
    session
        .command("GRIPCOPY")
        .expect("a second GRIPCOPY turns it off");
    assert!(
        !session
            .snapshot(None, None, 0)
            .grip_session
            .expect("hot")
            .copy
    );

    // Base point: arm a pick, click a drawing point, then restore the grip.
    session
        .command("GRIPBASE")
        .expect("GRIPBASE arms the base-point pick");
    let armed = session.snapshot(None, None, 0);
    let block = armed.grip_session.expect("still hot");
    assert!(block.base_picking, "the pending pick is projected");
    assert_eq!(block.base, None, "no point has been picked yet");

    let pick_world = Point3 {
        x: 40.0,
        y: 20.0,
        z: 0.0,
    };
    let pick_pixel = screen_of(&session, pick_world);
    // `pointer_at` delivers the pixel as `f32`; resolve the same delivered pixel
    // so the expected point is not a precision mismatch.
    let delivered = [
        f64::from(pick_pixel[0] as f32),
        f64::from(pick_pixel[1] as f32),
    ];
    let expected = {
        let c = session.core.controller.borrow();
        let viewport = &c.application.workspace.viewports[&c.viewport_id];
        viewport
            .screen_to_world(delivered, viewport.logical_size)
            .expect("the pick resolves onto the work plane")
    };
    session
        .handle_input(&pointer_at(InputKind::PointerDown, 1, pick_pixel, None))
        .expect("the pick press is admitted");
    session
        .handle_input(&pointer_at(InputKind::PointerUp, 1, pick_pixel, None))
        .expect("the pick release is admitted");
    let picked = session.snapshot(None, None, 0);
    let block = picked.grip_session.expect("still hot");
    assert!(!block.base_picking, "the pick ends the pending state");
    let base = block.base.expect("the picked base point is projected");
    assert!(
        (base[0] - expected.x).abs() < 1e-9
            && (base[1] - expected.y).abs() < 1e-6
            && base[2] == 0.0,
        "the projected base is the clicked work-plane point: {base:?}"
    );
    assert_eq!(
        session
            .core
            .controller
            .borrow()
            .drawing()
            .expect("a drawing is open")
            .revision(),
        revision_before,
        "a base-point pick writes nothing"
    );

    session
        .command("GRIPBASE")
        .expect("GRIPBASE restores the selected grip when a point is picked");
    let restored = session.snapshot(None, None, 0);
    let block = restored.grip_session.as_ref().expect("still hot");
    assert_eq!(block.base, None, "restored to the selected grip");
    assert!(!block.base_picking);
    let wire = serde_json::to_value(&restored).expect("serializes");
    assert!(wire["gripSession"]["base"].is_null(), "{wire}");
    assert_eq!(wire["gripSession"]["copy"], false, "{wire}");
}

#[test]
pub(crate) fn the_cycle_and_the_first_escape_reach_the_projection() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let grip_pixel = select_first_line(&session);
    session
        .handle_input(&pointer_at(InputKind::PointerDown, 1, grip_pixel, None))
        .expect("the press is admitted");
    session
        .handle_input(&pointer_at(InputKind::PointerUp, 1, grip_pixel, None))
        .expect("the release is admitted");

    // `Space`/`Enter` are the `Confirm` request: the mode advances and the
    // document does not change.
    let revision_before = session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("a drawing is open")
        .revision();
    let mut moved = None;
    for expected in [
        GripMode::Move,
        GripMode::Rotate,
        GripMode::Scale,
        GripMode::Mirror,
        GripMode::Stretch,
    ] {
        session.command("CONFIRM").expect("CONFIRM is admitted");
        let snapshot = session.snapshot(None, None, 0);
        let block = snapshot.grip_session.clone().expect("still hot");
        assert_eq!(
            block.mode,
            expected.token(),
            "the cycle reaches {expected:?}"
        );
        assert_eq!(
            block.available_modes,
            vec![
                "stretch".to_string(),
                "move".to_string(),
                "rotate".to_string(),
                "scale".to_string(),
                "mirror".to_string(),
            ],
            "every wired mode stays advertised across the cycle"
        );
        moved = Some(snapshot);
    }
    let moved = moved.expect("the cycle produced snapshots");
    assert_eq!(
        session
            .core
            .controller
            .borrow()
            .drawing()
            .expect("a drawing is open")
            .revision(),
        revision_before,
        "cycling a mode writes nothing"
    );

    // The first `Esc` ends the session: the block disappears and the selection
    // (the grips' source) stays.
    session.command("CANCEL").expect("CANCEL is admitted");
    let after = session.snapshot(None, None, 0);
    assert_eq!(
        after.grip_session, None,
        "the first Esc ends the session, so the block is absent again"
    );
    assert_eq!(
        after.selection.rows.len(),
        moved.selection.rows.len(),
        "the first Esc does not clear the selection"
    );
}

#[test]
pub(crate) fn a_shift_click_adds_a_second_hot_handle_and_projects_the_real_count() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let grip_pixel = select_first_line(&session);

    // A plain click opens the single-hot session at the (0, 0) handle.
    session
        .handle_input(&pointer_at(InputKind::PointerDown, 1, grip_pixel, None))
        .expect("the press is admitted");
    session
        .handle_input(&pointer_at(InputKind::PointerUp, 1, grip_pixel, None))
        .expect("the release is admitted");
    assert_eq!(
        session
            .snapshot(None, None, 0)
            .grip_session
            .expect("hot")
            .hot_count,
        1,
        "one click makes one handle hot"
    );

    // Pick another handle of the same selected entity and Shift+click it.
    let second_world = {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("the demo document");
        let entity = drawing
            .entities()
            .find(|entity| entity.space == cad_domain::SpaceId::Model)
            .expect("a model-space fixture");
        cad_app::grips::grips_for_entity(entity)
            .into_iter()
            .find(|grip| {
                (grip.position.x - 0.0).abs() > 1e-12 || (grip.position.y - 0.0).abs() > 1e-12
            })
            .expect("the first fixture entity exposes a second handle")
            .position
    };
    let second_pixel = screen_of(&session, second_world);
    let mut shift_down = pointer_at(InputKind::PointerDown, 2, second_pixel, None);
    shift_down.shift = Some(true);
    session
        .handle_input(&shift_down)
        .expect("the Shift press on the grip is admitted");
    let mut shift_up = pointer_at(InputKind::PointerUp, 2, second_pixel, None);
    shift_up.shift = Some(true);
    session
        .handle_input(&shift_up)
        .expect("the Shift release on the grip is admitted");

    let snapshot = session.snapshot(None, None, 0);
    let block = snapshot
        .grip_session
        .as_ref()
        .expect("the session is still open after adding a hot handle");
    assert_eq!(block.hot_count, 2, "Shift+click adds a second hot handle");
    assert_eq!(block.mode, "stretch", "the mode survives the toggle");
    let wire = serde_json::to_value(&snapshot).expect("the status serializes");
    assert_eq!(
        wire["gripSession"]["hotCount"], 2,
        "the real hot count reaches the wire: {wire}"
    );

    // A second Shift+click on the same handle removes it again.
    let mut remove_down = pointer_at(InputKind::PointerDown, 3, second_pixel, None);
    remove_down.shift = Some(true);
    session
        .handle_input(&remove_down)
        .expect("the second Shift press is admitted");
    let mut remove_up = pointer_at(InputKind::PointerUp, 3, second_pixel, None);
    remove_up.shift = Some(true);
    session
        .handle_input(&remove_up)
        .expect("the second Shift release is admitted");
    let after = session.snapshot(None, None, 0);
    assert_eq!(
        after.grip_session.expect("still hot").hot_count,
        1,
        "Shift+click on an already hot handle removes it"
    );
}
