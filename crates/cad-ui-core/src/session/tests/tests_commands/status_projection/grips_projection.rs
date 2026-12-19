//! The additive `cad_status.gripSuppression` projection.
//!
//! The host owns the two grip display rules; the status carries the readable
//! facts only while something is suppressed. These contracts pin the projection
//! (never a second decision) and the wire shape (camelCase, omitted when every
//! selected object draws its grips).

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_app::CommandPayload;

/// The demo document's first two directly addressable model-space entities.
fn two_model_refs(session: &CadSession) -> Vec<SelectionRef> {
    let document = session.core.controller.borrow().document_id;
    let controller = session.core.controller.borrow();
    let drawing = controller.drawing().expect("the demo document is open");
    drawing
        .entities()
        .filter(|entity| entity.space == cad_domain::SpaceId::Model)
        .take(2)
        .map(|entity| SelectionRef {
            document,
            entity: entity.id,
            instance: InstancePath::default(),
            sub_element: None,
        })
        .collect()
}

#[test]
pub(crate) fn an_over_limit_selection_projects_the_additive_block_and_omits_it_when_clear() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let refs = two_model_refs(&session);
    assert_eq!(refs.len(), 2, "the demo document exposes two fixtures");
    session
        .core
        .controller
        .borrow_mut()
        .set_selection(refs)
        .expect("the selection");

    // The default limit does not suppress a two-object selection.
    let clear = session.snapshot(None, None, 0);
    assert_eq!(clear.grip_suppression, None);
    let clear_wire = serde_json::to_value(&clear).expect("serializes");
    assert!(
        clear_wire.get("gripSuppression").is_none(),
        "an absent block is omitted, never serialized as null: {clear_wire}"
    );

    // A limit of 1 hides both objects' grips and says why.
    session
        .apply_setting(CadSettingKey::GripObjLimit, CadSettingValue::Number(1))
        .expect("1 is a legal GRIPOBJLIMIT");
    let suppressed = session.snapshot(None, None, 0);
    let facts = suppressed
        .grip_suppression
        .clone()
        .expect("the over-limit selection projects the block");
    assert_eq!(facts.limit, 1);
    assert_eq!(facts.selected, 2);
    assert!(facts.over_limit);
    assert_eq!(facts.locked_selected, 0);
    let wire = serde_json::to_value(&suppressed).expect("serializes");
    assert_eq!(
        wire.get("gripSuppression"),
        Some(&serde_json::json!({
            "limit": 1,
            "selected": 2,
            "overLimit": true,
            "lockedSelected": 0,
        })),
        "the block is camelCase on the wire: {wire}"
    );

    // The host really suppresses the handles for that selection; the exact
    // marker contract lives in `cad-host`'s own grip tests.
    assert_eq!(
        session
            .core
            .grip_suppression()
            .map(|facts| (facts.over_limit, facts.selected)),
        Some((true, 2))
    );

    // Raising the limit clears the block again.
    session
        .apply_setting(CadSettingKey::GripObjLimit, CadSettingValue::Number(2))
        .expect("2 is a legal GRIPOBJLIMIT");
    let restored = session.snapshot(None, None, 0);
    assert_eq!(restored.grip_suppression, None);
    assert_eq!(session.core.grip_suppression(), None);
}

#[test]
pub(crate) fn a_locked_layer_selected_object_projects_the_locked_count_only() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let refs = two_model_refs(&session);
    let locked_entity = refs[0].entity;
    session
        .core
        .controller
        .borrow_mut()
        .set_selection(refs)
        .expect("the selection");
    // Lock the layer the first fixture sits on through the real layer write.
    // Both demo fixtures live on that same layer, so both lose their grips.
    let layer_name = {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("the demo document is open");
        let layer = drawing
            .entity(locked_entity)
            .expect("the selected entity exists")
            .layer;
        drawing
            .layer(layer)
            .expect("the entity's layer exists")
            .name
            .clone()
    };
    session
        .core
        .command(
            cad_app::CommandId::SetLayerProperty,
            CommandPayload::SetLayerProperty {
                layer: layer_name,
                key: "locked".into(),
                value: "true".into(),
            },
        )
        .expect("the layer write is admitted");

    let facts = session
        .snapshot(None, None, 0)
        .grip_suppression
        .expect("a locked selected object projects the block");
    assert_eq!(facts.locked_selected, 2);
    assert!(!facts.over_limit, "the object limit is not the reason");
    assert_eq!(facts.limit, 100);
    assert_eq!(facts.selected, 2);
}

#[test]
pub(crate) fn the_effective_grip_size_is_projected_verbatim_and_follows_a_write() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // The initial value: `GRIPSIZE` = 5 logical pixels, projected from the host's
    // effective config (never a UI-side default).
    let initial = session.snapshot(None, None, 0);
    assert_eq!(
        initial.grip_size,
        Some(crate::session::status::CadGripSize { size_dip: 5 })
    );
    let wire = serde_json::to_value(&initial).expect("serializes");
    assert_eq!(
        wire.get("gripSize"),
        Some(&serde_json::json!({ "sizeDip": 5 })),
        "the block is camelCase on the wire: {wire}"
    );

    // A settings write is visible on the very next poll: one persisted
    // preference sizes the marker and the press region, so the status must not
    // lag behind it.
    session
        .apply_setting(CadSettingKey::GripSize, CadSettingValue::Number(18))
        .expect("18 is a legal GRIPSIZE");
    assert_eq!(
        session.snapshot(None, None, 0).grip_size,
        Some(crate::session::status::CadGripSize { size_dip: 18 })
    );
    assert_eq!(session.core.grip_size(), 18);

    // An out-of-range size is refused by the shared key table and changes
    // nothing on the wire.
    for size in [0u32, 256] {
        let refused = session.apply_setting(CadSettingKey::GripSize, CadSettingValue::Number(size));
        assert!(refused.is_err(), "{size} is outside 1..=255");
        assert_eq!(
            session.snapshot(None, None, 0).grip_size,
            Some(crate::session::status::CadGripSize { size_dip: 18 }),
            "a refusal leaves the published size unchanged"
        );
    }
}
