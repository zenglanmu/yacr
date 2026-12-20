//! HATCHEDIT ASSOCIATE / DISASSOCIATE and the `HPASSOC` creation switch.
//!
//! `DISASSOCIATE` clears the stored boundary association on every selected
//! hatch (one transaction / one undo step); `ASSOCIATE` rebuilds it from the
//! pre-selected hatch + boundary entities by matching converted loops against
//! the stored loops. A boundary that matches no stored loop is refused by name
//! (the geometry is never rewritten); the internal-point form is not modelled.

use super::hatch::{hatch_app, run, square, the_hatch, undo_depth};
use super::hatch_internal_point::{point_app, run_point};
use super::*;

use crate::HatchEditOption;

fn select(session: &mut SessionState, ids: &[u128]) {
    session
        .selection
        .replace(ids.iter().copied().map(ref_of).collect::<Vec<_>>());
}

fn stored_hatch(app: &Application, id: u128) -> HatchGeometry {
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .expect("the hatch entity");
    match &entity.geometry {
        SemanticGeometry::Hatch(hatch) => (**hatch).clone(),
        other => panic!("expected a hatch, got {other:?}"),
    }
}

fn edit_selection(
    app: &mut Application,
    session: &mut SessionState,
    ids: &[u128],
    option: HatchEditOption,
) -> CadResult<CommandOutcome> {
    select(session, ids);
    execute(
        app,
        session,
        CommandId::HatchEdit,
        CommandPayload::HatchEdit(option),
    )
}

#[test]
pub(crate) fn hatchedit_disassociate_clears_and_undo_restores_the_association() {
    let (mut app, mut session) = hatch_app(vec![square(1, 0.0, 10.0, 0.0)]);
    let id = run(&mut app, &mut session, &[1]).expect("HATCH").objects[0].0;
    let before = stored_hatch(&app, id);
    assert!(before.assoc().is_some(), "creation records the association");
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    let out = edit_selection(&mut app, &mut session, &[id], HatchEditOption::Disassociate)
        .expect("DISASSOCIATE clears the stored record");
    assert_eq!(out.objects, vec![ObjectId(id)]);
    assert_eq!(out.diagnostics[0].code, "hatchedit.applied");
    assert_eq!(revision(&app).0, revision_before.0 + 1, "one revision");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    let after = stored_hatch(&app, id);
    assert!(after.assoc().is_none(), "the record is gone");
    assert_eq!(after.loops(), before.loops(), "loops untouched");
    assert_eq!(after.plane(), before.plane(), "plane preserved");
    assert_eq!(after.style(), before.style(), "style preserved");
    assert_eq!(after.fill(), before.fill(), "fill preserved");
    assert_eq!(after.pattern_type(), before.pattern_type());

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO restores the association");
    let restored = stored_hatch(&app, id);
    assert_eq!(
        restored.assoc(),
        before.assoc(),
        "the association is restored"
    );
    assert_eq!(restored.loops(), before.loops());
    assert_eq!(undo_depth(&app), undo_before);
}

#[test]
pub(crate) fn hatchedit_disassociate_on_a_non_associative_hatch_is_unchanged() {
    let (mut app, mut session) = hatch_app(vec![square(1, 0.0, 10.0, 0.0)]);
    let id = run(&mut app, &mut session, &[1]).expect("HATCH").objects[0].0;
    edit_selection(&mut app, &mut session, &[id], HatchEditOption::Disassociate)
        .expect("first DISASSOCIATE");
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);
    let out = edit_selection(&mut app, &mut session, &[id], HatchEditOption::Disassociate)
        .expect("second DISASSOCIATE is a named no-op");
    assert_eq!(out.diagnostics[0].code, "hatchedit.unchanged");
    assert!(out.objects.is_empty());
    assert_eq!(revision(&app), revision_before, "no revision bump");
    assert_eq!(undo_depth(&app), undo_before, "no undo entry");
}

#[test]
pub(crate) fn hatchedit_associate_rebuilds_paths_by_stored_loop_and_is_idempotent() {
    let (mut app, mut session) =
        hatch_app(vec![square(1, 0.0, 10.0, 0.0), square(2, 20.0, 30.0, 0.0)]);
    let id = run(&mut app, &mut session, &[1, 2])
        .expect("HATCH from two closed boundaries")
        .objects[0]
        .0;
    let before = stored_hatch(&app, id);
    assert_eq!(before.loops().len(), 2);
    assert!(before.assoc().is_some());

    edit_selection(&mut app, &mut session, &[id], HatchEditOption::Disassociate)
        .expect("DISASSOCIATE first");
    assert!(stored_hatch(&app, id).assoc().is_none());

    // Selection order is reversed on purpose: matching is by loop geometry, not
    // by selection order.
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);
    let out = edit_selection(
        &mut app,
        &mut session,
        &[id, 2, 1],
        HatchEditOption::Associate,
    )
    .expect("ASSOCIATE rebuilds the record");
    assert_eq!(out.diagnostics[0].code, "hatchedit.applied");
    assert_eq!(revision(&app).0, revision_before.0 + 1, "one revision");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    let associated = stored_hatch(&app, id);
    let assoc = associated.assoc().expect("association recorded");
    assert_eq!(assoc.paths().len(), 2);
    assert_eq!(assoc.paths()[0].loop_index, 0);
    assert_eq!(assoc.paths()[0].boundaries, vec![EntityId(1)]);
    assert_eq!(assoc.paths()[1].loop_index, 1);
    assert_eq!(assoc.paths()[1].boundaries, vec![EntityId(2)]);
    assert_eq!(associated.loops(), before.loops(), "geometry untouched");
    assert_eq!(associated.fill(), before.fill());
    assert_eq!(associated.style(), before.style());
    assert_eq!(associated.pattern_type(), before.pattern_type());

    // The same selection again changes nothing: named unchanged, no undo entry.
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);
    let again = edit_selection(
        &mut app,
        &mut session,
        &[id, 2, 1],
        HatchEditOption::Associate,
    )
    .expect("re-ASSOCIATE is admitted");
    assert_eq!(again.diagnostics[0].code, "hatchedit.unchanged");
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
}

#[test]
pub(crate) fn hatchedit_associate_refuses_unmatched_boundaries_and_bad_selections() {
    let (mut app, mut session) =
        hatch_app(vec![square(1, 0.0, 10.0, 0.0), square(2, 20.0, 30.0, 0.0)]);
    let id = run(&mut app, &mut session, &[1]).expect("HATCH").objects[0].0;
    edit_selection(&mut app, &mut session, &[id], HatchEditOption::Disassociate)
        .expect("DISASSOCIATE");
    // A second hatch over the other square (its association target is entity 2);
    // creating it now keeps the refusal baseline below exactly the associate
    // attempts.
    let second = run(&mut app, &mut session, &[2])
        .expect("second HATCH")
        .objects[0]
        .0;
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    // Only the hatch selected: no boundary source.
    let error = edit_selection(&mut app, &mut session, &[id], HatchEditOption::Associate)
        .expect_err("ASSOCIATE needs a boundary source");
    assert!(
        error.to_string().contains("hatchedit.no_boundary_source"),
        "{error}"
    );

    // A selected boundary whose geometry matches no stored loop is refused by
    // name (ASSOCIATE never rewrites the boundary geometry).
    let error = edit_selection(&mut app, &mut session, &[id, 2], HatchEditOption::Associate)
        .expect_err("an unmatched boundary is refused");
    assert!(
        error.to_string().contains("hatchedit.associate_no_match"),
        "{error}"
    );

    // Two hatches selected: ambiguous target.
    let error = edit_selection(
        &mut app,
        &mut session,
        &[id, second, 1],
        HatchEditOption::Associate,
    )
    .expect_err("ASSOCIATE needs exactly one target hatch");
    assert!(
        error.to_string().contains("hatchedit.multiple_hatches"),
        "{error}"
    );

    assert_eq!(revision(&app), revision_before, "refusals write nothing");
    assert_eq!(
        undo_depth(&app),
        undo_before,
        "refusals open no transaction"
    );
    assert!(stored_hatch(&app, id).assoc().is_none());
}

#[test]
pub(crate) fn hpassoc_zero_creates_non_associative_hatches_and_one_records_them() {
    let (mut app, mut session) =
        hatch_app(vec![square(1, 0.0, 10.0, 0.0), square(2, 20.0, 30.0, 0.0)]);
    session.set_hatch_assoc(false);
    let off = run(&mut app, &mut session, &[1])
        .expect("HATCH with HPASSOC 0")
        .objects[0]
        .0;
    assert!(
        stored_hatch(&app, off).assoc().is_none(),
        "HPASSOC 0 records no association"
    );
    assert_eq!(
        stored_hatch(&app, off).loops().len(),
        1,
        "the hatch is still created"
    );

    // Turning HPASSOC back on records associations for new hatches only; the
    // earlier hatch stays non-associative.
    session.set_hatch_assoc(true);
    let on = run(&mut app, &mut session, &[2])
        .expect("HATCH with HPASSOC 1")
        .objects[0]
        .0;
    let stored_on = stored_hatch(&app, on);
    let assoc = stored_on.assoc().expect("HPASSOC 1 records it");
    assert_eq!(assoc.paths()[0].boundaries, vec![EntityId(2)]);
    assert!(stored_hatch(&app, off).assoc().is_none());
}

#[test]
pub(crate) fn hpassoc_zero_creates_a_non_associative_point_hatch() {
    let (mut app, mut session) = point_app(vec![(1, LayerId(0), square(1, 0.0, 10.0, 0.0).1)]);
    session.set_hatch_assoc(false);
    run_point(&mut app, &mut session, p3(1.0, 1.0, 0.0)).expect("HATCHPOINT succeeds");
    assert!(
        the_hatch(&app).assoc().is_none(),
        "HPASSOC 0 also applies to the internal-point creation path"
    );
}
