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
        vec!["stretch".to_string(), "move".to_string()],
        "only the wired modes are advertised, in cycle order"
    );
    assert!(!block.copy);
    assert_eq!(block.base, None, "no picked base point yet");
    assert_eq!(block.hot_count, 1);
    let wire = serde_json::to_value(&hot).expect("the hot status serializes");
    let wire_block = &wire["gripSession"];
    assert_eq!(wire_block["mode"], "stretch");
    assert_eq!(wire_block["copy"], false);
    assert!(wire_block["base"].is_null(), "{wire_block}");
    assert_eq!(wire_block["hotCount"], 1);
    assert_eq!(
        wire_block["availableModes"],
        serde_json::json!(["stretch", "move"]),
        "the camelCase capability list must reach the wire: {wire_block}"
    );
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
    session.command("CONFIRM").expect("CONFIRM is admitted");
    let moved = session.snapshot(None, None, 0);
    assert_eq!(
        moved.grip_session.expect("still hot").mode,
        GripMode::Move.token(),
        "the cycle advanced to Move"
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
