#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn width_is_a_named_no_op_when_every_selection_already_has_it() {
    let (mut app, mut session) = build(
        vec![
            ent(1, wide_piece(p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0), 0.5), 0),
            ent(2, wide_piece(p3(0.0, 1.0, 0.0), p3(4.0, 1.0, 0.0), 0.5), 1),
        ],
        AppMode::Work,
    );
    select(&mut session, &[1, 2]);
    let rev = revision(&app);
    let outcome =
        pedit_edit(&mut app, &mut session, PeditEditOption::Width(0.5)).expect("no-op succeeds");
    assert!(outcome.changes.is_none(), "a no-op opens no transaction");
    assert!(outcome.objects.is_empty());
    assert_eq!(outcome.diagnostics[0].code, "pedit.width_unchanged");
    assert_wrote_nothing(&app, rev);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn the_other_pedit_options_keep_the_uniform_width() {
    // A wide polyline edited by CLOSE/REVERSE keeps its stroke: those options
    // only rewrite points/bulges/closed, never the width.
    let wide = SemanticGeometry::Polyline {
        points: vec![p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0), p3(4.0, 4.0, 0.0)],
        bulges: vec![0.0; 3],
        closed: false,
        width: 1.5,
    };
    let (mut app, mut session) = build(vec![ent(1, wide, 0)], AppMode::Work);
    select(&mut session, &[1]);
    pedit_edit(&mut app, &mut session, PeditEditOption::Close).expect("CLOSE succeeds");
    let SemanticGeometry::Polyline { width, closed, .. } = geometry(&app, 1) else {
        panic!("CLOSE keeps the polyline");
    };
    assert!(closed);
    assert_eq!(width, 1.5, "CLOSE preserves the uniform width");

    pedit_edit(&mut app, &mut session, PeditEditOption::Reverse).expect("REVERSE succeeds");
    let SemanticGeometry::Polyline { width, .. } = geometry(&app, 1) else {
        panic!("REVERSE keeps the polyline");
    };
    assert_eq!(width, 1.5, "REVERSE preserves the uniform width");
}

// --- Edit vertex WIDTH (per-vertex start/end pair) ---------------------------
#[test]
pub(crate) fn edit_vertex_width_writes_the_representable_single_segment_pair_and_refuses_taper() {
    // `open_two_vertices` has exactly one segment: its per-vertex start/end
    // pair is the polyline's constant width, so a uniform pair is exact.
    let (mut app, mut session) = build(vec![ent(1, open_two_vertices(), 0)], AppMode::Work);
    select(&mut session, &[1]);
    let rev = revision(&app);

    // A taper is not modeled: named refusal, nothing written.
    let error = pedit_edit(
        &mut app,
        &mut session,
        vertex_action(PeditVertexAction::Width {
            segment: 0,
            start_width: 2.0,
            end_width: 3.0,
        }),
    )
    .unwrap_err();
    assert_unsupported(error, "pedit.vertex_width_unsupported");
    // A bad index / negative width is invalid input, not a capability gap.
    let error = pedit_edit(
        &mut app,
        &mut session,
        vertex_action(PeditVertexAction::Width {
            segment: 1,
            start_width: 2.0,
            end_width: 2.0,
        }),
    )
    .unwrap_err();
    assert_invalid(error, "pedit.vertex_out_of_range");
    let error = pedit_edit(
        &mut app,
        &mut session,
        vertex_action(PeditVertexAction::Width {
            segment: 0,
            start_width: -1.0,
            end_width: -1.0,
        }),
    )
    .unwrap_err();
    assert_invalid(error, "pedit.vertex_width_invalid");
    assert_wrote_nothing(&app, rev);

    // start == end is representable: it writes the uniform width in one
    // transaction / one undo step (the display path consumes this field).
    let outcome = pedit_edit(
        &mut app,
        &mut session,
        vertex_action(PeditVertexAction::Width {
            segment: 0,
            start_width: 2.0,
            end_width: 2.0,
        }),
    )
    .expect("a uniform per-vertex pair on a single segment is representable");
    assert_eq!(outcome.diagnostics[0].code, "pedit.applied");
    let SemanticGeometry::Polyline { width, .. } = geometry(&app, 1) else {
        panic!("the entity stays a polyline");
    };
    assert_eq!(width, 2.0, "the per-vertex pair becomes the uniform width");
    assert_ne!(revision(&app), rev);
    assert_eq!(undo_depth(&app), 1);

    // A repeated write is a named no-op with no new revision/undo entry.
    let rev = revision(&app);
    let outcome = pedit_edit(
        &mut app,
        &mut session,
        vertex_action(PeditVertexAction::Width {
            segment: 0,
            start_width: 2.0,
            end_width: 2.0,
        }),
    )
    .expect("the same width is a no-op");
    assert!(outcome.changes.is_none());
    assert_eq!(outcome.diagnostics[0].code, "pedit.vertex_width_unchanged");
    assert_eq!(revision(&app), rev);
    assert_eq!(undo_depth(&app), 1);

    // UNDO restores the hairline width.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .unwrap();
    let SemanticGeometry::Polyline { width, .. } = geometry(&app, 1) else {
        panic!("the entity stays a polyline");
    };
    assert_eq!(width, 0.0);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn edit_vertex_width_refuses_a_per_segment_write_on_a_multi_segment_polyline() {
    // Two segments: setting just one would differ from the other's uniform
    // width, which the single stored width cannot describe.
    let (mut app, mut session) = build(vec![ent(1, open_bulged(), 0)], AppMode::Work);
    select(&mut session, &[1]);
    let rev = revision(&app);
    let error = pedit_edit(
        &mut app,
        &mut session,
        vertex_action(PeditVertexAction::Width {
            segment: 0,
            start_width: 2.0,
            end_width: 2.0,
        }),
    )
    .unwrap_err();
    let message = error.to_string();
    assert_unsupported(error, "pedit.vertex_width_unsupported");
    assert!(message.contains("2 segments"), "{message}");
    assert_wrote_nothing(&app, rev);
    assert_eq!(geometry(&app, 1), open_bulged());
}
