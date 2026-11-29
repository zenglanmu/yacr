#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn decurve_clears_the_fit_bulges_and_keeps_the_frame() {
    let SemanticGeometry::Polyline { points, .. } = closed_bulged() else {
        unreachable!()
    };
    let (mut app, mut session) = build(vec![ent(1, closed_bulged(), 0)], AppMode::Work);
    select(&mut session, &[1]);
    pedit_edit(&mut app, &mut session, PeditEditOption::Decurve).expect("DECURVE succeeds");
    assert_eq!(
        geometry(&app, 1),
        SemanticGeometry::Polyline {
            points,
            bulges: vec![0.0, 0.0, 0.0, 0.0],
            closed: true,
            width: 0.0,
        }
    );
    assert_eq!(undo_depth(&app), 1);
}

// --- JOIN --------------------------------------------------------------------
#[test]
pub(crate) fn join_welds_touching_line_arc_and_polyline_into_the_base() {
    let base = straight_piece(p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0));
    let line = SemanticGeometry::Line {
        start: p3(4.0, 0.0, 0.0),
        end: p3(8.0, 0.0, 0.0),
    };
    let arc = SemanticGeometry::Arc {
        center: p3(8.0, 4.0, 0.0),
        normal: p3(0.0, 0.0, 1.0),
        radius: 4.0,
        start: -std::f64::consts::FRAC_PI_2,
        sweep: std::f64::consts::FRAC_PI_2,
    };
    let tail = straight_piece(p3(12.0, 4.0, 0.0), p3(15.0, 4.0, 0.0));
    let (mut app, mut session) = build(
        vec![
            ent(1, base.clone(), 5),
            ent(2, line, 6),
            ent(3, arc, 7),
            ent(4, tail, 8),
        ],
        AppMode::Work,
    );
    select(&mut session, &[1, 2, 3, 4]);

    let outcome = pedit_edit(&mut app, &mut session, PeditEditOption::Join).expect("JOIN succeeds");
    assert_eq!(outcome.objects, vec![ObjectId(1)]);
    let after = entity(&app, 1);
    assert_eq!(after.object.type_key, "AcDbPolyline");
    let SemanticGeometry::Polyline {
        points,
        bulges,
        closed,
        ..
    } = after.geometry
    else {
        panic!("the base stays a POLYLINE");
    };
    assert!(!closed);
    assert_eq!(points.len(), 5);
    assert_point_close(points[0], p3(0.0, 0.0, 0.0), "start");
    assert_point_close(points[1], p3(4.0, 0.0, 0.0), "line junction");
    assert_point_close(points[2], p3(8.0, 0.0, 0.0), "arc start");
    assert_point_close(points[3], p3(12.0, 4.0, 0.0), "arc end");
    assert_point_close(points[4], p3(15.0, 4.0, 0.0), "tail");
    assert_eq!(bulges.len(), 4);
    assert!((bulges[0] - 0.0).abs() <= 1e-12);
    assert!((bulges[1] - 0.0).abs() <= 1e-12);
    assert!(
        (bulges[2] - (std::f64::consts::FRAC_PI_8).tan()).abs() <= 1e-9,
        "the ARC becomes one bulge: {}",
        bulges[2]
    );
    assert!((bulges[3] - 0.0).abs() <= 1e-12);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        1,
        "the three joined sources are deleted"
    );
    assert_eq!(undo_depth(&app), 1);

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .unwrap();
    assert_eq!(geometry(&app, 1), base);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        4,
        "UNDO restores every joined source"
    );
}
#[test]
pub(crate) fn join_refuses_a_gap_a_closed_base_and_a_closed_source() {
    let base = straight_piece(p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0));
    let (mut app, mut session) = build(
        vec![
            ent(1, base.clone(), 0),
            ent(2, straight_piece(p3(5.0, 0.0, 0.0), p3(9.0, 0.0, 0.0)), 1),
        ],
        AppMode::Work,
    );
    select(&mut session, &[1, 2]);
    let rev = revision(&app);
    let error = pedit_edit(&mut app, &mut session, PeditEditOption::Join).unwrap_err();
    assert_invalid(error, "pedit.join.not_contiguous");
    assert_wrote_nothing(&app, rev);

    let (mut app, mut session) = build(
        vec![
            ent(1, closed_bulged(), 0),
            ent(2, straight_piece(p3(0.0, 0.0, 0.0), p3(-4.0, 0.0, 0.0)), 1),
        ],
        AppMode::Work,
    );
    select(&mut session, &[1, 2]);
    let rev = revision(&app);
    let error = pedit_edit(&mut app, &mut session, PeditEditOption::Join).unwrap_err();
    assert_invalid(error, "pedit.join.closed");
    assert_wrote_nothing(&app, rev);
}

// --- capability refusals and conversion --------------------------------------
#[test]
pub(crate) fn ltype_gen_and_edit_vertex_are_named_refusals() {
    let (mut app, mut session) = build(vec![ent(1, open_bulged(), 0)], AppMode::Work);
    select(&mut session, &[1]);
    let rev = revision(&app);

    let error = pedit_edit(
        &mut app,
        &mut session,
        PeditEditOption::LtypeGen { enabled: true },
    )
    .unwrap_err();
    assert_unsupported(error, "pedit.ltype_gen_unsupported");
    let error = pedit_edit(&mut app, &mut session, PeditEditOption::EditVertex).unwrap_err();
    assert_unsupported(error, "pedit.edit_vertex_needs_action");
    assert_wrote_nothing(&app, rev);
}
#[test]
pub(crate) fn the_peditaccept_answer_converts_a_line_then_applies_the_option() {
    let (mut app, mut session) = build(vec![ent(1, line(), 0)], AppMode::Work);
    select(&mut session, &[1]);
    let rev = revision(&app);
    let error = pedit_edit(&mut app, &mut session, PeditEditOption::Reverse).unwrap_err();
    assert_unsupported(error, "pedit.not_polyline");
    assert_wrote_nothing(&app, rev);

    pedit_edit_with(&mut app, &mut session, PeditEditOption::Reverse, true)
        .expect("convert = true turns the LINE into a polyline");
    let after = entity(&app, 1);
    assert_eq!(after.object.type_key, "AcDbPolyline");
    assert_eq!(
        after.geometry,
        SemanticGeometry::Polyline {
            points: vec![p3(10.0, 0.0, 0.0), p3(0.0, 0.0, 0.0)],
            bulges: vec![0.0],
            closed: false,
            width: 0.0,
        }
    );
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn the_peditaccept_answer_converts_an_arc_and_keeps_its_bulge() {
    let arc = SemanticGeometry::Arc {
        center: p3(0.0, 0.0, 0.0),
        normal: p3(0.0, 0.0, 1.0),
        radius: 5.0,
        start: 0.0,
        sweep: std::f64::consts::FRAC_PI_2,
    };
    let (mut app, mut session) = build(vec![ent(1, arc, 0)], AppMode::Work);
    select(&mut session, &[1]);
    pedit_edit_with(&mut app, &mut session, PeditEditOption::Reverse, true)
        .expect("convert = true turns the ARC into a bulged polyline");
    let SemanticGeometry::Polyline { points, bulges, .. } = geometry(&app, 1) else {
        panic!("the ARC becomes a POLYLINE");
    };
    assert_point_close(points[0], p3(0.0, 5.0, 0.0), "reversed end");
    assert_point_close(points[1], p3(5.0, 0.0, 0.0), "reversed start");
    assert_eq!(bulges.len(), 1);
    assert!(
        (bulges[0] + (std::f64::consts::FRAC_PI_8).tan()).abs() <= 1e-9,
        "REVERSE negates the converted arc bulge: {}",
        bulges[0]
    );
}

// --- UNDO --------------------------------------------------------------------
#[test]
pub(crate) fn undo_option_applies_the_document_undo_step_and_names_an_empty_history() {
    let (mut app, mut session) = build(vec![ent(1, open_bulged(), 0)], AppMode::Work);
    select(&mut session, &[1]);
    pedit(&mut app, &mut session, PeditOption::Close).expect("CLOSE succeeds");
    assert_eq!(undo_depth(&app), 1);

    let outcome = pedit_edit(&mut app, &mut session, PeditEditOption::Undo)
        .expect("PEDIT UNDO applies the document undo step");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "pedit.undo"),
        "the document-undo divergence is named"
    );
    assert_eq!(undo_depth(&app), 0);
    let SemanticGeometry::Polyline { closed, .. } = geometry(&app, 1) else {
        panic!("the polyline is restored");
    };
    assert!(!closed, "UNDO restored the open ring");

    let error = pedit_edit(&mut app, &mut session, PeditEditOption::Undo).unwrap_err();
    assert_invalid(error, "pedit.undo_empty");
}
#[test]
pub(crate) fn join_prepends_and_reverses_picks_at_either_end_of_the_base() {
    let base = straight_piece(p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0));
    let before = SemanticGeometry::Line {
        start: p3(-4.0, 0.0, 0.0),
        end: p3(0.0, 0.0, 0.0),
    };
    let after = SemanticGeometry::Line {
        start: p3(4.0, 0.0, 0.0),
        end: p3(8.0, 0.0, 0.0),
    };
    // This pick runs right-to-left: it must be reversed to continue the chain.
    let reversed = SemanticGeometry::Line {
        start: p3(12.0, 0.0, 0.0),
        end: p3(8.0, 0.0, 0.0),
    };
    let (mut app, mut session) = build(
        vec![
            ent(1, base, 0),
            ent(2, before, 1),
            ent(3, after, 2),
            ent(4, reversed, 3),
        ],
        AppMode::Work,
    );
    select(&mut session, &[1, 2, 3, 4]);
    pedit_edit(&mut app, &mut session, PeditEditOption::Join).expect("JOIN reaches both ends");
    let SemanticGeometry::Polyline { points, bulges, .. } = geometry(&app, 1) else {
        panic!("the base stays a POLYLINE");
    };
    assert_eq!(points.len(), 5);
    for (index, x) in [-4.0, 0.0, 4.0, 8.0, 12.0].into_iter().enumerate() {
        assert_point_close(points[index], p3(x, 0.0, 0.0), &format!("vertex {index}"));
    }
    assert_eq!(bulges, vec![0.0; 4]);
    assert_eq!(undo_depth(&app), 1);
}

// --- WIDTH (uniform polyline width) ------------------------------------------
/// One straight segment carrying a uniform width.
pub(crate) fn wide_piece(start: Point3, end: Point3, width: f64) -> SemanticGeometry {
    SemanticGeometry::Polyline {
        points: vec![start, end],
        bulges: vec![0.0],
        closed: false,
        width,
    }
}
#[test]
pub(crate) fn width_sets_every_selected_polyline_in_one_transaction_and_one_undo() {
    let first = wide_piece(p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0), 0.0);
    let second = wide_piece(p3(0.0, 1.0, 0.0), p3(4.0, 1.0, 0.0), 0.0);
    let (mut app, mut session) = build(
        vec![ent(1, first.clone(), 0), ent(2, second.clone(), 1)],
        AppMode::Work,
    );
    select(&mut session, &[1, 2]);
    let rev = revision(&app);

    let outcome =
        pedit_edit(&mut app, &mut session, PeditEditOption::Width(1.25)).expect("WIDTH writes");
    assert_eq!(
        outcome.objects.len(),
        2,
        "every selected polyline is written"
    );
    assert_eq!(
        outcome.changes.expect("one change set").changes.len(),
        2,
        "both entity writes are staged in one change set"
    );
    assert_ne!(revision(&app), rev, "the revision bumped once");
    assert_eq!(undo_depth(&app), 1, "one undo step");

    // Only the width changed: points, bulges and the closed flag are preserved.
    for (id, fixture) in [(1u128, first), (2u128, second)] {
        let SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            width,
        } = geometry(&app, id)
        else {
            panic!("WIDTH keeps the entity a POLYLINE");
        };
        let SemanticGeometry::Polyline {
            points: expected_points,
            bulges: expected_bulges,
            closed: expected_closed,
            ..
        } = fixture
        else {
            panic!("fixture is a polyline");
        };
        assert_eq!(points, expected_points);
        assert_eq!(bulges, expected_bulges);
        assert_eq!(closed, expected_closed);
        assert_eq!(width, 1.25);
    }

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .unwrap();
    for id in [1u128, 2u128] {
        let SemanticGeometry::Polyline { width, .. } = geometry(&app, id) else {
            panic!("undo keeps the polyline");
        };
        assert_eq!(width, 0.0, "one undo restores the whole selection");
    }
}
#[test]
pub(crate) fn width_zero_resets_a_wide_polyline_to_hairline() {
    let fixture = wide_piece(p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0), 2.0);
    let (mut app, mut session) = build(vec![ent(1, fixture, 0)], AppMode::Work);
    select(&mut session, &[1]);

    pedit_edit(&mut app, &mut session, PeditEditOption::Width(0.0)).expect("zero resets");
    let SemanticGeometry::Polyline {
        points,
        bulges,
        closed,
        width,
    } = geometry(&app, 1)
    else {
        panic!("WIDTH keeps the entity a POLYLINE");
    };
    assert_eq!(width, 0.0, "0.0 is the hairline width");
    assert_eq!(points, vec![p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)]);
    assert_eq!(bulges, vec![0.0]);
    assert!(!closed);
    assert_eq!(undo_depth(&app), 1);

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .unwrap();
    let SemanticGeometry::Polyline { width, .. } = geometry(&app, 1) else {
        panic!("undo keeps the polyline");
    };
    assert_eq!(width, 2.0);
}
#[test]
pub(crate) fn width_refuses_bad_values_and_non_polyline_selections_without_writing() {
    let (mut app, mut session) = build(
        vec![ent(
            1,
            wide_piece(p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0), 0.0),
            0,
        )],
        AppMode::Work,
    );
    select(&mut session, &[1]);
    let rev = revision(&app);
    for bad in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let error = pedit_edit(&mut app, &mut session, PeditEditOption::Width(bad)).unwrap_err();
        assert_invalid(error, "pedit.width_invalid");
    }
    assert_wrote_nothing(&app, rev);

    // A non-polyline is refused unless PEDITACCEPT converts the single pick.
    let (mut app, mut session) = build(vec![ent(1, line(), 0)], AppMode::Work);
    select(&mut session, &[1]);
    let rev = revision(&app);
    let error = pedit_edit(&mut app, &mut session, PeditEditOption::Width(0.5)).unwrap_err();
    assert_unsupported(error, "pedit.not_polyline");
    assert_wrote_nothing(&app, rev);

    pedit_edit_with(&mut app, &mut session, PeditEditOption::Width(0.5), true)
        .expect("convert = true turns the LINE into a polyline with a width");
    let after = entity(&app, 1);
    assert_eq!(after.object.type_key, "AcDbPolyline");
    let SemanticGeometry::Polyline { width, .. } = after.geometry else {
        panic!("the converted entity is a polyline");
    };
    assert_eq!(width, 0.5);
}
