//! `SPLINEDIT` refusal and no-op contracts: every refused or no-op option leaves
//! the drawing Arc, revision and history untouched; the closed-spline rules are
//! pinned here too.

use super::*;
use cad_domain::SubElementId;

// ---------------------------------------------------------------------------
// Refusals and no-ops write nothing
// ---------------------------------------------------------------------------

#[test]
fn splinedit_refuses_bad_payloads_and_selections_by_name_without_writing() {
    let (mut app, mut session) = app_with_spline_fixture();
    let move_option = |index: usize| SplineEditCommand::Move {
        index,
        point: p(1.0, 1.0),
    };

    // Payload shape: bare and wrong payloads.
    select_one(&mut session, 50);
    assert_refused(
        &mut app,
        &mut session,
        CommandPayload::None,
        "splinedit.argument",
    );
    assert_refused(
        &mut app,
        &mut session,
        CommandPayload::Points(vec![p(0.0, 0.0)]),
        "splinedit.payload",
    );

    // Selection rules.
    session.selection.replace(Vec::new());
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(move_option(2)),
        "splinedit.selection",
    );
    session
        .selection
        .replace(vec![model_ref(50), model_ref(54)]);
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(move_option(2)),
        "splinedit.selection",
    );
    select_one(&mut session, 60);
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(move_option(2)),
        "splinedit.not_spline",
    );
    select_one(&mut session, 51);
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(move_option(2)),
        "splinedit.selection_space",
    );
    select_one(&mut session, 999);
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(move_option(2)),
        "splinedit.missing",
    );
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(2),
        entity: EntityId(50),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(move_option(2)),
        "splinedit.foreign_document",
    );
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(50),
        instance: InstancePath(vec![EntityId(54)]),
        sub_element: None,
    }]);
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(move_option(2)),
        "splinedit.not_addressable",
    );
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(50),
        instance: InstancePath::default(),
        sub_element: Some(SubElementId {
            source_key: "edge:0".into(),
            topology_revision: Revision(0),
        }),
    }]);
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(move_option(2)),
        "splinedit.not_addressable",
    );

    // Recognised but unimplemented options.
    select_one(&mut session, 50);
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Unsupported { option: "ELEVATE" }),
        "splinedit.unsupported",
    );
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Unsupported { option: "FIT" }),
        "splinedit.unsupported",
    );
}

#[test]
fn splinedit_refuses_bad_indices_points_weights_spans_and_closures_without_writing() {
    let (mut app, mut session) = app_with_spline_fixture();
    select_one(&mut session, 50);

    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Move {
            index: 5,
            point: p(1.0, 1.0),
        }),
        "splinedit.index",
    );
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Move {
            index: 2,
            point: Point3 {
                x: f64::NAN,
                y: 0.0,
                z: 0.0,
            },
        }),
        "splinedit.point",
    );
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Add {
            index: 0,
            point: None,
        }),
        "splinedit.index",
    );
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Add {
            index: 3,
            point: None,
        }),
        "splinedit.span_degenerate",
    );
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Delete { index: 5 }),
        "splinedit.index",
    );
    select_one(&mut session, 55);
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Delete { index: 1 }),
        "splinedit.too_few_control_points",
    );
    select_one(&mut session, 50);
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Open),
        "splinedit.not_closed",
    );
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Weight {
            index: 2,
            weight: 0.0,
        }),
        "splinedit.weight",
    );
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Weight {
            index: 2,
            weight: -1.0,
        }),
        "splinedit.weight",
    );
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Weight {
            index: 9,
            weight: 1.0,
        }),
        "splinedit.index",
    );

    // A named no-op (moving a point onto itself) writes nothing.
    let before_revision = revision(&app);
    let noop = run(
        &mut app,
        &mut session,
        SplineEditCommand::Move {
            index: 2,
            point: p(3.0, 3.0),
        },
    );
    assert!(noop.changes.is_none());
    assert_eq!(
        noop.diagnostics
            .iter()
            .filter(|d| d.code == "splinedit.unchanged")
            .count(),
        1
    );
    assert_eq!(revision(&app), before_revision);
    assert!(!app.can_undo(&DocumentId(1)), "a no-op records no history");
}

#[test]
fn splinedit_closed_splines_refuse_destructive_single_endpoint_edits() {
    let (mut app, mut session) = app_with_spline_fixture();
    select_one(&mut session, 50);
    let closed_outcome = run(&mut app, &mut session, SplineEditCommand::Close);
    assert!(closed_outcome.changes.is_some());

    // Already closed: CLOSE refuses, OPEN is still available.
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Close),
        "splinedit.already_closed",
    );
    // Endpoint control points may not be moved alone on a coincident frame.
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Move {
            index: 0,
            point: p(9.0, 9.0),
        }),
        "splinedit.closed_endpoint",
    );
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Move {
            index: 4,
            point: p(9.0, 9.0),
        }),
        "splinedit.closed_endpoint",
    );
    // DELETE would silently break the closure.
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Delete { index: 2 }),
        "splinedit.closed",
    );
    // An interior MOVE is still allowed on the closed frame and keeps it closed.
    let interior = run(
        &mut app,
        &mut session,
        SplineEditCommand::Move {
            index: 2,
            point: p(2.5, 2.0),
        },
    );
    assert!(interior.changes.is_some());
    let (_, _, points, _, closed) = spline_of(&app, 50);
    assert!(closed, "interior MOVE keeps the closed flag");
    assert_eq!(points[0], points[4], "the coincident ends stay coincident");
    assert_eq!(points[2], p(2.5, 2.0));
}
