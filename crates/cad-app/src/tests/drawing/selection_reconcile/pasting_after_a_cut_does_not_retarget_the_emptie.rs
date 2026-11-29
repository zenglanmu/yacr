#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn pasting_after_a_cut_does_not_retarget_the_emptied_selection() {
    // PASTE inserts fresh ids for the clipboard entities (never reusing the cut
    // ids), so after a cut the emptied selection must stay empty: it must not
    // silently retarget onto the new ids.
    let (mut app, mut session) = drawing_app();
    execute(
        &mut app,
        &mut session,
        CommandId::Select,
        CommandPayload::Selection(vec![ref_of(1)]),
    )
    .unwrap();
    execute(
        &mut app,
        &mut session,
        CommandId::CutToClipboard,
        CommandPayload::None,
    )
    .unwrap();
    assert!(session.selection.is_empty());
    let before = app.workspace.documents[&DocumentId(1)]
        .drawing
        .model_space()
        .len();

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::PasteFromClipboard,
        CommandPayload::PasteClip {
            insertion: point(0.0, 0.0),
        },
    )
    .unwrap();
    assert_eq!(outcome.objects.len(), 1, "one pasted copy");

    let pasted = EntityId(outcome.objects[0].0);
    assert_ne!(pasted, EntityId(1), "the paste is a fresh id, not entity 1");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.entity(pasted).is_some(), "the pasted entity exists");
    assert_eq!(
        drawing.model_space().len(),
        before + 1,
        "the paste adds exactly one entity"
    );
    assert!(
        session.selection.is_empty(),
        "paste must not silently select the new ids"
    );
    assert_selection_resolves(&app, &session);
}
#[test]
pub(crate) fn redo_of_a_delete_drops_the_reselected_refs() {
    // REDO of an ERASE removes entities again (application.rs reconciles REDO
    // like the original edit), so a selection made after the UNDO that pointed
    // at the now-restored entities must be dropped on the redo.
    let (mut app, mut session) = drawing_app();
    execute(
        &mut app,
        &mut session,
        CommandId::Select,
        CommandPayload::Selection(vec![ref_of(1), ref_of(2)]),
    )
    .unwrap();
    execute(
        &mut app,
        &mut session,
        CommandId::EraseEntities,
        CommandPayload::None,
    )
    .unwrap();
    assert!(session.selection.is_empty(), "the erase dropped both refs");

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(1))
            .is_some(),
        "undo restored the erased entity"
    );

    // Re-select the (restored) entities, then redo the delete.
    execute(
        &mut app,
        &mut session,
        CommandId::Select,
        CommandPayload::Selection(vec![ref_of(1), ref_of(2)]),
    )
    .unwrap();
    assert_eq!(session.selection.len(), 2);
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .unwrap();

    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(
        drawing.entity(EntityId(1)).is_none(),
        "redo deletes entity 1"
    );
    assert!(
        drawing.entity(EntityId(2)).is_none(),
        "redo deletes entity 2"
    );
    assert!(
        session.selection.is_empty(),
        "a redone delete drops the reselected refs"
    );
    assert_selection_resolves(&app, &session);
}
