//! `SLOT` contract tests: the four-entity obround, its single transaction and
//! the refusal surface.

use super::draw2_batch::{build, entity, p3, revision, undo, undo_depth};
use super::*;

fn exec_slot(
    app: &mut Application,
    session: &mut SessionState,
    input: crate::SlotInput,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(CommandId::Slot, CommandPayload::Slot(input)),
    )
}

#[test]
fn slot_creates_two_lines_and_two_arcs_in_one_undo() {
    let (mut app, mut session) = build(Vec::new());
    let before = revision(&app);
    let outcome = exec_slot(
        &mut app,
        &mut session,
        crate::SlotInput {
            start: p3(0.0, 0.0, 0.0),
            end: p3(10.0, 0.0, 0.0),
            width: 2.0,
        },
    )
    .unwrap();
    let changes = outcome.changes.expect("change set");
    assert_eq!(changes.after.0, before.0 + 1, "one revision bump");
    assert_eq!(changes.changes.len(), 4, "four entity inserts");
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(outcome.objects.len(), 4);

    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    // The two parallel sides.
    for (object, y) in [(outcome.objects[0], 1.0), (outcome.objects[1], -1.0)] {
        match entity(&app, object.0).geometry {
            SemanticGeometry::Line { start, end } => {
                assert!(near(start.x, 0.0) && near(start.y, y), "{start:?}");
                assert!(near(end.x, 10.0) && near(end.y, y), "{end:?}");
            }
            other => panic!("SLOT must store a LINE, got {other:?}"),
        }
    }
    // The two semicircular caps, at their centres with radius width/2.
    for (object, cx) in [(outcome.objects[2], 0.0), (outcome.objects[3], 10.0)] {
        match entity(&app, object.0).geometry {
            SemanticGeometry::Arc {
                center,
                radius,
                sweep,
                ..
            } => {
                assert!(near(center.x, cx) && near(center.y, 0.0), "{center:?}");
                assert!(near(radius, 1.0), "{radius}");
                assert!(near(sweep.abs(), std::f64::consts::PI), "{sweep}");
            }
            other => panic!("SLOT must store an ARC, got {other:?}"),
        }
    }
    // One undo removes every row.
    undo(&mut app, &mut session);
    assert_eq!(undo_depth(&app), 0);
    for object in &outcome.objects {
        assert!(app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(object.0))
            .is_none());
    }
}

#[test]
fn slot_refusals_leave_the_document_and_undo_unchanged() {
    let (mut app, mut session) = build(Vec::new());
    for (input, code) in [
        (
            crate::SlotInput {
                start: p3(0.0, 0.0, 0.0),
                end: p3(10.0, 0.0, 0.0),
                width: 0.0,
            },
            "slot.invalid_width",
        ),
        (
            crate::SlotInput {
                start: p3(0.0, 0.0, 0.0),
                end: p3(10.0, 0.0, 0.0),
                width: f64::NAN,
            },
            "slot.invalid_width",
        ),
        (
            crate::SlotInput {
                start: p3(f64::NAN, 0.0, 0.0),
                end: p3(10.0, 0.0, 0.0),
                width: 2.0,
            },
            "slot.invalid_point",
        ),
        (
            crate::SlotInput {
                start: p3(3.0, 4.0, 0.0),
                end: p3(3.0, 4.0, 0.0),
                width: 2.0,
            },
            "slot.degenerate",
        ),
    ] {
        let before = revision(&app);
        let depth = undo_depth(&app);
        let error = exec_slot(&mut app, &mut session, input).expect_err("must be refused");
        assert!(
            error.to_string().contains(code),
            "expected {code}, got {error}"
        );
        assert_eq!(revision(&app), before);
        assert_eq!(undo_depth(&app), depth);
    }
}
