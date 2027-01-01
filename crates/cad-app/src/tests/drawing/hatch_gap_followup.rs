//! `HPGAPTOL` gap bridging on boundary edits and associative rebuilds (R61).
//!
//! Pins the extension of the R60 creation-path gap rule to:
//!
//! * `HATCHEDIT ADDBOUNDARIES` / `REMOVEBOUNDARIES`: `LINE`/`ARC` sources are
//!   chained by the creation stitcher with the session `HPGAPTOL`; a gap
//!   `<= HPGAPTOL` is bridged by a straight segment (bulge `0`, never a source
//!   entity), a gap `> HPGAPTOL` or `HPGAPTOL 0` is the creation path's
//!   `hatch.boundary_open` refusal with zero writes, and the inclusive `<=`
//!   boundary is pinned;
//! * `HATCHEDIT ASSOCIATE`: the same bridged chain rebuilds the stored loop's
//!   association from its real edges (and refuses without the tolerance);
//! * associative HATCH rebuild (`hatch_rebind`): moving / grip-stretching a
//!   `LINE` boundary so the chain opens by `<= HPGAPTOL` rebuilds the hatch with
//!   bridge segments in the same transaction and keeps the association over the
//!   four source lines; a gap `> HPGAPTOL` or the default `0` degrades exactly
//!   as before (`hatch.association_lost`, loops kept verbatim); undo/redo carry
//!   the boundary and the rebuilt/degraded hatch in one step.

#![allow(unused_imports, unused_macros)]
use super::*;

use super::hatch::{entity_count, hatch_app, run, square, undo_depth};
use super::hatch_stitch::{assert_point, line};
use crate::grips::{GripId, GripKind};
use crate::GripStretchCommand;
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

fn stored_entity(app: &Application, id: u128) -> DbEntity {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .cloned()
        .expect("entity exists")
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

fn has_diagnostic(outcome: &CommandOutcome, code: &str) -> bool {
    outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code.as_str() == code)
}

fn diagnostic<'a>(outcome: &'a CommandOutcome, code: &str) -> Option<&'a Diagnostic> {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == code)
}

fn move_entity(
    app: &mut Application,
    session: &mut SessionState,
    id: u128,
    delta: Point3,
) -> CommandOutcome {
    execute(
        app,
        session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: vec![ref_of(id)],
            delta,
        },
    )
    .expect("MOVE succeeds")
}

/// A [origin, origin+10]² square of four `LINE` edges where the last side stops
/// at `(origin, open_end)` short of the first vertex, leaving one open gap at
/// the lower-left corner. With `origin = 0.0` and `open_end = 0.2` the gap is
/// exactly `0.2` (same f64 as the `HPGAPTOL` literal), so the inclusive `<=`
/// boundary can be pinned without rounding noise.
fn gapped_square_at(ids: [u128; 4], origin: f64, open_end: f64) -> Vec<(u128, SemanticGeometry)> {
    vec![
        line(ids[0], (origin, origin), (origin + 10.0, origin)),
        line(
            ids[1],
            (origin + 10.0, origin),
            (origin + 10.0, origin + 10.0),
        ),
        line(
            ids[2],
            (origin + 10.0, origin + 10.0),
            (origin, origin + 10.0),
        ),
        line(ids[3], (origin, origin + 10.0), (origin, open_end)),
    ]
}

/// The same square with all four corners closed (no initial gap).
fn closed_square_lines() -> Vec<(u128, SemanticGeometry)> {
    vec![
        line(1, (0.0, 0.0), (10.0, 0.0)),
        line(2, (10.0, 0.0), (10.0, 10.0)),
        line(3, (10.0, 10.0), (0.0, 10.0)),
        line(4, (0.0, 10.0), (0.0, 0.0)),
    ]
}

// ---------------------------------------------------------------------------
// HATCHEDIT ADDBOUNDARIES / REMOVEBOUNDARIES
// ---------------------------------------------------------------------------

#[test]
fn hatchedit_add_boundaries_bridges_a_line_chain_gap_within_hpgaptol() {
    let mut entities = vec![square(1, 100.0, 110.0, 0.0)];
    entities.extend(gapped_square_at([2, 3, 4, 5], 0.0, 0.2));
    let (mut app, mut session) = hatch_app(entities);
    let id = run(&mut app, &mut session, &[1])
        .expect("HATCH from the square")
        .objects[0]
        .0;
    session.set_hpgap_tol(0.5).expect("0.5 is valid");
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    let outcome = edit_selection(
        &mut app,
        &mut session,
        &[id, 2, 3, 4, 5],
        HatchEditOption::AddBoundaries,
    )
    .expect("ADDBOUNDARIES bridges the 0.2 gap");
    assert_eq!(revision(&app).0, revision_before.0 + 1, "one revision");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");

    let after = stored_hatch(&app, id);
    assert_eq!(
        after.loops().len(),
        2,
        "the bridged chain is one appended loop"
    );
    let loop_ = &after.loops()[1];
    assert_eq!(
        loop_.points.len(),
        5,
        "four source vertices plus the free endpoint the bridge closes"
    );
    for (actual, expected) in loop_.points.iter().zip([
        [0.0, 0.0],
        [10.0, 0.0],
        [10.0, 10.0],
        [0.0, 10.0],
        [0.0, 0.2],
    ]) {
        assert_point(*actual, expected);
    }
    assert_eq!(
        loop_.bulges,
        vec![0.0; 5],
        "a bridge is a straight segment (bulge 0)"
    );
    let assoc = after.assoc().expect("association survives ADDBOUNDARIES");
    assert_eq!(assoc.paths().len(), 2);
    assert_eq!(assoc.paths()[1].loop_index, 1);
    assert_eq!(
        assoc.paths()[1].boundaries,
        vec![EntityId(2), EntityId(3), EntityId(4), EntityId(5)],
        "the bridge segment is not an association source"
    );

    let applied = diagnostic(&outcome, "hatchedit.applied").expect("applied diagnostic");
    assert!(
        applied.message.contains("ADDBOUNDARIES"),
        "{}",
        applied.message
    );
    let gap = diagnostic(&outcome, "hatch.gap_bridged").expect("gap bridged diagnostic");
    assert!(
        gap.message.contains("1 open endpoint gap(s)"),
        "{}",
        gap.message
    );
    assert!(gap.message.contains("HPGAPTOL 0.5"), "{}", gap.message);
    assert!(gap.message.contains("HATCHEDIT"), "{}", gap.message);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    let restored = stored_hatch(&app, id);
    assert_eq!(restored.loops().len(), 1, "UNDO restores one loop");
    assert_eq!(
        restored
            .assoc()
            .expect("original association")
            .paths()
            .len(),
        1,
        "UNDO restores the original association"
    );
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO");
    assert_eq!(stored_hatch(&app, id).loops().len(), 2);
}

#[test]
fn hatchedit_add_boundaries_bridges_at_the_gap_tolerance_and_refuses_beyond_or_zero() {
    let mut entities = vec![square(1, 100.0, 110.0, 0.0)];
    entities.extend(gapped_square_at([2, 3, 4, 5], 0.0, 0.2));
    let (mut app, mut session) = hatch_app(entities);
    let id = run(&mut app, &mut session, &[1])
        .expect("HATCH from the square")
        .objects[0]
        .0;
    assert_eq!(session.hpgap_tol(), 0.0, "the default is 0");
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    // HPGAPTOL 0: the open chain is refused exactly like creation.
    let error = edit_selection(
        &mut app,
        &mut session,
        &[id, 2, 3, 4, 5],
        HatchEditOption::AddBoundaries,
    )
    .expect_err("HPGAPTOL 0 bridges nothing");
    assert!(
        format!("{error:?}").contains("hatch.boundary_open"),
        "{error:?}"
    );
    assert_eq!(revision(&app), revision_before, "no revision bump");
    assert_eq!(undo_depth(&app), undo_before, "no undo entry");
    assert_eq!(stored_hatch(&app, id).loops().len(), 1);
    assert_eq!(entity_count(&app), 6, "no bridge or hatch row was written");

    // A tolerance below the 0.2 gap refuses and names the tolerance boundary.
    session.set_hpgap_tol(0.1).expect("0.1 is valid");
    let error = edit_selection(
        &mut app,
        &mut session,
        &[id, 2, 3, 4, 5],
        HatchEditOption::AddBoundaries,
    )
    .expect_err("0.1 < 0.2");
    let text = format!("{error:?}");
    assert!(text.contains("hatch.boundary_open"), "{text}");
    assert!(text.contains("HPGAPTOL is 0.1"), "{text}");
    assert!(
        text.contains("a gap larger than HPGAPTOL is never bridged"),
        "{text}"
    );
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
    assert_eq!(stored_hatch(&app, id).loops().len(), 1);

    // A gap exactly equal to HPGAPTOL is bridged (inclusive `<=`).
    session.set_hpgap_tol(0.2).expect("0.2 is valid");
    edit_selection(
        &mut app,
        &mut session,
        &[id, 2, 3, 4, 5],
        HatchEditOption::AddBoundaries,
    )
    .expect("gap == HPGAPTOL is bridged");
    let after = stored_hatch(&app, id);
    assert_eq!(after.loops().len(), 2);
    assert_eq!(after.loops()[1].points.len(), 5);
}

#[test]
fn hatchedit_remove_boundaries_matches_a_bridged_line_loop_on_the_hatch_plane() {
    let mut entities = vec![square(1, 100.0, 110.0, 0.0)];
    entities.extend(gapped_square_at([2, 3, 4, 5], 0.0, 0.2));
    let (mut app, mut session) = hatch_app(entities);
    let id = run(&mut app, &mut session, &[1])
        .expect("HATCH from the square")
        .objects[0]
        .0;
    session.set_hpgap_tol(0.5).expect("0.5 is valid");
    edit_selection(
        &mut app,
        &mut session,
        &[id, 2, 3, 4, 5],
        HatchEditOption::AddBoundaries,
    )
    .expect("ADDBOUNDARIES adds the bridged loop");
    assert_eq!(stored_hatch(&app, id).loops().len(), 2);

    edit_selection(
        &mut app,
        &mut session,
        &[id, 2, 3, 4, 5],
        HatchEditOption::RemoveBoundaries,
    )
    .expect("REMOVEBOUNDARIES removes the bridged loop from its edges");
    let after = stored_hatch(&app, id);
    assert_eq!(after.loops().len(), 1, "the bridged loop is removed");
    let assoc = after.assoc().expect("association survives");
    assert_eq!(assoc.paths().len(), 1);
    assert_eq!(assoc.paths()[0].boundaries, vec![EntityId(1)]);
}

// ---------------------------------------------------------------------------
// HATCHEDIT ASSOCIATE
// ---------------------------------------------------------------------------

#[test]
fn hatchedit_associate_rebuilds_a_bridged_line_chain_with_hpgaptol() {
    let (mut app, mut session) = hatch_app(gapped_square_at([1, 2, 3, 4], 0.0, 0.2));
    session.set_hpgap_tol(0.5).expect("0.5 is valid");
    let id = run(&mut app, &mut session, &[1, 2, 3, 4])
        .expect("HATCH bridges the 0.2 gap")
        .objects[0]
        .0;
    let before = stored_hatch(&app, id);
    assert_eq!(before.loops().len(), 1);
    assert_eq!(
        before.loops()[0].points.len(),
        5,
        "the creation loop used a bridge"
    );
    let assoc = before
        .assoc()
        .expect("creation records the stitched association");
    assert_eq!(
        assoc.paths()[0].boundaries,
        vec![EntityId(1), EntityId(2), EntityId(3), EntityId(4)],
        "creation records only the real edges"
    );

    edit_selection(&mut app, &mut session, &[id], HatchEditOption::Disassociate)
        .expect("DISASSOCIATE clears the record");
    assert!(stored_hatch(&app, id).assoc().is_none());

    // Without enough tolerance the bridged chain cannot be rebuilt from its
    // edges: the creation path's open-chain refusal, zero writes.
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);
    session.set_hpgap_tol(0.0).expect("0 is valid");
    let error = edit_selection(
        &mut app,
        &mut session,
        &[id, 1, 2, 3, 4],
        HatchEditOption::Associate,
    )
    .expect_err("HPGAPTOL 0 cannot rebuild the bridged loop");
    assert!(
        format!("{error:?}").contains("hatch.boundary_open"),
        "{error:?}"
    );
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
    assert!(stored_hatch(&app, id).assoc().is_none());
    session.set_hpgap_tol(0.1).expect("0.1 is valid");
    let error = edit_selection(
        &mut app,
        &mut session,
        &[id, 1, 2, 3, 4],
        HatchEditOption::Associate,
    )
    .expect_err("0.1 < 0.2 cannot rebuild the bridged loop");
    assert!(
        format!("{error:?}").contains("hatch.boundary_open"),
        "{error:?}"
    );
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
    assert!(stored_hatch(&app, id).assoc().is_none());

    // Restoring the tolerance lets ASSOCIATE rebuild the same record; geometry
    // is untouched and the bridge is still not a source.
    session.set_hpgap_tol(0.5).expect("0.5 is valid");
    let outcome = edit_selection(
        &mut app,
        &mut session,
        &[id, 1, 2, 3, 4],
        HatchEditOption::Associate,
    )
    .expect("ASSOCIATE rebuilds the bridged chain's record");
    assert_eq!(outcome.diagnostics[0].code, "hatchedit.applied");
    assert_eq!(revision(&app).0, revision_before.0 + 1, "one revision");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    let after = stored_hatch(&app, id);
    let assoc = after.assoc().expect("association recorded");
    assert_eq!(assoc.paths().len(), 1);
    assert_eq!(assoc.paths()[0].loop_index, 0);
    assert_eq!(
        assoc.paths()[0].boundaries,
        vec![EntityId(1), EntityId(2), EntityId(3), EntityId(4)]
    );
    assert_eq!(
        after.loops(),
        before.loops(),
        "ASSOCIATE never rewrites the boundary geometry"
    );

    // The same selection again is the named unchanged no-op.
    let again = edit_selection(
        &mut app,
        &mut session,
        &[id, 1, 2, 3, 4],
        HatchEditOption::Associate,
    )
    .expect("re-ASSOCIATE is admitted");
    assert_eq!(again.diagnostics[0].code, "hatchedit.unchanged");

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert!(
        stored_hatch(&app, id).assoc().is_none(),
        "UNDO restores the disassociated state"
    );
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(
        stored_hatch(&app, id).assoc(),
        before.assoc(),
        "UNDO restores the original association"
    );
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO");
    assert!(stored_hatch(&app, id).assoc().is_none());
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO");
    assert_eq!(stored_hatch(&app, id).assoc(), before.assoc());
}

// ---------------------------------------------------------------------------
// Associative hatch rebuild (`hatch_rebind`)
// ---------------------------------------------------------------------------

#[test]
fn hatch_rebind_bridges_a_moved_line_boundary_within_hpgaptol() {
    let (mut app, mut session) = hatch_app(closed_square_lines());
    let id = run(&mut app, &mut session, &[1, 2, 3, 4])
        .expect("HATCH from four closed LINE edges")
        .objects[0]
        .0;
    let before = stored_hatch(&app, id);
    assert_eq!(before.loops().len(), 1);
    assert_eq!(before.loops()[0].points.len(), 4);
    session
        .set_hpgap_tol(0.3)
        .expect("0.3 is the exact resulting gap");
    let undo_before = undo_depth(&app);

    // Moving the left side out by 0.3 opens two corners by exactly 0.3 each.
    let outcome = move_entity(&mut app, &mut session, 4, p3(-0.3, 0.0, 0.0));
    assert!(has_diagnostic(&outcome, "hatch.rebuilt"));
    assert!(!has_diagnostic(&outcome, "hatch.association_lost"));
    assert_eq!(undo_depth(&app), undo_before + 1, "MOVE is one undo step");
    assert_eq!(
        outcome.changes.as_ref().expect("change set").changes.len(),
        2,
        "the moved boundary and the dependent hatch are one transaction"
    );

    let after = stored_hatch(&app, id);
    assert_eq!(
        after.assoc(),
        before.assoc(),
        "the association stays over the four source lines"
    );
    let assoc = after.assoc().expect("association kept");
    assert_eq!(
        assoc.paths()[0].boundaries,
        vec![EntityId(1), EntityId(2), EntityId(3), EntityId(4)],
        "bridge segments are never association sources"
    );
    let loop_ = &after.loops()[0];
    assert_eq!(
        loop_.points.len(),
        6,
        "four source vertices plus the two bridge endpoints"
    );
    for (actual, expected) in loop_.points.iter().zip([
        [0.0, 0.0],
        [10.0, 0.0],
        [10.0, 10.0],
        [0.0, 10.0],
        [-0.3, 10.0],
        [-0.3, 0.0],
    ]) {
        assert_point(*actual, expected);
    }
    assert_eq!(
        loop_.bulges,
        vec![0.0; 6],
        "the bridges are straight segments like the LINE edges"
    );
    assert_ne!(
        after.display(),
        before.display(),
        "the fill follows the moved side"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(
        stored_hatch(&app, id),
        before,
        "one undo restores the boundary and the hatch together"
    );
    match stored_entity(&app, 4).geometry {
        SemanticGeometry::Line { start, end } => {
            assert_eq!(start, p3(0.0, 10.0, 0.0));
            assert_eq!(end, p3(0.0, 0.0, 0.0));
        }
        other => panic!("expected the restored line, got {other:?}"),
    }
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO");
    assert_eq!(stored_hatch(&app, id), after);
    match stored_entity(&app, 4).geometry {
        SemanticGeometry::Line { start, .. } => assert_eq!(start, p3(-0.3, 10.0, 0.0)),
        other => panic!("expected the moved line, got {other:?}"),
    }
}

#[test]
fn hatch_rebind_degrades_when_the_gap_exceeds_hpgaptol_or_the_default_zero() {
    // Default HPGAPTOL 0: no bridge, the old degradation path.
    let (mut app, mut session) = hatch_app(closed_square_lines());
    let id = run(&mut app, &mut session, &[1, 2, 3, 4])
        .expect("HATCH from four closed LINE edges")
        .objects[0]
        .0;
    let before = stored_hatch(&app, id);
    assert_eq!(session.hpgap_tol(), 0.0, "the default is 0");
    let undo_before = undo_depth(&app);

    let outcome = move_entity(&mut app, &mut session, 4, p3(-0.3, 0.0, 0.0));
    assert!(has_diagnostic(&outcome, "hatch.association_lost"));
    assert!(!has_diagnostic(&outcome, "hatch.rebuilt"));
    assert_eq!(
        outcome.changes.as_ref().expect("change set").changes.len(),
        2,
        "the moved boundary and the degraded hatch are one transaction"
    );
    assert_eq!(undo_depth(&app), undo_before + 1);
    let after = stored_hatch(&app, id);
    assert!(after.assoc().is_none(), "the association is cleared");
    assert_eq!(
        after.loops(),
        before.loops(),
        "the stored hatch geometry is kept verbatim (no partial loop set)"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(
        stored_hatch(&app, id),
        before,
        "one undo restores the boundary and the association together"
    );
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO");
    assert_eq!(stored_hatch(&app, id), after);

    // A positive tolerance below the 0.3 gap still degrades.
    let (mut app, mut session) = hatch_app(closed_square_lines());
    let id = run(&mut app, &mut session, &[1, 2, 3, 4])
        .expect("HATCH from four closed LINE edges")
        .objects[0]
        .0;
    let before = stored_hatch(&app, id);
    session.set_hpgap_tol(0.29).expect("0.29 is valid");
    let outcome = move_entity(&mut app, &mut session, 4, p3(-0.3, 0.0, 0.0));
    assert!(has_diagnostic(&outcome, "hatch.association_lost"));
    assert!(!has_diagnostic(&outcome, "hatch.rebuilt"));
    let after = stored_hatch(&app, id);
    assert!(after.assoc().is_none());
    assert_eq!(after.loops(), before.loops());
}

#[test]
fn hatch_rebind_bridges_a_grip_stretched_line_endpoint_within_hpgaptol() {
    let (mut app, mut session) = hatch_app(closed_square_lines());
    let id = run(&mut app, &mut session, &[1, 2, 3, 4])
        .expect("HATCH from four closed LINE edges")
        .objects[0]
        .0;
    let before = stored_hatch(&app, id);
    session.set_hpgap_tol(0.3).expect("0.3 is valid");
    let undo_before = undo_depth(&app);

    // Drag only line 4's start grip: line 3 still ends at (0,10), so one corner
    // opens by exactly 0.3 while the other corner stays closed.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        CommandPayload::GripStretch(Box::new(GripStretchCommand {
            id: GripId {
                entity: EntityId(4),
                kind: GripKind::Endpoint,
                index: 0,
            },
            to: p3(-0.3, 10.0, 0.0),
            others: Vec::new(),
        })),
    )
    .expect("GRIPSTRETCH moves the line start");
    assert!(has_diagnostic(&outcome, "hatch.rebuilt"));
    assert!(!has_diagnostic(&outcome, "hatch.association_lost"));
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    assert_eq!(
        outcome.changes.as_ref().expect("change set").changes.len(),
        2,
        "the grip-stretched boundary and the hatch are one transaction"
    );

    let after = stored_hatch(&app, id);
    assert_eq!(after.assoc(), before.assoc());
    let loop_ = &after.loops()[0];
    assert_eq!(
        loop_.points.len(),
        5,
        "four source vertices plus the one bridge endpoint"
    );
    for (actual, expected) in loop_.points.iter().zip([
        [0.0, 0.0],
        [10.0, 0.0],
        [10.0, 10.0],
        [0.0, 10.0],
        [-0.3, 10.0],
    ]) {
        assert_point(*actual, expected);
    }
    assert_eq!(loop_.bulges, vec![0.0; 5]);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(stored_hatch(&app, id), before);
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO");
    assert_eq!(stored_hatch(&app, id), after);
}
