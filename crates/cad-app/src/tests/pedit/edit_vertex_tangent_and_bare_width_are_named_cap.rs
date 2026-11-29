#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn edit_vertex_tangent_and_bare_width_are_named_capability_refusals() {
    let (mut app, mut session) = build(vec![ent(1, open_bulged(), 0)], AppMode::Work);
    select(&mut session, &[1]);
    let rev = revision(&app);

    let error = pedit_edit(
        &mut app,
        &mut session,
        vertex_action(PeditVertexAction::Tangent {
            vertex: 1,
            angle_degrees: 30.0,
        }),
    )
    .unwrap_err();
    assert_unsupported(error, "pedit.vertex_tangent_unsupported");
    let error = pedit_edit(
        &mut app,
        &mut session,
        vertex_action(PeditVertexAction::WidthNeedsArguments),
    )
    .unwrap_err();
    assert_invalid(error, "pedit.vertex_width_needs_args");
    assert_wrote_nothing(&app, rev);
    assert_eq!(geometry(&app, 1), open_bulged());
}

// --- JOIN across SPLINE picks ------------------------------------------------
pub(crate) fn touching_spline() -> SemanticGeometry {
    SemanticGeometry::Spline {
        degree: 3,
        knots: clamped_uniform_knots(4, 3),
        control_points: vec![
            p3(4.0, 0.0, 0.0),
            p3(5.0, 2.0, 0.0),
            p3(7.0, 2.0, 0.0),
            p3(9.0, 0.0, 0.0),
        ],
        weights: vec![1.0; 4],
        closed: false,
    }
}
#[test]
pub(crate) fn join_tessellates_a_touching_spline_pick_and_reports_it() {
    let (mut app, mut session) = build(
        vec![ent(1, open_two_vertices(), 0), ent(2, touching_spline(), 1)],
        AppMode::Work,
    );
    select(&mut session, &[1, 2]);

    let outcome = pedit_edit(&mut app, &mut session, PeditEditOption::Join)
        .expect("a touching SPLINE pick is tessellated and welded");
    assert!(
        outcome.diagnostics[0].message.contains("tessellated"),
        "the approximating path is reported: {}",
        outcome.diagnostics[0].message
    );

    let SemanticGeometry::Polyline { points, bulges, .. } = geometry(&app, 1) else {
        panic!("the welded result is a polyline");
    };
    assert_eq!(points[0], p3(0.0, 0.0, 0.0));
    assert_point_close(points[1], p3(4.0, 0.0, 0.0), "the junction vertex");
    assert!(
        points.len() > 3,
        "the tessellated spline contributes vertices"
    );
    let last = *points.last().expect("a welded polyline has points");
    assert_point_close(last, p3(9.0, 0.0, 0.0), "the spline's far end");
    assert_eq!(bulges.len(), points.len() - 1);
    assert!(bulges.iter().all(|bulge| bulge.abs() <= 1e-12));
    assert_eq!(entity_count(&app), 1);
    assert_eq!(undo_depth(&app), 1);
}
pub(crate) fn entity_count(app: &Application) -> usize {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .count()
}
