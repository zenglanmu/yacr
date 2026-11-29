#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn reverse_reuses_the_reverse_rule_on_an_open_bulged_polyline() {
    let fixture = open_bulged();
    let (mut app, mut session) = build(vec![ent(1, fixture.clone(), 0)], AppMode::Work);
    select(&mut session, &[1]);
    let before_midpoints = segment_midpoints(&fixture);
    let rev = revision(&app);

    pedit(&mut app, &mut session, PeditOption::Reverse).expect("REVERSE must succeed");
    let reversed = geometry(&app, 1);
    let SemanticGeometry::Polyline {
        points,
        bulges,
        closed,
        ..
    } = &reversed
    else {
        panic!("the entity must stay a polyline");
    };
    assert!(!*closed, "REVERSE keeps an open polyline open");
    assert_eq!(
        points,
        &vec![p3(4.0, 4.0, 0.0), p3(4.0, 0.0, 0.0), p3(0.0, 0.0, 0.0)]
    );
    // Open per-vertex bulges: b'[i] = -b[segments - 1 - i], and the trailing
    // entry (no real segment) is carried through unchanged — the exact REVERSE
    // rule, not a second implementation.
    assert_eq!(bulges, &vec![0.5, -0.75, 0.25]);

    // Every segment keeps its arc midpoint (the same arc, traversed backwards).
    let after_midpoints = segment_midpoints(&reversed);
    for (i, midpoint) in after_midpoints.iter().enumerate() {
        assert_point_close(
            *midpoint,
            before_midpoints[before_midpoints.len() - 1 - i],
            &format!("open segment {i}"),
        );
    }
    assert_ne!(revision(&app), rev);
    assert_eq!(undo_depth(&app), 1, "REVERSE is one undo step");
}
#[test]
pub(crate) fn reverse_supports_a_closed_bulged_polyline() {
    let fixture = closed_bulged();
    let (mut app, mut session) = build(vec![ent(1, fixture.clone(), 0)], AppMode::Work);
    select(&mut session, &[1]);
    let before_midpoints = segment_midpoints(&fixture);

    pedit(&mut app, &mut session, PeditOption::Reverse).expect("REVERSE must succeed");
    let reversed = geometry(&app, 1);
    let SemanticGeometry::Polyline {
        points,
        bulges,
        closed,
        ..
    } = &reversed
    else {
        panic!("the entity must stay a polyline");
    };
    assert!(*closed, "REVERSE keeps a closed polyline closed");
    assert_eq!(
        points,
        &vec![
            p3(0.0, 4.0, 0.0),
            p3(4.0, 4.0, 0.0),
            p3(4.0, 0.0, 0.0),
            p3(0.0, 0.0, 0.0),
        ]
    );
    // Closed: b'[i] = -b[(n - 2 - i) mod n].
    assert_eq!(bulges, &vec![-0.75, 0.25, -0.5, 0.125]);

    let after_midpoints = segment_midpoints(&reversed);
    let n = 4;
    for (i, midpoint) in after_midpoints.iter().enumerate() {
        let source = (n + n - 2 - i) % n;
        assert_point_close(
            *midpoint,
            before_midpoints[source],
            &format!("closed segment {i}"),
        );
    }
    assert_eq!(undo_depth(&app), 1);
}

// --- refusals ----------------------------------------------------------------
#[test]
pub(crate) fn bare_pedit_is_refused_with_the_implemented_option_list() {
    let (mut app, mut session) = build(vec![ent(1, open_bulged(), 0)], AppMode::Work);
    select(&mut session, &[1]);
    let rev = revision(&app);

    let error = app
        .execute(
            &mut session,
            command(CommandId::Pedit, CommandPayload::None),
        )
        .unwrap_err();
    assert_invalid(error, "pedit.needs_option");
    assert_wrote_nothing(&app, rev);
}
#[test]
pub(crate) fn empty_or_multiple_selection_is_refused_and_writes_nothing() {
    let (mut app, mut session) = build(
        vec![ent(1, open_bulged(), 0), ent(2, closed_bulged(), 1)],
        AppMode::Work,
    );
    let rev = revision(&app);

    let error = pedit(&mut app, &mut session, PeditOption::Close).unwrap_err();
    assert_invalid(error, "pedit.selection");
    assert_wrote_nothing(&app, rev);

    select(&mut session, &[1, 2]);
    let error = pedit(&mut app, &mut session, PeditOption::Close).unwrap_err();
    assert_invalid(error, "pedit.selection");
    assert_wrote_nothing(&app, rev);
}
#[test]
pub(crate) fn non_polyline_geometry_is_refused_by_name() {
    let (mut app, mut session) = build(vec![ent(1, line(), 0)], AppMode::Work);
    select(&mut session, &[1]);
    let rev = revision(&app);

    let error = pedit(&mut app, &mut session, PeditOption::Reverse).unwrap_err();
    assert_unsupported(error, "pedit.not_polyline");
    assert_wrote_nothing(&app, rev);
    assert_eq!(geometry(&app, 1), line());
}
#[test]
pub(crate) fn non_addressable_and_paper_space_refs_are_refused() {
    let (mut app, mut session) = build(vec![ent(1, closed_bulged(), 0)], AppMode::Work);
    let rev = revision(&app);

    // A block-instance member is not directly addressable.
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(1),
        instance: InstancePath(vec![EntityId(1)]),
        sub_element: None,
    }]);
    let error = pedit(&mut app, &mut session, PeditOption::Open).unwrap_err();
    assert_unsupported(error, "pedit.not_addressable");
    assert_wrote_nothing(&app, rev);

    // A ref from another document is refused before it is resolved.
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(2),
        entity: EntityId(1),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let error = pedit(&mut app, &mut session, PeditOption::Open).unwrap_err();
    assert_invalid(error, "pedit.not_addressable");
    assert_wrote_nothing(&app, rev);

    // A missing entity is not addressable either.
    select(&mut session, &[99]);
    let error = pedit(&mut app, &mut session, PeditOption::Open).unwrap_err();
    assert_invalid(error, "pedit.not_addressable");
    assert_wrote_nothing(&app, rev);

    // Paper space is out of scope for v1.
    let mut paper = ent(1, closed_bulged(), 0);
    paper.space = SpaceId::Paper(LayoutId(2));
    let (mut app, mut session) = build(vec![paper], AppMode::Work);
    let rev = revision(&app);
    select(&mut session, &[1]);
    let error = pedit(&mut app, &mut session, PeditOption::Open).unwrap_err();
    assert_unsupported(error, "pedit.not_addressable");
    assert_wrote_nothing(&app, rev);
}
#[test]
pub(crate) fn a_foreign_payload_is_refused() {
    let (mut app, mut session) = build(vec![ent(1, open_bulged(), 0)], AppMode::Work);
    select(&mut session, &[1]);
    let rev = revision(&app);

    let error = app
        .execute(
            &mut session,
            command(CommandId::Pedit, CommandPayload::Selection(Vec::new())),
        )
        .unwrap_err();
    assert_invalid(error, "pedit.payload");
    assert_wrote_nothing(&app, rev);
}
#[test]
pub(crate) fn viewer_mode_is_refused_before_anything_is_read_or_written() {
    let (mut app, mut session) = build(vec![ent(1, open_bulged(), 0)], AppMode::Viewer);
    select(&mut session, &[1]);
    let rev = revision(&app);

    let error = pedit(&mut app, &mut session, PeditOption::Close).unwrap_err();
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_wrote_nothing(&app, rev);
    assert_eq!(geometry(&app, 1), open_bulged());
}

// --- Edit vertex sub-menu ----------------------------------------------------
pub(crate) fn vertex_action(action: PeditVertexAction) -> PeditEditOption {
    PeditEditOption::Vertex(PeditVertexCommand { action })
}
#[test]
pub(crate) fn edit_vertex_next_and_previous_are_read_only_reports() {
    let (mut app, mut session) = build(vec![ent(1, open_bulged(), 0)], AppMode::Work);
    select(&mut session, &[1]);
    let rev = revision(&app);

    let outcome = pedit_edit(
        &mut app,
        &mut session,
        vertex_action(PeditVertexAction::Next { from: 0 }),
    )
    .expect("NEXT reports the following vertex");
    assert!(outcome.changes.is_none(), "NEXT writes no transaction");
    assert_eq!(outcome.diagnostics[0].code, "pedit.vertex_report");
    assert!(
        outcome.diagnostics[0].message.contains("vertex 1 of 3"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert_eq!(revision(&app), rev, "NEXT bumps no revision");
    assert_eq!(undo_depth(&app), 0, "NEXT records no undo entry");

    let outcome = pedit_edit(
        &mut app,
        &mut session,
        vertex_action(PeditVertexAction::Previous { from: 1 }),
    )
    .expect("PREVIOUS reports the preceding vertex");
    assert!(outcome.changes.is_none());
    assert!(outcome.diagnostics[0].message.contains("vertex 0 of 3"));
    assert_eq!(geometry(&app, 1), open_bulged());
}
#[test]
pub(crate) fn edit_vertex_insert_splits_the_bulged_segment_without_changing_the_shape() {
    // The arc midpoint of segment 0 (bulge 0.75) is an exact point of the curve;
    // inserting there splits the arc into two half-arcs of the same circle, so
    // each new bulge is tan(θ/8) = tan(atan(0.75)/2) = 1/3.
    let half_bulge = (0.75_f64.atan() / 2.0).tan();
    let midpoint = segment_midpoints(&open_bulged())[0];
    let (mut app, mut session) = build(vec![ent(1, open_bulged(), 0)], AppMode::Work);
    select(&mut session, &[1]);
    let rev = revision(&app);

    pedit_edit(
        &mut app,
        &mut session,
        vertex_action(PeditVertexAction::Insert {
            after: 0,
            point: midpoint,
        }),
    )
    .expect("INSERT on the arc midpoint succeeds");

    let SemanticGeometry::Polyline {
        points,
        bulges,
        closed,
        ..
    } = geometry(&app, 1)
    else {
        panic!("the entity must stay a polyline");
    };
    assert!(!closed);
    assert_eq!(points.len(), 4, "one vertex was inserted");
    assert_point_close(points[1], midpoint, "the inserted vertex is on the curve");
    assert_eq!(points[0], p3(0.0, 0.0, 0.0));
    assert_eq!(points[2], p3(4.0, 0.0, 0.0));
    assert_eq!(points[3], p3(4.0, 4.0, 0.0));
    // The projected midpoint's local parameter is exact only to rounding, so the
    // half-arc bulges match tan(θ/8) within a small epsilon.
    assert!(
        (bulges[0] - half_bulge).abs() < 1e-6,
        "first half-arc: {} vs {half_bulge}",
        bulges[0]
    );
    assert!(
        (bulges[1] - half_bulge).abs() < 1e-6,
        "second half-arc: {} vs {half_bulge}",
        bulges[1]
    );
    // The stored `polyline` is normalised to one bulge per real segment before the
    // insert, so the trailing no-segment storage slot is dropped.
    assert_eq!(&bulges[2..], &[-0.5], "later segment bulges are untouched");
    assert_eq!(revision(&app).0, rev.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step");
}
#[test]
pub(crate) fn edit_vertex_move_changes_one_vertex_and_keeps_the_bulges() {
    let (mut app, mut session) = build(vec![ent(1, open_bulged(), 0)], AppMode::Work);
    select(&mut session, &[1]);

    pedit_edit(
        &mut app,
        &mut session,
        vertex_action(PeditVertexAction::Move {
            vertex: 1,
            point: p3(5.0, 1.0, 0.0),
        }),
    )
    .expect("MOVE succeeds");

    let SemanticGeometry::Polyline { points, bulges, .. } = geometry(&app, 1) else {
        panic!("the entity must stay a polyline");
    };
    assert_eq!(points[1], p3(5.0, 1.0, 0.0));
    assert_eq!(
        bulges,
        vec![0.75, -0.5, 0.25],
        "the segment bulges are kept"
    );
    assert_eq!(undo_depth(&app), 1);

    // Moving a vertex onto its neighbour would collapse a segment: named refusal.
    let rev = revision(&app);
    let error = pedit_edit(
        &mut app,
        &mut session,
        vertex_action(PeditVertexAction::Move {
            vertex: 0,
            point: p3(5.0, 1.0, 0.0),
        }),
    )
    .unwrap_err();
    assert_invalid(error, "pedit.vertex_coincident");
    assert_eq!(revision(&app), rev);
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn edit_vertex_straighten_removes_the_interior_vertices() {
    let (mut app, mut session) = build(vec![ent(1, open_bulged(), 0)], AppMode::Work);
    select(&mut session, &[1]);

    pedit_edit(
        &mut app,
        &mut session,
        vertex_action(PeditVertexAction::Straighten { first: 0, last: 2 }),
    )
    .expect("STRAIGHTEN succeeds");

    let SemanticGeometry::Polyline { points, bulges, .. } = geometry(&app, 1) else {
        panic!("the entity must stay a polyline");
    };
    assert_eq!(points, vec![p3(0.0, 0.0, 0.0), p3(4.0, 4.0, 0.0)]);
    assert_eq!(
        bulges.len(),
        points.len(),
        "the one-slot-per-vertex storage layout is preserved"
    );
    assert_eq!(bulges[0], 0.0, "the merged segment is straight");
    assert_eq!(undo_depth(&app), 1);

    // A straight segment with no interior vertex is the named no-op.
    let rev = revision(&app);
    let outcome = pedit_edit(
        &mut app,
        &mut session,
        vertex_action(PeditVertexAction::Straighten { first: 0, last: 1 }),
    )
    .expect("STRAIGHTEN on a straight segment is a no-op");
    assert!(outcome.changes.is_none());
    assert_eq!(outcome.diagnostics[0].code, "pedit.vertex_already_straight");
    assert_eq!(revision(&app), rev);
}
#[test]
pub(crate) fn edit_vertex_refuses_out_of_range_and_off_curve_requests_by_name() {
    let (mut app, mut session) = build(vec![ent(1, open_bulged(), 0)], AppMode::Work);
    select(&mut session, &[1]);
    let rev = revision(&app);

    let error = pedit_edit(
        &mut app,
        &mut session,
        vertex_action(PeditVertexAction::Next { from: 3 }),
    )
    .unwrap_err();
    assert_invalid(error, "pedit.vertex_out_of_range");
    let error = pedit_edit(
        &mut app,
        &mut session,
        vertex_action(PeditVertexAction::Insert {
            after: 0,
            // Well away from segment 0, closer to segment 1's arc.
            point: p3(4.5, 3.0, 0.0),
        }),
    )
    .unwrap_err();
    assert_invalid(error, "pedit.vertex_insert_off_segment");
    let error = pedit_edit(
        &mut app,
        &mut session,
        vertex_action(PeditVertexAction::Straighten { first: 1, last: 1 }),
    )
    .unwrap_err();
    assert_invalid(error, "pedit.vertex_range");
    assert_wrote_nothing(&app, rev);
    assert_eq!(geometry(&app, 1), open_bulged());
}
