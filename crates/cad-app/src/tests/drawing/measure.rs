//! `MEASURE` drawing-command contract tests.
//!
//! Pins the **interval** mark placement (one POINT every `interval` arc-length
//! units, never on the open endpoint, the seam included on a periodic curve), the
//! source-retained / marks-inserted transaction shape (one transaction / one undo
//! step, on the active layer) and every named refusal (nothing written, no
//! revision bump, no undo entry).

#![allow(unused_imports, unused_macros)]
use super::divide::{
    app_with, assert_invalid, assert_unsupported, circle_geometry, curve_entity, entity,
    entity_count, line_geometry, near_point, point_positions, polyline_geometry, undo_depth,
    viewer_app_with, TAU,
};
use super::*;

/// Dispatch one `MEASURE <interval>` over `refs`.
fn measure(
    app: &mut Application,
    session: &mut SessionState,
    refs: Vec<SelectionRef>,
    interval: f64,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::MeasurePoints,
        CommandPayload::MeasurePoints { refs, interval },
    )
}
#[test]
pub(crate) fn a_line_gets_one_mark_per_interval_and_never_one_on_the_far_endpoint() {
    let source = curve_entity(
        1,
        LayerId(7),
        line_geometry(0.0, 0.0, 9.0, 0.0),
        "AcDbLine",
        3,
    );
    let (mut app, mut session) = app_with(vec![source]);
    let before_revision = revision(&app);

    let outcome = measure(&mut app, &mut session, vec![ref_of(1)], 2.0)
        .expect("the line is marked every two units");
    // 2, 4, 6 and 8 fit strictly inside 0..9; 10 is past the end and 9 would be
    // the far endpoint itself.
    assert_eq!(outcome.objects.len(), 4, "four interval marks");
    assert_eq!(
        outcome.diagnostics.len(),
        1,
        "one MEASURE summary diagnostic"
    );
    assert_eq!(outcome.diagnostics[0].code, "drawing.measure");
    assert!(outcome.diagnostics[0].message.contains("open curve"));

    let marks = point_positions(&app);
    assert_eq!(marks.len(), 4);
    for (index, mark) in marks.iter().enumerate() {
        let expected = point(2.0 * (index + 1) as f64, 0.0);
        assert!(near_point(*mark, expected), "mark {index}: {mark:?}");
    }
    // The source curve is retained, untouched and still a LINE on its layer.
    let retained = entity(&app, 1);
    assert_eq!(retained.object.type_key, "AcDbLine");
    assert!(matches!(retained.geometry, SemanticGeometry::Line { .. }));
    assert_eq!(retained.layer, LayerId(7), "source layer preserved");
    assert_eq!(entity_count(&app), 5, "source + four marks");
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "exactly one undo step");
}
#[test]
pub(crate) fn an_interval_that_does_not_divide_the_curve_leaves_the_remainder_unmarked() {
    let source = curve_entity(
        1,
        LayerId(0),
        line_geometry(0.0, 0.0, 9.0, 0.0),
        "AcDbLine",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    measure(&mut app, &mut session, vec![ref_of(1)], 2.5).expect("the line is marked every 2.5");
    let marks = point_positions(&app);
    // 2.5, 5 and 7.5; the last 1.5 units stay unmarked (never rounded up, never
    // pulled onto the endpoint).
    assert_eq!(marks.len(), 3, "{marks:?}");
    for (index, mark) in marks.iter().enumerate() {
        let expected = point(2.5 * (index + 1) as f64, 0.0);
        assert!(near_point(*mark, expected), "mark {index}: {mark:?}");
    }
}
#[test]
pub(crate) fn a_periodic_curve_also_gets_the_start_mark() {
    let source = curve_entity(
        1,
        LayerId(0),
        circle_geometry(point(0.0, 0.0), 1.0),
        "AcDbCircle",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    // A unit circle is TAU long, so a quarter-turn interval puts four marks on
    // the seam and the three quadrants — the periodic rule (k = 0 is included).
    let outcome = measure(&mut app, &mut session, vec![ref_of(1)], TAU / 4.0)
        .expect("the circle is marked every quarter turn");
    assert_eq!(outcome.objects.len(), 4);
    assert!(outcome.diagnostics[0].message.contains("closed curve"));
    let marks = point_positions(&app);
    assert_eq!(marks.len(), 4);
    for (index, expected) in [
        point(1.0, 0.0),
        point(0.0, 1.0),
        point(-1.0, 0.0),
        point(0.0, -1.0),
    ]
    .iter()
    .enumerate()
    {
        assert!(
            near_point(marks[index], *expected),
            "mark {index}: {:?}",
            marks[index]
        );
    }
}
#[test]
pub(crate) fn a_polyline_is_walked_by_cumulative_arc_length() {
    let source = curve_entity(
        1,
        LayerId(0),
        polyline_geometry(
            vec![point(0.0, 0.0), point(4.0, 0.0), point(4.0, 4.0)],
            vec![0.0, 0.0],
            false,
        ),
        "AcDbPolyline",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    // Total length 8: marks at 2, 4 (the vertex) and 6; 8 is the endpoint.
    measure(&mut app, &mut session, vec![ref_of(1)], 2.0).expect("the polyline is marked");
    let marks = point_positions(&app);
    assert_eq!(marks.len(), 3, "{marks:?}");
    for (index, expected) in [point(2.0, 0.0), point(4.0, 0.0), point(4.0, 2.0)]
        .iter()
        .enumerate()
    {
        assert!(
            near_point(marks[index], *expected),
            "mark {index}: {:?}",
            marks[index]
        );
    }
}
#[test]
pub(crate) fn a_bare_measure_is_refused_by_name_and_writes_nothing() {
    let source = curve_entity(
        1,
        LayerId(0),
        line_geometry(0.0, 0.0, 9.0, 0.0),
        "AcDbLine",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    let before_revision = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::MeasurePoints,
        CommandPayload::None,
    )
    .expect_err("a bare MEASURE has no segment length");
    assert_invalid(error, "measure.needs_interval");
    assert_eq!(entity_count(&app), 1, "nothing written");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn a_non_positive_or_non_finite_interval_is_refused_by_name() {
    let source = curve_entity(
        1,
        LayerId(0),
        line_geometry(0.0, 0.0, 9.0, 0.0),
        "AcDbLine",
        0,
    );
    for interval in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let (mut app, mut session) = app_with(vec![source.clone()]);
        let error = measure(&mut app, &mut session, vec![ref_of(1)], interval)
            .expect_err("the interval must be a finite positive length");
        assert_invalid(error, "measure.invalid_interval");
        assert_eq!(entity_count(&app), 1, "nothing written for {interval}");
        assert_eq!(undo_depth(&app), 0);
    }
}
#[test]
pub(crate) fn an_interval_that_fits_no_mark_is_refused_by_name() {
    let source = curve_entity(
        1,
        LayerId(0),
        line_geometry(0.0, 0.0, 9.0, 0.0),
        "AcDbLine",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    // The interval equals the curve length: only the far endpoint is reachable,
    // and MEASURE never marks the endpoint.
    let error = measure(&mut app, &mut session, vec![ref_of(1)], 9.0)
        .expect_err("no mark fits between the endpoints");
    assert_invalid(error, "measure.no_marks");
    assert_eq!(entity_count(&app), 1);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn measure_needs_exactly_one_selected_curve() {
    let source = curve_entity(
        1,
        LayerId(0),
        line_geometry(0.0, 0.0, 9.0, 0.0),
        "AcDbLine",
        0,
    );
    let second = curve_entity(
        2,
        LayerId(0),
        line_geometry(0.0, 5.0, 9.0, 5.0),
        "AcDbLine",
        1,
    );
    let (mut app, mut session) = app_with(vec![source, second]);
    let error =
        measure(&mut app, &mut session, vec![], 2.0).expect_err("MEASURE needs a selected curve");
    assert_invalid(error, "measure.needs_one");
    let error = measure(&mut app, &mut session, vec![ref_of(1), ref_of(2)], 2.0)
        .expect_err("MEASURE measures one curve");
    assert_invalid(error, "measure.needs_one");
    assert_eq!(entity_count(&app), 2, "nothing written");
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn a_sub_element_reference_is_not_addressable() {
    let source = curve_entity(
        1,
        LayerId(0),
        line_geometry(0.0, 0.0, 9.0, 0.0),
        "AcDbLine",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    let mut reference = ref_of(1);
    reference.sub_element = Some(cad_domain::SubElementId {
        source_key: "edge".into(),
        topology_revision: Revision(0),
    });
    let error = measure(&mut app, &mut session, vec![reference], 2.0)
        .expect_err("a sub-element is not addressable");
    assert_invalid(error, "measure.not_addressable");
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn a_missing_target_is_refused_by_name() {
    let source = curve_entity(
        1,
        LayerId(0),
        line_geometry(0.0, 0.0, 9.0, 0.0),
        "AcDbLine",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    let error =
        measure(&mut app, &mut session, vec![ref_of(2)], 2.0).expect_err("entity 2 does not exist");
    assert_invalid(error, "measure.target_missing");
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn a_non_curve_target_is_an_explicit_unsupported_refusal() {
    let source = curve_entity(
        1,
        LayerId(0),
        SemanticGeometry::Point(point(1.0, 1.0)),
        "AcDbPoint",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    let error = measure(&mut app, &mut session, vec![ref_of(1)], 2.0)
        .expect_err("a POINT is not a measurable curve");
    assert_unsupported(error, "POINT");
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn too_small_an_interval_is_refused_by_the_mark_budget() {
    let source = curve_entity(
        1,
        LayerId(0),
        line_geometry(0.0, 0.0, 100.0, 0.0),
        "AcDbLine",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    // 100 / 0.001 would need 99 999 marks: past the documented budget, and the
    // refusal names the limit instead of writing an unusable drawing.
    let error = measure(&mut app, &mut session, vec![ref_of(1)], 0.001)
        .expect_err("the mark budget is exceeded");
    assert_invalid(error, "measure.too_many");
    assert_eq!(entity_count(&app), 1, "nothing written");
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn measure_is_one_undo_step_and_undo_removes_every_mark() {
    let source = curve_entity(
        1,
        LayerId(0),
        line_geometry(0.0, 0.0, 9.0, 0.0),
        "AcDbLine",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    let before_count = entity_count(&app);
    measure(&mut app, &mut session, vec![ref_of(1)], 2.0).expect("the line is marked");
    assert_eq!(entity_count(&app), before_count + 4);
    assert_eq!(undo_depth(&app), 1);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("the marks are undoable");
    assert_eq!(entity_count(&app), before_count, "every mark removed");
    assert!(point_positions(&app).is_empty(), "no POINT mark survives");
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn viewer_mode_refuses_measure() {
    let source = curve_entity(
        1,
        LayerId(0),
        line_geometry(0.0, 0.0, 9.0, 0.0),
        "AcDbLine",
        0,
    );
    let (mut app, mut session) = viewer_app_with(vec![source]);
    let before_revision = revision(&app);
    let error =
        measure(&mut app, &mut session, vec![ref_of(1)], 2.0).expect_err("MEASURE is Work-only");
    assert!(
        matches!(error, CadError::PermissionDenied),
        "expected PermissionDenied, got {error:?}"
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0);
}
