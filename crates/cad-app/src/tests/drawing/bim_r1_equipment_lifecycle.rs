//! Round-1 MEP equipment lifecycle contracts: one undo step and undo/redo of
//! the created body plus its declared BIM identity.
//!
//! Split from `bim_r1_equipment.rs` for the file-size limit; the shared fake
//! modeler helpers and `K` kind table live there and are imported here.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_equipment::{
    app, assert_equipment_element, drawing, input, run, snapshot, undo_depth, K,
};
use super::extrude_profile::with_modeler;
use super::*;

#[test]
fn equipment_is_one_undo_step_and_round_trips_through_undo_redo() {
    for kind in K::ALL {
        let (mut app, mut session) = app();
        let _calls = with_modeler(&mut app);
        let before = snapshot(&app);
        let outcome = run(
            &mut app,
            &mut session,
            kind.id(),
            kind.payload(input(0.0, 0.0, 2.0, 1.0, 1.0, None)),
        )
        .expect("create");
        let id = EntityId(outcome.objects[0].0);
        assert!(drawing(&app).entity(id).is_some());
        assert!(drawing(&app).bim_element(id).is_some());
        assert_eq!(undo_depth(&app), before.undo + 1);

        run(
            &mut app,
            &mut session,
            CommandId::Undo,
            CommandPayload::None,
        )
        .expect("undo");
        assert!(drawing(&app).entity(id).is_none());
        assert!(drawing(&app).bim_element(id).is_none());
        assert_eq!(drawing(&app).entities().count(), before.entities);
        assert_eq!(drawing(&app).bim_elements().len(), before.elements);
        assert_eq!(undo_depth(&app), before.undo);

        run(
            &mut app,
            &mut session,
            CommandId::Redo,
            CommandPayload::None,
        )
        .expect("redo");
        assert!(drawing(&app).entity(id).is_some());
        assert_bim_restored(&app, id, kind);
    }
}

fn assert_bim_restored(app: &Application, id: EntityId, kind: K) {
    let element = drawing(app).bim_element(id).expect("redone identity");
    let name = format!("{} 1", kind.prefix());
    assert_equipment_element(element, kind, &name, 0.0, 0.0, 2.0, 1.0, 1.0);
}
